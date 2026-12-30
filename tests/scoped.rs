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
    for name in ["population.json", "irregular.json"] {
        fs::rename(
            book.join("src/part1/data").join(name),
            book.join("private/part1/data").join(name),
        )
        .unwrap();
    }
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
    for name in ["population.json", "irregular.json"] {
        assert!(!book.join("book/part1/data").join(name).exists());
    }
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

fn fence(kind: &str, body: &str) -> String {
    format!("\n```mathscribe,{kind}\n{body}\n```\n")
}
fn xml_block<'a>(source: &'a str, open: &str, close: &str) -> &'a str {
    let start = source.find(open).unwrap();
    let end = start + source[start..].find(close).unwrap() + close.len();
    &source[start..end]
}
fn table_rows(source: &str) -> Vec<(i64, Vec<String>)> {
    let doc = roxmltree::Document::parse(xml_block(source, "<table>", "</table>")).unwrap();
    let root = doc.root_element();
    assert!(root.children().any(|n| n.has_tag_name("caption")));
    for h in root
        .descendants()
        .filter(|n| n.has_tag_name("thead"))
        .flat_map(|n| n.descendants())
        .filter(|n| n.has_tag_name("th"))
    {
        assert_eq!(h.attribute("scope"), Some("col"));
    }
    root.descendants()
        .filter(|n| n.has_tag_name("tr") && n.attribute("data-coordinate").is_some())
        .map(|n| {
            let coordinate = n.attribute("data-coordinate").unwrap().parse().unwrap();
            let cells = n
                .children()
                .filter(|n| n.is_element())
                .map(|n| n.text().unwrap_or_default().to_owned())
                .collect();
            (coordinate, cells)
        })
        .collect()
}

#[test]
fn publication_domains_match_independent_logarithmic_oracles() {
    use mathscribe::{CoordinateRange, NumericColumn, TableColumn};
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let definition = t.chapter("part1/definition.md", &define(body()));
    let ideal = include_str!("../examples/between-the-harmonics/src/part1/maths/ideal.toml");
    t.write("src/part1/maths/ideal.toml", ideal);
    let raw = fence(
        "table",
        "calculation='harmonics'\ncaption='Raw'\ncolumns=['coordinate','field:frequency_hz','field:midi.number']\nprecision=15",
    );
    let mixed = fence(
        "table",
        "calculation='harmonics'\ncaption='Mixed'\ncolumns=['coordinate','field:frequency_hz','column:interval']\nprecision=15",
    );
    let generated = fence(
        "table",
        "calculation='ideal'\ncaption='Ideal'\ncolumns=['coordinate','column:interval']\nprecision=15",
    );
    let page = t.chapter("part1/views.md", &(raw + &mixed + &generated));
    let result = ok(&t.request(vec![page, definition], None));
    let html = content(&result, 0);
    let tables: Vec<_> = html
        .match_indices("<table>")
        .map(|(i, _)| table_rows(&html[i..]))
        .collect();
    let data: serde_json::Value = serde_json::from_str(C2).unwrap();
    let rows = data["series"].as_array().unwrap();
    assert_eq!(rows.len(), 33);
    assert_eq!(tables[0].len(), 33);
    for ((coordinate, cells), row) in tables[0].iter().zip(rows) {
        assert_eq!(*coordinate, row["partial"].as_i64().unwrap());
        assert!(
            (cells[1].parse::<f64>().unwrap() - row["frequency_hz"].as_f64().unwrap()).abs() < 1e-9
        );
        assert_eq!(
            cells[2].parse::<i64>().unwrap(),
            row["midi"]["number"].as_i64().unwrap()
        );
    }
    assert_eq!(tables[1].len(), 32);
    for ((coordinate, cells), pair) in tables[1].iter().zip(rows.windows(2)) {
        assert_eq!(*coordinate, pair[0]["partial"].as_i64().unwrap());
        let expected = 1200.0
            * (pair[1]["frequency_hz"].as_f64().unwrap()
                / pair[0]["frequency_hz"].as_f64().unwrap())
            .ln()
            / 2.0_f64.ln();
        let actual = cells[2]
            .strip_suffix(" cents")
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert!(
            (actual - expected).abs() < 1e-9,
            "{coordinate}: {actual} != {expected}"
        );
    }
    assert_eq!(tables[2].len(), 128);
    for (coordinate, cells) in &tables[2] {
        let expected =
            1200.0 * ((*coordinate as f64 + 1.0) / *coordinate as f64).ln() / 2.0_f64.ln();
        let actual = cells[1]
            .strip_suffix(" cents")
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert!(
            (actual - expected).abs() < 1e-9,
            "{coordinate}: {actual} != {expected}"
        );
    }
    // The same public domains and global annotation independently constrain clipping.
    let doc = mathscribe::Document::parse("ideal.toml", ideal).unwrap();
    let run = doc.evaluate_generated(&[]).unwrap();
    let p = run.publication();
    let range = Some(CoordinateRange::new(20, 24).unwrap());
    let table = p
        .table(
            &[TableColumn::Coordinate, TableColumn::Column("interval")],
            range,
        )
        .unwrap();
    let series = p.series(NumericColumn::Column("interval"), range).unwrap();
    let annotation = p
        .annotation("first-below", NumericColumn::Column("interval"), range)
        .unwrap();
    assert_eq!(table.domain(), series.domain());
    assert_eq!(table.domain().len(), 128);
    assert_eq!(table.rows().len(), 5);
    assert_eq!(annotation.matched().coordinate(), 17);
    assert!(!annotation.visible());
}

