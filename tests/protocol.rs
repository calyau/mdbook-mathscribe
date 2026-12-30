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
const IDEAL: &str = include_str!("../examples/between-the-harmonics/src/part1/maths/ideal.toml");
const EQUATION: &str =
    "```mathscribe,equation\ncalculation = \"ideal\"\nexpression = \"interval\"\n```\n";

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "mdbook-mathscribe-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("src")).unwrap();
        Self(path)
    }
    fn write(&self, path: &str, contents: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
    fn chapter(&self, path: &str, content: &str) -> Chapter {
        self.write(&format!("src/{path}"), content);
        Chapter::new("Chapter", content.into(), path, vec!["Parent".into()])
    }
    fn request(&self, chapters: Vec<Chapter>) -> serde_json::Value {
        let ctx = PreprocessorContext::new(self.0.clone(), Config::default(), "html".into());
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
fn success(input: &serde_json::Value) -> serde_json::Value {
    let output = run(input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn failure(input: &serde_json::Value, expected: &str) -> String {
    let output = run(input);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains(expected), "{stderr}");
    stderr
}

#[test]
fn negotiation_and_bad_input() {
    let bin = env!("CARGO_BIN_EXE_mdbook-mathscribe");
    let supported = Command::new(bin)
        .args(["supports", "html"])
        .output()
        .unwrap();
    assert!(supported.status.success() && supported.stdout.is_empty());
    assert!(
        Command::new(bin)
            .args(["supports", "epub"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(
        !Command::new(bin)
            .args(["supports", "pdf"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(!Command::new(bin).arg("bad").status().unwrap().success());
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"{").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success() && out.stdout.is_empty() && !out.stderr.is_empty());
    let t = Temp::new();
    let mut request = t.request(vec![Chapter::new_draft("Draft", vec![])]);
    let valid = request.clone();
    request[0]["mdbook_version"] = "0.4.52".into();
    // mdBook 0.4 serializes Book.sections, while 0.5 requires Book.items.
    request[1] = serde_json::json!({"sections": []});
    let error = failure(&request, "requires mdBook 0.5.4, received 0.4.52");
    assert!(!error.contains("missing field `items`"), "{error}");
    request[0]["mdbook_version"] = "0.5.4".into();
    failure(&request, "invalid mdBook 0.5.4 Book");
    request[1] = serde_json::json!({"items": "invalid"});
    failure(&request, "invalid mdBook 0.5.4 Book");
    success(&valid);
    request[1] = valid[1].clone();
    request[0]["renderer"] = "epub".into();
    success(&request);
    request[0]["renderer"] = "pdf".into();
    failure(&request, "unsupported renderer");
}

#[test]
fn nested_source_and_metadata_and_literals() {
    let t = Temp::new();
    t.write("src/part1/maths/ideal.toml", IDEAL);
    let literal = format!(
        "\n````markdown\n{EQUATION}````\n\n`mathscribe,equation`\n\n    ```mathscribe,equation\n    bad\n    ```\n"
    );
    let prefix = "é 🎵\r\n\r\n";
    let text = format!("{prefix}{EQUATION}{literal}");
    let mut chapter = t.chapter("part1/README.md", &text);
    chapter.path = Some("part1/index.md".into());
    chapter.number = Some(vec![1].into_iter().collect());
    chapter
        .sub_items
        .push(BookItem::Chapter(t.chapter("part1/second.md", EQUATION)));
    chapter
        .sub_items
        .push(BookItem::Chapter(Chapter::new_draft("Draft", vec![])));
    let request = t.request(vec![chapter]);
    let mut result = success(&request);
    let content = result["items"][0]["Chapter"]["content"].as_str().unwrap();
    assert_eq!(content.matches("<math").count(), 1);
    assert!(content.contains("<mfrac") && content.contains("<msub"));
    assert!(content.starts_with(prefix) && content.ends_with(&literal));
    let child = &result["items"][0]["Chapter"]["sub_items"][0]["Chapter"]["content"];
    assert!(child.as_str().unwrap().contains("<math"));
    result["items"][0]["Chapter"]["content"] = request[1]["items"][0]["Chapter"]["content"].clone();
    result["items"][0]["Chapter"]["sub_items"][0]["Chapter"]["content"] =
        request[1]["items"][0]["Chapter"]["sub_items"][0]["Chapter"]["content"].clone();
    assert_eq!(result, request[1]);
}

#[test]
fn strict_errors_and_atomicity() {
    let t = Temp::new();
    t.write("src/maths/ideal.toml", IDEAL);
    for (fence, expected) in [
        ("```mathscribe\nx\n```", "invalid or missing operation"),
        (
            "```mathscribe, equation\nx\n```",
            "invalid or missing operation",
        ),
        ("```mathscribe,wat\nx\n```", "invalid or missing operation"),
        ("```mathscribe,table\nx\n```", "invalid table TOML"),
        (
            "```mathscribe,equation\ncalculation='ideal'\nexpression='interval'\nextra=2\n```",
            "unknown field",
        ),
        (
            "```mathscribe,equation\ncalculation='ideal'\ncalculation='ideal'\nexpression='interval'\n```",
            "invalid equation TOML",
        ),
        (
            "```mathscribe,equation\ncalculation='ideal'\n```",
            "missing field",
        ),
        (
            "```mathscribe,equation\ncalculation=' ' \nexpression='interval'\n```",
            "nonempty",
        ),
        (
            "```mathscribe,equation\ncalculation='missing'\nexpression='interval'\n```",
            "visible calculations: ideal",
        ),
        (
            "```mathscribe,equation\ncalculation='ideal'\nexpression='missing'\n```",
            "missing",
        ),
        (
            "- Item\n\n  ```mathscribe,equation\n  calculation='ideal'\n  expression='interval'\n  ```",
            "inside lists or quotes",
        ),
        ("```mathscribe,selection\nx\n```", "invalid selection TOML"),
        (
            "> ```mathscribe,equation\n> calculation='ideal'\n> expression='interval'\n> ```",
            "inside lists or quotes",
        ),
    ] {
        let chapter = t.chapter("test.md", &format!("{EQUATION}\né\r\n{fence}"));
        let error = failure(&t.request(vec![chapter]), expected);
        assert!(
            error.contains("html") && error.contains("test.md"),
            "{error}"
        );
    }
    let mut draft = Chapter::new_draft("Draft", vec![]);
    draft.content = EQUATION.into();
    failure(&t.request(vec![draft]), "needs a chapter source path");
}

#[test]
fn scopes_and_collisions() {
    let t = Temp::new();
    t.write("src/a/maths/one.toml", IDEAL);
    t.write("src/b/maths/two.toml", &IDEAL.replace("1200 *", "2400 *"));
    let a = t.chapter("a/deep/page.md", EQUATION);
    let b = t.chapter("b/page.md", EQUATION);
    let result = success(&t.request(vec![a.clone(), b.clone()]));
    let a_html = result["items"][0]["Chapter"]["content"].as_str().unwrap();
    let b_html = result["items"][1]["Chapter"]["content"].as_str().unwrap();
    assert_ne!(a_html, b_html);
    let reversed = success(&t.request(vec![b, a]));
    assert_eq!(a_html, reversed["items"][1]["Chapter"]["content"]);
    let sibling = t.chapter("c/page.md", EQUATION);
    failure(&t.request(vec![sibling]), "unknown calculation");
    t.write("src/maths/root.toml", IDEAL);
    let error = failure(&t.request(vec![]), "duplicate calculation ideal");
    assert!(error.contains("root.toml") && error.contains("one.toml"));
    fs::remove_file(t.0.join("src/maths/root.toml")).unwrap();
    t.write("src/a/maths/another.toml", IDEAL);
    failure(&t.request(vec![]), "duplicate calculation ideal");
}

#[test]
fn config_and_path_boundaries() {
    let t = Temp::new();
    t.write("alternate/shared/ideal.toml", IDEAL);
    t.write("alternate/page.md", EQUATION);
    let chapter = Chapter::new("Page", EQUATION.into(), "page.md", vec![]);
    let mut request = t.request(vec![chapter]);
    request[0]["config"]["book"]["src"] = "alternate".into();
    request[0]["config"]["preprocessor"] = serde_json::json!({"mathscribe":{"directory":"shared"}});
    success(&request);
    for directory in ["../shared", "/shared", "a/b", ".", ""] {
        request[0]["config"]["preprocessor"]["mathscribe"]["directory"] = directory.into();
        failure(&request, "one normal path component");
    }
    request[0]["config"]["preprocessor"]["mathscribe"]["directory"] = "shared".into();
    for path in ["../page.md", "/page.md", "missing.md"] {
        request[1]["items"][0]["Chapter"]["source_path"] = path.into();
        failure(
            &request,
            if path == "missing.md" {
                "cannot resolve chapter"
            } else {
                "unsafe chapter"
            },
        );
    }
    t.write("src/maths/huge.toml", &"x".repeat(65_537));
    failure(&t.request(vec![]), "exceeds 65536");
}

#[cfg(unix)]
#[test]
fn escaping_symlink_and_nonregular_definition() {
    use std::os::unix::fs::symlink;
    let t = Temp::new();
    t.write("outside.toml", IDEAL);
    fs::create_dir(t.0.join("src/maths")).unwrap();
    symlink(t.0.join("outside.toml"), t.0.join("src/maths/link.toml")).unwrap();
    let error = failure(&t.request(vec![]), "escapes permitted root");
    assert!(!error.contains(t.0.to_str().unwrap()));
    fs::remove_file(t.0.join("src/maths/link.toml")).unwrap();
    fs::create_dir(t.0.join("src/maths/dir.toml")).unwrap();
    failure(&t.request(vec![]), "regular file");
}

#[test]
fn real_host_builds_html() {
    let host = std::env::var_os("MDBOOK_054")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("mdbook"));
    let version = Command::new(&host)
        .arg("--version")
        .output()
        .expect("mdBook 0.5.4 is required");
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        "mdbook v0.5.4"
    );
    let t = Temp::new();
    let bin = Path::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .parent()
        .unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin.to_owned())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/between-the-harmonics");
    let out = Command::new(host)
        .arg("build")
        .arg(example)
        .arg("--dest-dir")
        .arg(t.0.join("book"))
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let html = fs::read_to_string(t.0.join("book/html/part1/index.html")).unwrap();
    assert_eq!(html.matches("<math").count(), 1);
    assert!(html.contains("<mfrac") && html.contains("<msub") && html.contains(">2</mn>"));
    assert_eq!(html.matches("mathscribe,equation").count(), 1);
    assert!(html.contains("calculation = "));
    let c2 = fs::read_to_string(t.0.join("book/html/part1/second.html")).unwrap();
    assert_eq!(c2.matches("<math ").count(), 4);
    assert!(c2.contains("<mfrac><msub><mi>f</mi>") && c2.contains("<mo>+</mo><mn>1</mn>"));
    let definition = fs::read_to_string(t.0.join("book/html/part1/definition.html")).unwrap();
    assert!(!definition.contains("mathscribe,define"));
    assert_eq!(
        fs::read(t.0.join("book/html/part1/data/c2.json")).unwrap(),
        include_bytes!("../examples/between-the-harmonics/src/part1/data/c2.json")
    );
}

#[test]
fn positions_and_literal_html_are_preserved() {
    let t = Temp::new();
    t.write("src/maths/ideal.toml", IDEAL);
    let literal =
        "<!--\n```mathscribe,equation\nbad\n```\n-->\r\n\r\n\\```mathscribe,equation\r\n\r\n";
    let text = format!("{literal}{EQUATION}{EQUATION}");
    let chapter = t.chapter("page.md", &text);
    let result = success(&t.request(vec![chapter]));
    let content = result["items"][0]["Chapter"]["content"].as_str().unwrap();
    assert!(content.starts_with(literal));
    assert_eq!(content.matches("<math").count(), 2);
    let chapter = t.chapter("page.md", "é 🎵\r\n\r\n```mathscribe,equation\r\ncalculation='absent'\r\nexpression='interval'\r\n```\r\n");
    let error = failure(&t.request(vec![chapter]), "unknown calculation");
    assert!(error.contains("html page.md:3:1"), "{error}");
}
