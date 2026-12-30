use mdbook_preprocessor::{
    PreprocessorContext,
    book::{Book, BookItem, Chapter},
    config::Config,
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const C2: &str = include_str!("../examples/between-the-harmonics/src/part1/data/c2.json");
const PAGE: &str = include_str!("../examples/between-the-harmonics/src/part1/definition.md");
const DEF: &str = "```mathscribe,define\n";
const END: &str = "```\n";
const EQ: &str = "```mathscribe,equation\ncalculation='harmonics'\nexpression='interval'\n```\n";

fn body() -> &'static str {
    PAGE.split(DEF).nth(1).unwrap().split(END).next().unwrap()
}
fn define(body: &str) -> String {
    format!("{DEF}{body}{END}")
}

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "mathscribe-scoped-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("src")).unwrap();
        Self(path)
    }
    fn write(&self, path: &str, bytes: impl AsRef<[u8]>) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    fn chapter(&self, path: &str, text: &str) -> Chapter {
        self.write(&format!("src/{path}"), text);
        Chapter::new(path, text.into(), path, vec![])
    }
    fn request(&self, chapters: Vec<Chapter>, data_root: Option<&str>) -> serde_json::Value {
        let mut ctx = PreprocessorContext::new(self.0.clone(), Config::default(), "html".into());
        if let Some(root) = data_root {
            ctx.config
                .set("preprocessor.mathscribe.data-root", root)
                .unwrap();
        }
        let book = Book::new_with_items(chapters.into_iter().map(BookItem::Chapter).collect());
        serde_json::to_value((ctx, book)).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(input: &serde_json::Value) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(input).unwrap())
        .unwrap();
    child.wait_with_output().unwrap()
}
fn ok(input: &serde_json::Value) -> serde_json::Value {
    let out = run(input);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
fn fail(input: &serde_json::Value, expected: &str) -> String {
    let out = run(input);
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(error.contains(expected), "{error}");
    error
}
fn content(result: &serde_json::Value, index: usize) -> &str {
    result["items"][index]["Chapter"]["content"]
        .as_str()
        .unwrap()
}
fn math(text: &str) -> &str {
    let start = text.find("<math ").unwrap();
    let end = text[start..].find("</math>").unwrap() + start + "</math>".len();
    &text[start..end]
}

#[test]
fn forward_references_literals_and_distinct_origins() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let literal = format!(
        "````markdown\n{}{}````\n\n<!--\n{}-->\n",
        define("invalid = ["),
        EQ,
        define("bad = [")
    );
    let first = t.chapter("part1/use.md", &format!("é 🎵\r\n\r\n{EQ}{literal}"));
    let definition = t.chapter("part1/definition.md", &define(body()));
    let a = ok(&t.request(vec![first.clone(), definition.clone()], None));
    let b = ok(&t.request(vec![definition, first], None));
    assert_eq!(content(&a, 0), content(&b, 1));
    assert!(content(&a, 0).ends_with(&literal));
    assert!(!content(&a, 1).contains("mathscribe,define"));
    let m = math(content(&a, 0));
    assert!(m.contains("<mfrac><msub><mi>f</mi>") && m.contains("<mo>+</mo><mn>1</mn>"));
    let same = t.chapter(
        "part1/same.md",
        &format!(
            "{EQ}\n{}\n{}",
            define(body()),
            define(&body().replace("harmonics", "other"))
        ),
    );
    let result = ok(&t.request(vec![same], None));
    assert_eq!(math(content(&result, 0)), m);
    assert!(!content(&result, 0).contains("mathscribe,define"));
    let mut draft = Chapter::new_draft("draft", vec![]);
    draft.content = define(body());
    fail(&t.request(vec![draft], None), "needs a chapter source path");
}