#[test]
fn publication_failures_and_empty_selection_are_distinct() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let def = t.chapter(
        "part1/definition.md",
        &define(&body().replace("threshold = 100", "threshold = 0")),
    );
    let positive = [
        fence("selection", "calculation='harmonics'\nselection='first-below'\nlatex=true"),
        fence("table", "calculation='harmonics'\ncaption='Empty'\ncolumns=['coordinate','column:interval']\nrange=[50,60]"),
    ].concat();
    let page = t.chapter("part1/views.md", &positive);
    let result = ok(&t.request(vec![page, def.clone()], None));
    let html = content(&result, 0);
    assert!(html.contains("no match in D") && html.contains("No rows in this range."));
    assert!(table_rows(html).is_empty());
    for (kind, body, expected) in [
        (
            "worked-example",
            "calculation='harmonics'\nexpression='interval'\nat='first-below'",
            "use a selection display",
        ),
        (
            "worked-example",
            "calculation='harmonics'\nexpression='interval'\nat='missing'",
            "unknown selection",
        ),
        (
            "worked-example",
            "calculation='harmonics'\nexpression='interval'\nat=33",
            "coordinate",
        ),
        (
            "worked-example",
            "calculation='harmonics'\nexpression='interval'\nat='17'",
            "unquoted integer",
        ),
        (
            "worked-example",
            "calculation='harmonics'\nexpression='interval'\nat=17.5",
            "invalid worked-example TOML",
        ),
        (
            "worked-example",
            "calculation='harmonics'\nexpression='interval'\nat=17\nprecision=16",
            "precision",
        ),
        (
            "selection",
            "calculation='harmonics'\nselection='missing'",
            "missing",
        ),
        (
            "equation",
            "calculation='harmonics'\nexpression='interval'\nprecision=2",
            "unknown field",
        ),
        (
            "equation",
            "calculation='harmonics'\nexpression='interval'\nlatex='true'",
            "invalid equation TOML",
        ),
        (
            "table",
            "calculation='harmonics'\ncaption='X'\ncolumns=['result:interval']",
            "invalid table column",
        ),
        (
            "table",
            "calculation='harmonics'\ncaption='X'\ncolumns=['column:missing']",
            "missing",
        ),
        (
            "table",
            "calculation='harmonics'\ncaption='X'\ncolumns=['coordinate']\nrange=[2,1]",
            "range",
        ),
        (
            "table",
            "calculation='harmonics'\ncaption='X'\ncolumns=['coordinate']\nrange=[1,2,3]",
            "range",
        ),
        (
            "table",
            "calculation='harmonics'\ncaption='X'\ncolumns=['coordinate']\nrange=[1.5,2]",
            "invalid table TOML",
        ),
        (
            "provenance",
            "calculation='harmonics'\nlatex=true",
            "unknown field",
        ),
    ] {
        let page = t.chapter("part1/views.md", &fence(kind, body));
        let request = t.request(vec![page, def.clone()], None);
        let out = run(&request);
        assert!(!out.status.success(), "unexpected success: {kind} {body}");
        let error = fail(&request, expected);
        assert!(
            error.contains("part1/views.md") && error.contains("html"),
            "{error}"
        );
    }
}

