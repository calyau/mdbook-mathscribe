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
    let config = fs::read_to_string(book.join("book.toml"))
        .unwrap()
        .replace("[output.html]", "data-root = \"private\"\n\n[output.html]");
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