#[test]
fn collisions_all_origins_and_disjoint_scopes() {
    let t = Temp::new();
    let generated = include_str!("../examples/between-the-harmonics/src/part1/maths/ideal.toml");
    let embedded = define(generated);
    let a = t.chapter("a/page.md", &format!("{embedded}\n{embedded}"));
    let err = fail(&t.request(vec![a], None), "duplicate calculation ideal");
    assert!(err.contains("a/page.md:1:1") && err.contains("a/page.md:"));
    assert!(err.contains("conflicting scope a"));
    let a = t.chapter("a/page.md", &embedded);
    t.write("src/a/maths/ideal.toml", generated);
    fail(
        &t.request(vec![a.clone()], None),
        "duplicate calculation ideal",
    );
    fs::remove_file(t.0.join("src/a/maths/ideal.toml")).unwrap();
    t.write("src/maths/root.toml", generated);
    fail(&t.request(vec![a], None), "conflicting scope a");
    fs::remove_file(t.0.join("src/maths/root.toml")).unwrap();
    t.write("src/a/maths/ideal.toml", generated);
    t.write("src/a/maths/other.toml", generated);
    fail(&t.request(vec![], None), "duplicate calculation ideal");
    fs::remove_file(t.0.join("src/a/maths/other.toml")).unwrap();
    t.write(
        "src/b/maths/ideal.toml",
        generated.replace("1200 *", "2400 *"),
    );
    let eq = EQ.replace("harmonics", "ideal");
    let result = ok(&t.request(
        vec![t.chapter("a/use.md", &eq), t.chapter("b/use.md", &eq)],
        None,
    ));
    assert_ne!(math(content(&result, 0)), math(content(&result, 1)));
    fail(
        &t.request(vec![t.chapter("c/use.md", &eq)], None),
        "unknown calculation",
    );
}

#[test]
fn extraction_promotion_private_root_and_changed_data() {
    let t = Temp::new();
    let definition = t.chapter("part1/definition.md", &define(body()));
    let page = t.chapter("part1/deep/page.md", EQ);
    t.write("src/part1/data/c2.json", C2);
    let embedded = ok(&t.request(vec![page.clone(), definition], None));
    let expected = math(content(&embedded, 0)).to_owned();
    t.chapter("part1/definition.md", "# Extracted\n");
    let file_body = body().replace("data/c2.json", "../data/c2.json");
    t.write("src/part1/maths/harmonics.toml", &file_body);
    let extracted = ok(&t.request(vec![page.clone()], None));
    assert_eq!(math(content(&extracted, 0)), expected);
    fs::remove_file(t.0.join("src/part1/maths/harmonics.toml")).unwrap();
    let promoted = body().replace("data/c2.json", "../part1/data/c2.json");
    t.write("src/maths/harmonics.toml", &promoted);
    assert_eq!(
        math(content(&ok(&t.request(vec![page.clone()], None)), 0)),
        expected
    );
    t.write("src/part1/maths/collision.toml", &file_body);
    fail(
        &t.request(vec![page.clone()], None),
        "duplicate calculation harmonics",
    );
    fs::remove_file(t.0.join("src/part1/maths/collision.toml")).unwrap();
    fs::remove_file(t.0.join("src/part1/data/c2.json")).unwrap();
    t.write("private/part1/data/c2.json", C2);
    assert_eq!(
        math(content(
            &ok(&t.request(vec![page.clone()], Some("private"))),
            0
        )),
        expected
    );
    let mut data: serde_json::Value = serde_json::from_str(C2).unwrap();
    data["series"][0]["frequency_hz"] = 0.into();
    t.write(
        "private/part1/data/c2.json",
        serde_json::to_vec(&data).unwrap(),
    );
    let err = fail(
        &t.request(vec![page.clone()], Some("private")),
        "coordinate 1",
    );
    assert!(err.contains("part1/deep/page.md:1:1") && err.contains("maths/harmonics.toml"));
    t.write("private/part1/data/c2.json", C2);
    ok(&t.request(vec![page], Some("private")));
}

#[test]
fn bounded_files_and_private_root_policy() {
    let t = Temp::new();
    let page = t.chapter("part1/page.md", &format!("{EQ}\n{}", define(body())));
    t.write("src/part1/data/c2.json", C2);
    ok(&t.request(vec![page.clone()], None));
    let mut padded = C2.as_bytes().to_vec();
    padded.resize(1_048_576, b' ');
    t.write("src/part1/data/c2.json", &padded);
    ok(&t.request(vec![page.clone()], None));
    padded.push(b' ');
    t.write("src/part1/data/c2.json", &padded);
    fail(&t.request(vec![page.clone()], None), "exceeds 1048576");
    fs::remove_file(t.0.join("src/part1/data/c2.json")).unwrap();
    fail(&t.request(vec![page.clone()], None), "missing");
    fs::create_dir(t.0.join("src/part1/data/c2.json")).unwrap();
    fail(&t.request(vec![page.clone()], None), "regular file");
    for root in ["", "../private", "/private", "missing"] {
        fail(&t.request(vec![page.clone()], Some(root)), "data-root");
    }
    let page = t.chapter("part1/page.md", EQ);
    for reference in [
        "/secret-outside",
        "https://secret.invalid/data",
        "C:\\secret",
        "../../secret-outside",
    ] {
        let escaped = reference.replace('\\', "\\\\");
        let text = body().replace("data/c2.json", &escaped);
        let chapter = t.chapter("part1/definition.md", &define(&text));
        let err = fail(
            &t.request(vec![page.clone(), chapter], None),
            "data resolution failed",
        );
        assert!(
            !err.contains("secret-outside")
                && !err.contains("secret.invalid")
                && !err.contains("C:\\"),
            "{err}"
        );
    }
}