struct FixtureResolver;
impl mathscribe::DataResolver for FixtureResolver {
    type Error = mathscribe::DataError;
    fn resolve(
        &mut self,
        _: &mathscribe::DataRequest,
    ) -> Result<mathscribe::InputSource, Self::Error> {
        mathscribe::InputSource::new("part1/data/c2.json", "unversioned", "json", C2.as_bytes())
    }
}

fn definition_fields(html: &str) -> std::collections::BTreeMap<String, String> {
    let doc = roxmltree::Document::parse(xml_block(html, "<dl>", "</dl>")).unwrap();
    let mut fields = std::collections::BTreeMap::new();
    let mut children = doc.root_element().children().filter(|n| n.is_element());
    while let Some(label) = children.next() {
        assert!(label.has_tag_name("dt"));
        let value = children.next().unwrap();
        assert!(value.has_tag_name("dd"));
        fields.insert(
            label.text().unwrap().into(),
            value.text().unwrap_or_default().into(),
        );
    }
    fields
}

#[test]
fn publication_math_and_provenance_share_the_captured_run() {
    use mathscribe::{DisplaySettings, Document};
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let def = t.chapter("part1/definition.md", &define(body()));
    let mut source = String::new();
    for variant in ["", "variant='narrow'"] {
        for (kind, options) in [
            ("equation", "expression='interval'\nlatex=true"),
            (
                "worked-example",
                "expression='interval'\nat='first-below'\nprecision=6\nlatex=true",
            ),
            ("selection", "selection='first-below'\nlatex=true"),
            ("provenance", "precision=6"),
        ] {
            source.push_str(&fence(
                kind,
                &format!("calculation='harmonics'\n{options}\n{variant}"),
            ));
        }
    }
    let page = t.chapter("part1/views.md", &source);
    let mut request = t.request(vec![page, def], None);
    request[0]["config"]["preprocessor"] =
        serde_json::json!({"mathscribe":{"variants":{"narrow":{"threshold":90}}}});
    let result = ok(&request);
    let html = content(&result, 0);
    let maths: Vec<_> = html
        .match_indices("<math ")
        .map(|(i, _)| xml_block(&html[i..], "<math ", "</math>"))
        .collect();
    let codes: Vec<_> = html
        .match_indices("<pre><code>")
        .map(|(i, _)| {
            let doc =
                roxmltree::Document::parse(xml_block(&html[i..], "<pre><code>", "</pre>")).unwrap();
            doc.root_element()
                .first_element_child()
                .unwrap()
                .text()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(maths.len(), 6);
    assert_eq!(codes.len(), 6);
    let doc = Document::parse("part1/definition.md", body()).unwrap();
    let base = doc.evaluate(&mut FixtureResolver, &[]).unwrap();
    for (offset, threshold, coordinate) in [(0, 100.0, 17), (3, 90.0, 19)] {
        let run = base.replay(&[("threshold", threshold)]).unwrap();
        for (index, precision) in [(0, 2), (1, 6), (2, 2)] {
            let view = run.with_display_settings(DisplaySettings::new(precision).unwrap());
            let p = view.publication();
            let m = match index {
                0 => p.equation("interval").unwrap(),
                1 => p.worked("interval", coordinate).unwrap(),
                _ => p.selection("first-below").unwrap(),
            };
            assert_eq!(maths[offset + index], m.mathml());
            assert_eq!(codes[offset + index], m.latex());
        }
    }
    let provenance: Vec<_> = html
        .match_indices("<dl>")
        .map(|(i, _)| definition_fields(&html[i..]))
        .collect();
    assert_eq!(provenance.len(), 2);
    for (fields, threshold) in provenance.iter().zip([100.0, 90.0]) {
        let run = base
            .replay(&[("threshold", threshold)])
            .unwrap()
            .with_display_settings(DisplaySettings::new(6).unwrap());
        let p = run.provenance();
        assert_eq!(fields["Document"], p.document_id());
        assert_eq!(fields["Location"], "part1/definition.md");
        assert_eq!(fields["Source SHA-256"], p.source_sha256());
        assert_eq!(fields["Input SHA-256"], p.input().sha256());
        assert_eq!(fields["Input ID"], "part1/data/c2.json");
        assert_eq!(fields["Display precision"], "6");
        assert_eq!(fields["Run identity"], p.identity());
        assert_eq!(fields["Parameters"], format!("threshold = {threshold}"));
    }
}

#[test]
fn edited_source_moves_views_without_changing_fixed_rows() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let source = [
        "{{#ms harmonics::first-below coordinate}}".to_owned(),
        fence("worked-example", "calculation='harmonics'\nexpression='interval'\nat='first-below'\nlatex=true"),
        fence("selection", "calculation='harmonics'\nselection='first-below'"),
        fence("table", "calculation='harmonics'\ncaption='Fixed'\ncolumns=['coordinate','column:interval']\nrange=[16,19]"),
        fence("table", "calculation='harmonics'\ncaption='All intervals'\ncolumns=['coordinate','field:frequency_hz','column:interval']\nprecision=15"),
        fence("table", "calculation='harmonics'\ncaption='All observations'\ncolumns=['coordinate','field:frequency_hz','field:midi.number']\nprecision=15"),
        fence("equation", "calculation='harmonics'\nexpression='interval'"),
        fence("provenance", "calculation='harmonics'"),
    ].concat();
    let page = t.chapter("part1/views.md", &source);
    let original = t.chapter("part1/definition.md", &define(body()));
    let before = ok(&t.request(vec![page.clone(), original], None));
    let edited = t.chapter(
        "part1/definition.md",
        &define(&body().replace("threshold = 100", "threshold = 90")),
    );
    let after = ok(&t.request(vec![page, edited], None));
    let a = content(&before, 0);
    let b = content(&after, 0);
    assert_eq!(values(a), ["17"]);
    assert_eq!(values(b), ["19"]);
    let all_tables = |s: &str| {
        s.match_indices("<table>")
            .map(|(i, _)| table_rows(&s[i..]))
            .collect::<Vec<_>>()
    };
    let ta = all_tables(a);
    let tb = all_tables(b);
    assert_eq!(ta, tb);
    assert_eq!(ta.iter().map(Vec::len).collect::<Vec<_>>(), [4, 32, 33]);
    assert!(a.contains("1111.908652527544") && a.contains("1177.3150438526939"));
    assert!(b.contains("1242.7214351778434") && b.contains("1308.1278265029932"));
    let equations = |s: &str| {
        s.match_indices("<math ")
            .map(|(i, _)| xml_block(&s[i..], "<math ", "</math>").to_owned())
            .collect::<Vec<_>>()
    };
    let ma = equations(a);
    let mb = equations(b);
    assert_ne!(ma[0], mb[0]);
    assert_ne!(ma[1], mb[1]);
    assert_eq!(ma[2], mb[2]);
    let pa = definition_fields(a);
    let pb = definition_fields(b);
    assert_ne!(pa["Source SHA-256"], pb["Source SHA-256"]);
    assert_ne!(pa["Run identity"], pb["Run identity"]);
    assert_eq!(pa["Input SHA-256"], pb["Input SHA-256"]);
}

#[test]
fn real_host_exercise_book_views_and_literal_routes() {
    let t = Temp::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/between-the-harmonics");
    let book = t.0.join("book");
    copy_tree(&example, &book);
    let page = book.join("src/part1/second.md");
    let mut source = fs::read_to_string(&page).unwrap();
    // LinksPreprocessor consumes one backslash on the way to the plugin.
    source.push_str("\nLiteral routes: \\\\{{#ms unknown param:x}} and `{{#ms unknown param:x}}`.\n\n````markdown\n```mathscribe,selection\nselection='unknown'\n```\n````\n");
    fs::write(page, source).unwrap();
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
        .arg("--dest-dir")
        .arg(t.0.join("html"))
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let read = |p: &str| fs::read_to_string(t.0.join("html").join(p)).unwrap();
    let first = read("part1/second.html");
    assert!(first.contains("{{#ms unknown param:x}}"));
    assert!(first.contains("mathscribe,selection"));
    assert!(first.contains("pairs/index.html"));
    assert!(values(&first).starts_with(&[
        "100".into(),
        "17".into(),
        "18".into(),
        "98.95 cents".into()
    ]));
    let rows = table_rows(&first);
    assert_eq!(
        rows.iter().map(|r| r.0).collect::<Vec<_>>(),
        [16, 17, 18, 19]
    );
    let pairs = read("part1/pairs/index.html");
    assert!(values(&pairs).starts_with(&[
        "22".into(),
        "23".into(),
        "F♯6".into(),
        "90".into(),
        "76.96 cents".into()
    ]));
    let rows = table_rows(&pairs);
    assert_eq!(
        rows.iter().map(|r| r.0).collect::<Vec<_>>(),
        [20, 21, 22, 23, 24]
    );
    let data: serde_json::Value = serde_json::from_str(C2).unwrap();
    let f24 = data["series"][23]["frequency_hz"].as_f64().unwrap();
    let f25 = data["series"][24]["frequency_hz"].as_f64().unwrap();
    let expected = 1200.0 * (f25 / f24).ln() / 2.0_f64.ln();
    assert_eq!(rows[4].1[3], format!("{expected:.2} cents"));
    let precision = read("part1/precision.html");
    assert_eq!(
        values(&precision),
        [
            "98.95 cents",
            "98.953",
            "98.954592 cents",
            "18",
            "18",
            "18",
            "18"
        ]
    );
    assert_eq!(definition_fields(&precision)["Display precision"], "6");
    let beyond = read("part1/beyond.html");
    let tables: Vec<_> = beyond
        .match_indices("<table>")
        .map(|(i, _)| table_rows(&beyond[i..]))
        .collect();
    assert_eq!(tables[0][0].0, 33);
    assert_eq!(
        tables[1].iter().map(|r| r.0).collect::<Vec<_>>(),
        [127, 128]
    );
    assert_eq!(tables[2].iter().map(|r| r.0).collect::<Vec<_>>(), [127]);
    let p = definition_fields(&beyond);
    assert_eq!(p["Input"], "generated");
    assert!(p["Generated domain"].contains("count 128"));
    let successor = fs::read_to_string(book.join("src/part1/beyond.md")).unwrap()
        + "\n```mathscribe,worked-example\ncalculation='successor'\nexpression='interval'\nat=128\n```\n";
    fs::write(book.join("src/part1/beyond.md"), successor).unwrap();
    let host = std::env::var_os("MDBOOK_054")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from("/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook")
        });
    let path = std::env::join_paths(
        std::iter::once(bin.to_owned())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let failure = Command::new(host)
        .arg("build")
        .arg(&book)
        .arg("--dest-dir")
        .arg(t.0.join("failed-html"))
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("128"));
}