#[test]
fn diagnostics_preserve_context_without_payload() {
    let t = Temp::new();
    let page = t.chapter("part1/use.md", EQ);
    let definition = t.chapter("part1/definition.md", &define(body()));
    let mut data: serde_json::Value = serde_json::from_str(C2).unwrap();
    data["metadata"]["unrelated"] = "PRIVATE_PAYLOAD_SENTINEL".into();
    data["series"][0]
        .as_object_mut()
        .unwrap()
        .remove("frequency_hz");
    t.write("src/part1/data/c2.json", serde_json::to_vec(&data).unwrap());
    let err = fail(
        &t.request(vec![page.clone(), definition.clone()], None),
        "frequency_hz",
    );
    assert!(err.contains("part1/use.md:1:1") && err.contains("part1/definition.md:1:1"));
    assert!(!err.contains("PRIVATE_PAYLOAD_SENTINEL"));
    data = serde_json::from_str(C2).unwrap();
    data["series"][1]["partial"] = 1.into();
    t.write("src/part1/data/c2.json", serde_json::to_vec(&data).unwrap());
    fail(
        &t.request(vec![page.clone(), definition.clone()], None),
        "DuplicateCoordinate",
    );
    t.write("src/part1/data/c2.json", C2);
    for (expr, expected) in [
        ("log2(0)", "coordinate 1"),
        ("1 / 0", "coordinate 1"),
        ("interval", "dependency cycle"),
        ("log2(", "TOML literal bytes"),
    ] {
        let text = body().replace("1200 * log2(next(frequency_hz) / frequency_hz)", expr);
        let def = t.chapter("part1/definition.md", &define(&text));
        let err = fail(&t.request(vec![page.clone(), def], None), expected);
        assert!(err.contains("part1/definition.md"), "{err}");
    }
    let bad = t.chapter(
        "part1/definition.md",
        &define("schema = [\nPRIVATE_PAYLOAD_SENTINEL\n"),
    );
    let err = fail(&t.request(vec![page, bad], None), "unclosed array");
    assert!(!err.contains("PRIVATE_PAYLOAD_SENTINEL"));
}

#[cfg(unix)]
#[test]
fn symlinks_cannot_escape_either_root() {
    use std::os::unix::fs::symlink;
    let t = Temp::new();
    let page = t.chapter("part1/use.md", EQ);
    let definition = t.chapter("part1/definition.md", &define(body()));
    t.write("outside/c2.json", C2);
    fs::create_dir_all(t.0.join("src/part1/data")).unwrap();
    symlink(
        t.0.join("outside/c2.json"),
        t.0.join("src/part1/data/c2.json"),
    )
    .unwrap();
    let err = fail(
        &t.request(vec![page.clone(), definition.clone()], None),
        "escapes permitted root",
    );
    assert!(!err.contains(t.0.to_str().unwrap()));
    symlink(t.0.parent().unwrap(), t.0.join("private-link")).unwrap();
    fail(
        &t.request(vec![page.clone(), definition.clone()], Some("private-link")),
        "data-root escapes",
    );
    fs::create_dir_all(t.0.join("private/part1/data")).unwrap();
    symlink(
        t.0.join("outside/c2.json"),
        t.0.join("private/part1/data/c2.json"),
    )
    .unwrap();
    fail(
        &t.request(vec![page, definition], Some("private")),
        "escapes permitted root",
    );
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &dest);
        } else {
            fs::copy(entry.path(), dest).unwrap();
        }
    }
}

#[test]
fn real_host_private_inputs_do_not_ship() {
    let t = Temp::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/between-the-harmonics");
    let book = t.0.join("book");
    copy_tree(&example, &book);
    let config = fs::read_to_string(book.join("book.toml")).unwrap().replace(
        "[preprocessor.mathscribe]",
        "[preprocessor.mathscribe]\ndata-root = \"private\"",
    );
    fs::write(book.join("book.toml"), config).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(C2).unwrap();
    json["metadata"]["secret"] = "PRIVATE_PAYLOAD_SENTINEL".into();
    fs::create_dir_all(book.join("private/part1/data")).unwrap();
    fs::write(
        book.join("private/part1/data/c2.json"),
        serde_json::to_vec(&json).unwrap(),
    )
    .unwrap();
    fs::remove_file(book.join("src/part1/data/c2.json")).unwrap();
    let host = std::env::var_os("MDBOOK_054")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from("/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook")
        });
    let bin = Path::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .parent()
        .unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin.to_owned())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let output = Command::new(host)
        .arg("build")
        .arg(&book)
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let html = fs::read_to_string(book.join("book/part1/second.html")).unwrap();
    assert!(math(&html).contains("<mfrac><msub><mi>f</mi>"));
    assert!(!book.join("book/private").exists() && !book.join("book/part1/data/c2.json").exists());
    assert!(!html.contains("PRIVATE_PAYLOAD_SENTINEL"));
}

#[test]
fn original_toml_span_maps_to_unicode_crlf_source() {
    let t = Temp::new();
    let bad = body().replace("1200 * log2(next(frequency_hz) / frequency_hz)", "log2(");
    let text = format!("é 🎵\n\n{}", define(&bad)).replace('\n', "\r\n");
    let literal = text.find("\"log2(\"").unwrap();
    let prefix = &text[..literal];
    let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
    let col = prefix.rsplit('\n').next().unwrap().chars().count() + 1;
    let chapter = t.chapter("part1/bad.md", &text);
    let err = fail(&t.request(vec![chapter], None), "TOML literal bytes");
    assert!(err.contains(&format!("interval at {line}:{col}")), "{err}");
    assert!(err.contains("html"));
    let empty = t.chapter("part1/empty.md", "```mathscribe,define\n```\n");
    let err = fail(&t.request(vec![empty], None), "invalid document");
    assert!(!err.contains("unclosed Mathscribe fence"));
}

#[cfg(unix)]
#[test]
fn chapter_aliases_share_physical_definition_identity() {
    use std::os::unix::fs::symlink;
    let t = Temp::new();
    let ideal = include_str!("../examples/between-the-harmonics/src/part1/maths/ideal.toml");
    let original = t.chapter("part1/definition.md", &define(ideal));
    symlink(
        t.0.join("src/part1/definition.md"),
        t.0.join("src/part1/alias.md"),
    )
    .unwrap();
    let alias = Chapter::new("Alias", define(ideal), "part1/alias.md", vec![]);
    let page = t.chapter("part1/use.md", &EQ.replace("harmonics", "ideal"));
    let result = ok(&t.request(vec![original, alias, page], None));
    assert!(!content(&result, 0).contains("mathscribe,define"));
    assert!(!content(&result, 1).contains("mathscribe,define"));
    assert!(content(&result, 2).contains("<math "));
}

fn values(text: &str) -> Vec<String> {
    text.match_indices("<span class=\"mathscribe-value\">")
        .map(|(start, _)| {
            let end = text[start..].find("</span>").unwrap() + start + "</span>".len();
            let doc = roxmltree::Document::parse(&text[start..end]).unwrap();
            let root = doc.root_element();
            assert!(root.children().all(|n| n.is_text()));
            root.text().unwrap_or_default().to_owned()
        })
        .collect()
}