#[test]
fn precision_and_global_selection_use_unrounded_full_capture() {
    use mathscribe::{CoordinateRange, Document, NumericColumn, TableColumn};
    let doc = Document::parse(
        "part1/definition.md",
        &body().replace("threshold = 100", "threshold = 98.953"),
    )
    .unwrap();
    let run = doc.evaluate(&mut FixtureResolver, &[]).unwrap();
    let selection = run.selection("first-below").unwrap();
    assert_eq!(selection.first().unwrap().coordinate(), 18);
    assert!(run.column("interval").unwrap().row(17).unwrap().value() > 98.953);
    let data: serde_json::Value = serde_json::from_str(C2).unwrap();
    let rows = data["series"].as_array().unwrap();
    let matches = rows
        .windows(2)
        .filter(|p| p[0]["midi"]["number"] == p[1]["midi"]["number"])
        .map(|p| p[0]["partial"].as_i64().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(matches, [22, 25, 28, 30]);
    let base = doc
        .evaluate(&mut FixtureResolver, &[("threshold", 100.0)])
        .unwrap();
    let p = base.publication();
    let range = Some(CoordinateRange::new(20, 24).unwrap());
    let table = p
        .table(
            &[TableColumn::Coordinate, TableColumn::Column("interval")],
            range,
        )
        .unwrap();
    let series = p.series(NumericColumn::Column("interval"), range).unwrap();
    let annotation = p
        .annotation("first-below", NumericColumn::Column("interval"), range)
        .unwrap();
    assert_eq!(table.domain(), series.domain());
    assert_eq!(table.domain().len(), 32);
    assert_eq!(annotation.matched().coordinate(), 17);
    assert!(!annotation.visible());
    let last = table.rows().last().unwrap();
    assert_eq!(last.coordinate(), 24);
    let expected = 1200.0
        * (rows[24]["frequency_hz"].as_f64().unwrap() / rows[23]["frequency_hz"].as_f64().unwrap())
            .ln()
        / 2.0_f64.ln();
    let mathscribe::DataScalar::Number(actual) = last.cells()[1].value() else {
        panic!("expected numeric interval");
    };
    assert!((*actual - expected).abs() < 1e-9);

    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let def = t.chapter(
        "part1/definition.md",
        &define(&body().replace("threshold = 100", "threshold = 98.953")),
    );
    let mut source = String::new();
    for precision in [0, 2, 6, 15] {
        source.push_str(&fence("worked-example",&format!("calculation='harmonics'\nexpression='interval'\nat='first-below'\nprecision={precision}\nlatex=true")));
    }
    let page = t.chapter("part1/views.md", &source);
    let result = ok(&t.request(vec![page, def], None));
    let html = content(&result, 0);
    assert_eq!(html.matches("<math ").count(), 4);
    for (i, _) in html.match_indices("<math ") {
        let m = xml_block(&html[i..], "<math ", "</math>");
        assert!(m.contains("<mn>18</mn>") && m.contains("≈"));
    }
}

#[test]
fn real_host_escapes_publication_text_once() {
    let t = Temp::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/between-the-harmonics");
    let book = t.0.join("book");
    copy_tree(&example, &book);
    let hostile = "<script>x</script> & *bold* `code` | {{#ms missing param:x}}\n\n# heading";
    let mut data: serde_json::Value = serde_json::from_str(C2).unwrap();
    data["series"][21]["midi"]["name"] = hostile.into();
    fs::write(
        book.join("src/part1/data/c2.json"),
        serde_json::to_vec(&data).unwrap(),
    )
    .unwrap();
    let unit = "<x> & *u* `q` |";
    let def = book.join("src/part1/definition.md");
    let text = fs::read_to_string(&def).unwrap().replace(
        "unit = \"cents\"",
        &format!("unit = {}", serde_json::to_string(unit).unwrap()),
    );
    fs::write(def, text).unwrap();
    let page = book.join("src/part1/second.md");
    let mut source = fs::read_to_string(&page).unwrap();
    source.push_str(&fence("table",&format!("calculation='harmonics'\ncaption={}\ncolumns=['coordinate','field:midi.name','column:interval']\nrange=[22,22]",serde_json::to_string(hostile).unwrap())));
    fs::write(page, source).unwrap();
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
    let out = Command::new(host)
        .arg("build")
        .arg(&book)
        .arg("--dest-dir")
        .arg(t.0.join("html"))
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let html = fs::read_to_string(t.0.join("html/part1/second.html")).unwrap();
    assert!(!html.contains("<script>x</script>"));
    let table = html.match_indices("<table>").last().unwrap().0;
    let block = xml_block(&html[table..], "<table>", "</table>");
    let doc = roxmltree::Document::parse(block).unwrap();
    assert_eq!(
        doc.descendants()
            .find(|n| n.has_tag_name("caption"))
            .unwrap()
            .text(),
        Some(hostile)
    );
    let cells: Vec<_> = doc.descendants().filter(|n| n.has_tag_name("td")).collect();
    assert_eq!(cells[0].text(), Some(hostile));
    assert!(cells[1].text().unwrap().ends_with(unit));
    assert!(cells.iter().all(|n| n.children().all(|c| c.is_text())));
}

#[test]
fn numeric_variant_configuration_rejects_objects_at_protocol_boundary() {
    let t = Temp::new();
    t.write("src/part1/data/c2.json", C2);
    let definition = t.chapter("part1/definition.md", &define(body()));
    let page = t.chapter(
        "part1/use.md",
        "{{#ms harmonics::first-below coordinate variant=precise}}",
    );
    let mut request = t.request(vec![page, definition], None);
    for value in [
        serde_json::json!({"$serde_json::private::Number":"90"}),
        serde_json::json!({"number":90}),
        serde_json::json!("sensitive-override-payload"),
        serde_json::json!(true),
        serde_json::json!([90]),
        serde_json::Value::Null,
    ] {
        request[0]["config"]["preprocessor"] = serde_json::json!({
            "mathscribe":{"variants":{"precise":{"threshold":value}}}
        });
        let error = fail(&request, "invalid Mathscribe configuration");
        assert!(
            !error.contains("private::Number") && !error.contains("sensitive-override-payload")
        );
    }
    let mut old = request.clone();
    old[0]["mdbook_version"] = "0.4.52".into();
    fail(&old, "requires mdBook 0.5.4, received 0.4.52");
    for (threshold, expected) in [(90.0, "19"), (98.953, "18"), (100.0, "17")] {
        request[0]["config"]["preprocessor"] = serde_json::json!({
            "mathscribe":{"variants":{"precise":{"threshold":threshold}}}
        });
        assert_eq!(values(content(&ok(&request), 0)), [expected]);
    }
    for variants in [
        serde_json::json!(["bad"]),
        serde_json::json!({"precise": 90}),
        serde_json::json!({"precise": {"threshold": {"nested": 90}}}),
    ] {
        request[0]["config"]["preprocessor"] =
            serde_json::json!({"mathscribe":{"variants":variants}});
        fail(&request, "invalid Mathscribe configuration");
    }
}

#[test]
fn real_host_distinguishes_numeric_variants_from_authored_tables() {
    use mdbook_preprocessor::config::Config;
    use std::collections::BTreeMap;
    // Native Config.get sees the original TOML types. The preprocessor
    // protocol separately checks its original JSON numeric tokens.
    let config: Config =
        "[book]\ntitle='Test'\n[preprocessor.mathscribe.variants.precise]\nthreshold=98.953\n"
            .parse()
            .unwrap();
    let variants: BTreeMap<String, BTreeMap<String, f64>> = config
        .get("preprocessor.mathscribe.variants")
        .unwrap()
        .unwrap();
    assert_eq!(variants["precise"]["threshold"], 98.953);
    let config: Config = "[book]\ntitle='Test'\n[preprocessor.mathscribe.variants.precise]\nthreshold={ \"$serde_json::private::Number\" = \"90\" }\n"
        .parse().unwrap();
    assert!(
        config
            .get::<BTreeMap<String, BTreeMap<String, f64>>>("preprocessor.mathscribe.variants")
            .is_err()
    );

    let t = Temp::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/between-the-harmonics");
    let book = t.0.join("book");
    copy_tree(&example, &book);
    let config_path = book.join("book.toml");
    let original = fs::read_to_string(&config_path).unwrap();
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
        Command::new(&host)
            .arg("build")
            .arg(&book)
            .arg("--dest-dir")
            .arg(t.0.join(dest))
            .env("PATH", &path)
            .output()
            .unwrap()
    };
    let valid = build("valid");
    assert!(
        valid.status.success(),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    let html = fs::read_to_string(t.0.join("valid/part1/precision.html")).unwrap();
    assert_eq!(values(&html).last().unwrap(), "18");
    for (i, invalid) in [
        "{ \"$serde_json::private::Number\" = \"90\" }",
        "\"90\"",
        "true",
        "[90]",
        "{ nested = 90 }",
        "nan",
        "inf",
        "-inf",
    ]
    .into_iter()
    .enumerate()
    {
        let config = original.replace("threshold = 98.953", &format!("threshold = {invalid}"));
        fs::write(&config_path, config).unwrap();
        let result = build(&format!("invalid-{i}"));
        assert!(!result.status.success(), "accepted invalid variant {i}");
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(
            error.contains("Mathscribe configuration")
                || error.contains("preprocessor input")
                || error.contains("preprocessor context"),
            "{error}"
        );
        assert!(!error.contains("private::Number"));
    }
}

#[test]
fn real_rebuild_observes_input_edit_and_repair() {
    let t = Temp::new();
    let book = t.0.join("book");
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/between-the-harmonics"),
        &book,
    );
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
    let build = || {
        let out = Command::new(&host)
            .arg("build")
            .arg(&book)
            .arg("--dest-dir")
            .arg(t.0.join("html"))
            .env("PATH", &path)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    let explain = |reference: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
            .current_dir(&book)
            .args(["explain", reference, "--from", "src/part1/second.md"])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let read = |file: &str| fs::read_to_string(t.0.join("html/part1").join(file)).unwrap();
    let data_path = book.join("src/part1/data/c2.json");
    let original = fs::read_to_string(&data_path).unwrap();
    let data: serde_json::Value = serde_json::from_str(&original).unwrap();
    let old = data["series"][17]["frequency_hz"].as_f64().unwrap();
    let replacement = (old * 1.01).to_string();
    let edited = original.replacen("1177.3150438526939", &replacement, 1);
    assert_ne!(original, edited);
    let mut states = Vec::new();
    let mut raw_tables = Vec::new();
    for (bytes, selected) in [(&original, 17), (&edited, 18), (&original, 17)] {
        fs::write(&data_path, bytes).unwrap();
        build();
        let html = read("second.html");
        let beyond = read("beyond.html");
        let tables: Vec<_> = beyond
            .match_indices("<table>")
            .map(|(i, _)| table_rows(&beyond[i..]))
            .collect();
        assert_eq!(
            tables.iter().map(Vec::len).collect::<Vec<_>>(),
            [1, 2, 1, 33, 32, 128]
        );
        raw_tables.push(tables[3].clone());
        let population = read("population.html");
        let pop_rows = table_rows(&population);
        assert_eq!(
            pop_rows[0].1,
            [
                "1",
                "0",
                "10",
                "1.000000",
                "1.000000 days",
                "1.000000 log units per day"
            ]
        );
        assert_eq!(
            pop_rows[1].1,
            [
                "2",
                "1",
                "20",
                "2.000000",
                "3.000000 days",
                "0.666667 log units per day"
            ]
        );
        assert_eq!(population.matches("no match in D").count(), 2);
        let irregular = read("irregular.html");
        assert!(irregular.contains(">succ</mi>") && irregular.contains("<mn>20</mn>"));
        assert_eq!(
            table_rows(&irregular)
                .iter()
                .map(|r| r.0)
                .collect::<Vec<_>>(),
            [2, 5]
        );
        let rows = table_rows(&html);
        assert_eq!(
            rows.iter().map(|r| r.0).collect::<Vec<_>>(),
            [16, 17, 18, 19]
        );
        let parsed: serde_json::Value = serde_json::from_str(bytes).unwrap();
        let f = |n: usize| parsed["series"][n - 1]["frequency_hz"].as_f64().unwrap();
        let oracle = |n: usize| 1200. * (f(n + 1) / f(n)).ln() / 2.0_f64.ln();
        for (n, cells) in rows {
            let n = n as usize;
            assert_eq!(cells[1], format!("{:.2}", f(n)));
            assert_eq!(cells[2], format!("{:.2} cents", oracle(n)));
        }
        let trace = explain("harmonics::first-below result:interval");
        assert!(trace.contains(&format!("first coordinate: {selected}")));
        assert!(
            trace.contains(&format!("Raw: {}", oracle(selected)))
                || trace.lines().any(|l| l
                    .strip_prefix("Raw: ")
                    .and_then(|v| v.parse::<f64>().ok())
                    .is_some_and(|v| (v - oracle(selected)).abs() < 1e-9))
        );
        let narrow = explain("harmonics::first-below result:interval variant=narrow");
        let expected_narrow = if selected == 18 { 18 } else { 19 };
        assert!(narrow.contains(&format!("first coordinate: {expected_narrow}")));
        let fixed = explain("harmonics::17 result:interval");
        let maths: Vec<_> = html
            .match_indices("<math ")
            .map(|(i, _)| xml_block(&html[i..], "<math ", "</math>"))
            .collect();
        // The fixed worked example includes actual substituted frequency values.
        assert!(maths.last().unwrap().contains("1111.908652527544"));
        let expected_frequency = if selected == 18 {
            &replacement[..]
        } else {
            "1177.3150438526939"
        };
        assert!(maths.last().unwrap().contains(expected_frequency));
        assert!(
            maths
                .last()
                .unwrap()
                .contains(&format!("{:.6}", oracle(17)))
        );
        let provenance = definition_fields(&html);
        assert!(trace.contains(&provenance["Input SHA-256"]));
        assert!(trace.contains(&provenance["Source SHA-256"]));
        states.push((
            provenance["Input SHA-256"].clone(),
            provenance["Source SHA-256"].clone(),
            fixed,
        ));
    }
    assert_eq!(raw_tables[0], raw_tables[2]);
    let changed_raw: Vec<_> = raw_tables[0]
        .iter()
        .zip(&raw_tables[1])
        .filter_map(|(a, b)| (a != b).then_some(a.0))
        .collect();
    assert_eq!(changed_raw, [18]);
    assert_eq!(states[0], states[2]);
    assert_ne!(states[0].0, states[1].0);
    assert_eq!(states[0].1, states[1].1);
    assert_ne!(states[0].2, states[1].2);
}