#[test]
fn typed_values_variants_and_real_edit() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let source = concat!(
        "{{#ms harmonics param:threshold precision=0}} ",
        "{{#ms harmonics::first-below coordinate}} ",
        "{{#ms harmonics::first-below field:partial}} ",
        "{{#ms harmonics::first-below next:partial}} ",
        "{{#ms harmonics::first-below result:interval}} ",
        "{{#ms harmonics::first-repeated-key field:midi.name}} ",
        "{{#ms harmonics::22 coordinate}} ",
        "{{#ms harmonics::22 field:midi.number}} ",
        "{{#ms harmonics::17 result:interval}} ",
        "{{#ms harmonics::first-below coordinate variant=narrow}} ",
        "{{#ms harmonics::first-below coordinate}} ",
        "{{#ms harmonics::first-below result:interval precision=6}}"
    );
    let page = t.chapter("part1/use.md", source);
    let definition = t.chapter("part1/definition.md", &define(body()));
    let mut request = t.request(vec![page.clone(), definition.clone()], None);
    request[0]["config"]["preprocessor"] = serde_json::json!({
        "mathscribe": {"variants": {"narrow":{"threshold":90}}}
    });
    let result = ok(&request);
    assert_eq!(
        values(content(&result, 0)),
        [
            "100",
            "17",
            "17",
            "18",
            "98.95 cents",
            "F♯6",
            "22",
            "90",
            "98.95 cents",
            "19",
            "17",
            "98.954592 cents"
        ]
    );
    let edited = t.chapter(
        "part1/definition.md",
        &define(&body().replace("threshold = 100", "threshold = 90")),
    );
    request[1]["items"] = serde_json::json!([]);
    let edited_request = {
        let mut r = t.request(vec![page, edited], None);
        r[0]["config"]["preprocessor"] = request[0]["config"]["preprocessor"].clone();
        r
    };
    let edited_values = values(content(&ok(&edited_request), 0));
    assert_eq!(edited_values[0], "90");
    assert_eq!(edited_values[1], "19");
    assert_eq!(edited_values[2], "19");
    assert_eq!(edited_values[3], "20");
    assert_eq!(edited_values[4], "88.80 cents");
    assert_eq!(edited_values[8], "98.95 cents");
    assert_eq!(edited_values[5], "F♯6");
}

#[test]
fn grammar_errors_are_atomic_and_located() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let definition = t.chapter("part1/definition.md", &define(body()));
    for (directive, expected) in [
        ("harmonics", "missing selector"),
        ("harmonics:: coordinate", "missing anchor"),
        ("harmonics::17 next:partial", "named selection"),
        ("harmonics::first-below field:", "selector operand"),
        ("harmonics::first-below result:bad.name", "selector operand"),
        ("harmonics::first-below result:bad-name", "selector operand"),
        (
            "harmonics::9007199254740992 coordinate",
            "coordinate out of range",
        ),
        ("harmonics::17.5 coordinate", "decimal integer"),
        ("harmonics::1e2 coordinate", "decimal integer"),
        ("harmonics::first-below coord", "unknown selector"),
        ("harmonics param:threshold precision=16", "precision must"),
        ("harmonics param:threshold precision=-1", "precision must"),
        ("harmonics param:threshold precision=1.5", "precision must"),
        (
            "harmonics param:threshold precision=2 precision=3",
            "duplicate precision",
        ),
        ("harmonics param:threshold variant=", "variant name"),
        (
            "harmonics param:threshold variant=narrow variant=narrow",
            "duplicate variant",
        ),
        ("harmonics param:threshold mystery=2", "unknown option"),
        ("harmonics param:threshold trailing", "invalid option"),
        ("harmonics param:unknown", "unknown name"),
        ("harmonics::missing coordinate", "unknown name"),
        ("harmonics::first-below field:missing", "missing"),
        ("harmonics::first-below result:missing", "unknown name"),
        (
            "harmonics param:threshold variant=missing",
            "unknown variant",
        ),
        ("harmonics::33 next:partial", "named selection"),
        ("harmonics::999 coordinate", "unavailable coordinate"),
    ] {
        let text = format!("é 🎵\r\n\r\nBefore {{{{#ms {directive}}}}}");
        let page = t.chapter("part1/use.md", &text);
        let err = fail(&t.request(vec![page, definition.clone()], None), expected);
        assert!(err.contains("part1/use.md"), "{directive}: {err}");
    }
    for config in [
        serde_json::json!({"narrow":{"threshold":"bad"}}),
        serde_json::json!({"narrow":7}),
        serde_json::json!({"bad.name":{"threshold":1}}),
    ] {
        let mut request = t.request(vec![definition.clone()], None);
        request[0]["config"]["preprocessor"] =
            serde_json::json!({"mathscribe":{"variants":config}});
        fail(&request, "invalid Mathscribe configuration");
    }
    let page = t.chapter(
        "part1/use.md",
        "{{#ms harmonics param:threshold variant=bad}}",
    );
    let mut request = t.request(vec![page, definition], None);
    request[0]["config"]["preprocessor"] =
        serde_json::json!({"mathscribe":{"variants":{"bad":{"missing":4}}}});
    fail(&request, "unknown parameter missing");
}

#[test]
fn precision_does_not_change_selection_and_irregular_next_uses_order() {
    let t = Temp::new();
    let mut data: serde_json::Value = serde_json::from_str(C2).unwrap();
    let rows = data["series"].as_array_mut().unwrap();
    rows.truncate(3);
    rows[0]["partial"] = 2.into();
    rows[1]["partial"] = 5.into();
    rows[2]["partial"] = 9.into();
    rows.swap(0, 2);
    t.write("src/part1/data/c2.json", serde_json::to_vec(&data).unwrap());
    let def = t.chapter(
        "part1/definition.md",
        &define(&body().replace("step = 1", "")),
    );
    let page = t.chapter("part1/use.md", "{{#ms harmonics::first-below coordinate}}");
    let err = fail(&t.request(vec![page, def], None), "no match");
    assert!(err.contains("selection display"));

    t.write("src/part1/data/c2.json", C2);
    let def = t.chapter(
        "part1/definition.md",
        &define(&body().replace("threshold = 100", "threshold = 98.953")),
    );
    let page = t.chapter(
        "part1/use.md",
        &[
            "{{#ms harmonics::first-below coordinate precision=0}}",
            "{{#ms harmonics::first-below coordinate precision=2}}",
            "{{#ms harmonics::first-below coordinate precision=6}}",
            "{{#ms harmonics::first-below coordinate precision=15}}",
        ]
        .join(" "),
    );
    assert_eq!(
        values(content(&ok(&t.request(vec![page, def], None)), 0)),
        ["18", "18", "18", "18"]
    );

    let mut data: serde_json::Value = serde_json::from_str(C2).unwrap();
    let rows = data["series"].as_array_mut().unwrap();
    rows.truncate(3);
    for (row, key) in rows.iter_mut().zip([2, 5, 9]) {
        row["partial"] = key.into();
    }
    rows.swap(0, 2);
    t.write("src/part1/data/c2.json", serde_json::to_vec(&data).unwrap());
    let def = t.chapter(
        "part1/definition.md",
        &define(
            &body()
                .replace("step = 1", "")
                .replace("threshold = 100", "threshold = 2000"),
        ),
    );
    let page = t.chapter("part1/use.md", "{{#ms harmonics::first-below coordinate}} {{#ms harmonics::first-below next:partial}} {{#ms harmonics::+2 coordinate}}");
    let result = ok(&t.request(vec![page, def.clone()], None));
    assert_eq!(values(content(&result, 0)), ["2", "5", "2"]);
    let page = t.chapter(
        "part1/use.md",
        "{{#ms harmonics::first-repeated-key next:partial}}",
    );
    fail(&t.request(vec![page, def], None), "no match");
}

#[test]
fn markdown_literal_boundaries_and_live_containers() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let def = t.chapter("part1/definition.md", &define(body()));
    let literal = concat!(
        "`{{#ms bad param:x}}`\n\n",
        "    {{#ms bad param:x}}\n\n",
        "````markdown\n```\n{{#ms bad param:x}}\n```\n````\n\n",
        "\\{{#ms bad param:x}}\n\n",
        "[label](https://example.org/{{#ms-bad}})\n\n",
        "<!-- {{#ms bad param:x}} -->\n\n",
        "<div>\n{{#ms bad param:x}}\n</div>\n\n"
    );
    let text = format!(
        "{literal}é 🎵 <em>{{{{#ms bad param:x}}}}</em> {{{{#ms harmonics param:threshold precision=0}}}}<br> {{{{#ms harmonics::22 coordinate}}}}{{{{#ms harmonics::22 field:midi.number}}}}\r\n"
    );
    let page = t.chapter("part1/use.md", &text);
    let result = ok(&t.request(vec![page, def.clone()], None));
    let out = content(&result, 0);
    assert!(out.starts_with(literal));
    assert!(out.contains("<em>{{#ms bad param:x}}</em>"));
    assert_eq!(values(out), ["100", "22", "90"]);
    assert!(out.ends_with("\r\n"));
    for text in [
        "- {{#ms harmonics param:threshold}}",
        "> {{#ms harmonics param:threshold}}",
        "- item\n\n  {{#ms harmonics param:threshold}}",
    ] {
        let page = t.chapter("part1/use.md", text);
        fail(
            &t.request(vec![page, def.clone()], None),
            "inside lists or quotes",
        );
    }
}

#[test]
fn real_html_preserves_hostile_text_and_eight_values() {
    let t = Temp::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/between-the-harmonics");
    let book = t.0.join("book");
    copy_tree(&example, &book);
    let hostile = "<script>alert('x')</script> & *bold* `code` | {{#ms bad param:x}} \\";
    let mut data: serde_json::Value = serde_json::from_str(C2).unwrap();
    data["series"][21]["midi"]["name"] = hostile.into();
    fs::write(
        book.join("src/part1/data/c2.json"),
        serde_json::to_vec(&data).unwrap(),
    )
    .unwrap();
    let host = std::env::var_os("MDBOOK_054")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from("/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook")
        });
    let bin = Path::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .parent()
        .unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin.to_owned())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let build = |dest: &str| {
        let output = Command::new(&host)
            .arg("build")
            .arg(&book)
            .arg("--dest-dir")
            .arg(t.0.join(dest))
            .env("PATH", &path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        fs::read_to_string(t.0.join(dest).join("part1/second.html")).unwrap()
    };
    let html = build("html-before");
    let actual = values(&html);
    assert_eq!(
        &actual[..8],
        ["100", "17", "18", "98.95 cents", "22", "23", hostile, "90"]
    );
    assert!(!html.contains("<script>alert"));
    assert!(actual.contains(&"98.954592 cents".to_owned()));
    let source = book.join("src/part1/definition.md");
    let original = fs::read_to_string(&source).unwrap();
    fs::write(
        source,
        original.replace("threshold = 100", "threshold = 90"),
    )
    .unwrap();
    let edited = values(&build("html-after"));
    assert_eq!(
        &edited[..8],
        ["90", "19", "20", "88.80 cents", "22", "23", hostile, "90"]
    );
    assert!(edited.contains(&"98.95 cents".to_owned()));
}

#[test]
fn link_labels_and_successor_failures() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let last = format!(
        "{}\n[select.last]\nfirst = \"partial == 33\"\nsymbol = \"n_last\"\n",
        body()
    );
    let def = t.chapter("part1/definition.md", &define(&last));
    let page = t.chapter("part1/use.md",
        "[{{#ms harmonics param:threshold precision=0}}](https://example.org/{{#ms}}) and *{{#ms harmonics::+22 coordinate}}*");
    let result = ok(&t.request(vec![page, def.clone()], None));
    let text = content(&result, 0);
    assert_eq!(values(text), ["100", "22"]);
    assert!(text.contains("https://example.org/{{#ms}}"));
    let page = t.chapter("part1/use.md", "{{#ms harmonics::last next:partial}}");
    let err = fail(
        &t.request(vec![page, def], None),
        "unavailable coordinate 33",
    );
    assert!(!err.contains("selection display"));
}

#[test]
fn variants_are_order_independent_for_inline_and_equations() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let def = t.chapter("part1/definition.md", &define(body()));
    let sequences = [
        [
            "",
            " variant=narrow",
            "",
            " variant=equivalent",
            " variant=base",
        ],
        [
            " variant=narrow",
            "",
            " variant=narrow",
            " variant=base",
            " variant=equivalent",
        ],
    ];
    for (i, sequence) in sequences.into_iter().enumerate() {
        let mut text = String::new();
        for option in sequence {
            text.push_str(&format!(
                "{{{{#ms harmonics::first-below coordinate{option}}}}} "
            ));
        }
        text.push_str("\n\n```mathscribe,equation\ncalculation='harmonics'\nexpression='interval'\nvariant='narrow'\n```\n");
        let page = t.chapter("part1/use.md", &text);
        let mut request = t.request(vec![page, def.clone()], None);
        request[0]["config"]["preprocessor"] = serde_json::json!({"mathscribe":{"variants":{
            "narrow":{"threshold":90}, "equivalent":{"threshold":90}, "base":{"threshold":100}
        }}});
        let result = ok(&request);
        assert_eq!(
            values(content(&result, 0)),
            if i == 0 {
                vec!["17", "19", "17", "19", "17"]
            } else {
                vec!["19", "17", "19", "17", "19"]
            }
        );
        assert!(content(&result, 0).contains("<math"));
    }
}

#[test]
fn forbidden_xml_text_fails_without_leaking_payload() {
    let t = Temp::new();
    let mut data: serde_json::Value = serde_json::from_str(C2).unwrap();
    data["series"][0]["midi"]["name"] = "private\u{1}payload".into();
    t.write("src/part1/data/c2.json", serde_json::to_vec(&data).unwrap());
    let def = t.chapter("part1/definition.md", &define(body()));
    let page = t.chapter("part1/use.md", "{{#ms harmonics::1 field:midi.name}}");
    let err = fail(&t.request(vec![page, def], None), "forbidden in XML");
    assert!(err.contains("part1/use.md:1:1") && !err.contains("private"));
}

#[test]
fn link_classes_share_inline_eligibility_in_every_container() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let def = t.chapter("part1/definition.md", &define(body()));
    let directive = "{{#ms harmonics param:threshold precision=0}}";
    let implicit = format!(
        "<https://example.org/{{{{#ms}}}}> <person@example.org>\n\n\
         [{directive}][] and [{directive}]\n\n\
         [{directive}]: https://example.org/implicit\n"
    );
    let literals = concat!(
        "- `{{#ms invalid param:x}}`\n",
        "- [label](https://example.org/{{#ms}})\n",
        "- ![{{#ms invalid param:x}}](https://example.org/image)\n",
        "- <em>{{#ms invalid param:x}}</em>\n"
    );
    let source = format!(
        "é 🎵 Before {{{{#ms\r\nharmonics param:threshold precision=0}}}} after.\r\n\r\n\
         [{{{{#ms\nharmonics param:threshold precision=0}}}}](https://example.org/inline) and \
         [{{{{#ms  \nharmonics param:threshold precision=0}}}}][key].\n\n\
         [key]: https://example.org/reference\n\n{implicit}\n{literals}"
    );
    let page = t.chapter("part1/use.md", &source);
    let result = ok(&t.request(vec![page, def.clone()], None));
    let out = content(&result, 0);
    assert_eq!(values(out), ["100", "100", "100"]);
    assert!(out.contains(&implicit) && out.ends_with(literals));
    assert!(out.contains("](https://example.org/inline)") && out.contains("][key]"));
    assert!(out.starts_with("é 🎵 Before "));
    for prefix in ["- ", "- item\n\n  ", "> ", "> item\n>\n> "] {
        for link in [
            format!("[{directive}](https://example.org/)"),
            format!("[{directive}][key]"),
            "[{{#ms\nharmonics param:threshold precision=0}}](https://example.org/)".to_owned(),
        ] {
            let source = format!("é 🎵\n\n{prefix}{link}\n\n[key]: https://example.org/\n");
            let page = t.chapter("part1/use.md", &source);
            let error = fail(
                &t.request(vec![page, def.clone()], None),
                "inside lists or quotes",
            );
            assert!(
                error.contains("part1/use.md") && error.contains("inline request at"),
                "{error}"
            );
        }
    }
}

#[test]
fn real_host_preserves_explicit_and_implicit_link_targets() {
    let t = Temp::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/between-the-harmonics");
    let book = t.0.join("book");
    copy_tree(&example, &book);
    let source = book.join("src/part1/second.md");
    let mut page = fs::read_to_string(&source).unwrap();
    let directive = "{{#ms harmonics param:threshold precision=0}}";
    page.push_str(&format!(
        "\n[{{{{#ms\nharmonics param:threshold precision=0}}}}](https://example.org/inline) \
         and [{directive}][key].\n\n\
         [{directive}][] and [{directive}].\n\n\
         <https://example.org/{{{{#ms}}}}> <person@example.org>\n\n\
         [key]: https://example.org/reference\n\
         [{directive}]: https://example.org/implicit\n"
    ));
    fs::write(source, page).unwrap();
    let host = std::env::var_os("MDBOOK_054")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from("/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook")
        });
    let bin = Path::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .parent()
        .unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin.to_owned())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let output = Command::new(host)
        .arg("build")
        .arg(&book)
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let html = fs::read_to_string(book.join("book/part1/second.html")).unwrap();
    for target in ["inline", "reference"] {
        let start = html
            .find(&format!("<a href=\"https://example.org/{target}\">"))
            .unwrap();
        let end = html[start..].find("</a>").unwrap() + start;
        assert_eq!(values(&html[start..end]), ["100"]);
    }
    let implicit: Vec<_> = html
        .match_indices("<a href=\"https://example.org/implicit\">")
        .collect();
    assert_eq!(implicit.len(), 2);
    for (start, _) in implicit {
        let end = html[start..].find("</a>").unwrap() + start;
        assert!(html[start..end].contains(directive));
        assert!(values(&html[start..end]).is_empty());
    }
    assert!(html.contains("href=\"mailto:person@example.org\""));
}
