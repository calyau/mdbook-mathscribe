use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/between-the-harmonics"
);
const C2: &str = include_str!("../examples/between-the-harmonics/src/part1/data/c2.json");
const IDEAL: &str = include_str!("../examples/between-the-harmonics/src/part1/maths/ideal.toml");

struct Book(PathBuf);
impl Book {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "mathscribe-cli-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn example() -> Self {
        let book = Self::new();
        copy(Path::new(EXAMPLE), &book.0);
        book
    }
    fn write(&self, path: &str, content: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    fn config(&self) {
        self.write("book.toml", "[book]\ntitle='Test'\n[preprocessor.mathscribe]\nafter=['index','links']\n[output.html]\n");
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
            .current_dir(&self.0)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }
    fn good(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stderr.is_empty());
        String::from_utf8(out.stdout).unwrap()
    }
    fn bad(&self, args: &[&str], expected: &str) -> String {
        let out = self.run(args);
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains(expected), "{args:?}: {error}");
        assert!(!error.contains(self.0.to_str().unwrap()), "{error}");
        error
    }
    fn snapshot(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(dir).unwrap() {
                let entry = entry.unwrap();
                if entry.file_type().unwrap().is_dir() {
                    walk(root, &entry.path(), out);
                } else {
                    out.insert(
                        entry.path().strip_prefix(root).unwrap().into(),
                        fs::read(entry.path()).unwrap(),
                    );
                }
            }
        }
        let mut result = BTreeMap::new();
        walk(&self.0, &self.0, &mut result);
        result
    }
}
impl Drop for Book {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &dest);
        } else {
            fs::copy(entry.path(), dest).unwrap();
        }
    }
}

#[test]
fn commands_share_values_and_are_read_only() {
    let b = Book::example();
    let before = b.snapshot();
    assert!(b.good(&["check"]).contains("valid"));
    let list = b.good(&["list"]);
    assert!(list.contains("harmonics  scope=src/part1  embedded  src/part1/definition.md:7:1"));
    assert!(list.contains("ideal  scope=src/part1  external  src/part1/maths/ideal.toml"));
    let explain = |s| b.good(&["explain", s, "--from", "src/part1/second.md"]);
    let selected = explain("harmonics::first-below result:interval");
    assert!(
        selected.contains("first coordinate: 17") && selected.contains("Raw: 98.95459223036794")
    );
    assert!(selected.contains("Published: \"98.95 cents\""));
    assert!(selected.contains("1177.3150438526939") && selected.contains("1111.908652527544"));
    assert!(
        selected.contains("Field frequency_hz at 18 (next")
            && selected.contains("Field frequency_hz at 17 (current")
    );
    let narrow = explain("harmonics::first-below result:interval variant=narrow");
    assert!(
        narrow.contains("first coordinate: 19") && narrow.contains("Published: \"88.80 cents\"")
    );
    let fixed = explain("harmonics::17 result:interval variant=narrow");
    assert!(fixed.contains("Derived interval at 17") && fixed.contains("Raw: 98.95459223036794"));
    assert!(!fixed.contains("Selection first-below"));
    assert!(
        explain("harmonics param:threshold variant=narrow").contains("Origin: parameter threshold")
    );
    assert!(explain("harmonics::22 field:midi.name").contains("Raw: \"F♯6\""));
    assert!(explain("harmonics::22 field:midi.number").contains("Raw: 90"));
    assert!(explain("harmonics::22 coordinate").contains("original index 21"));
    let refs = b.good(&["references", "harmonics"]);
    assert!(
        refs.contains("src/part1/second.md:")
            && refs.contains("worked-example")
            && refs.contains("inline")
    );
    assert!(!refs.contains("  define"));
    assert_eq!(refs, b.good(&["references", "harmonics"]));
    assert_eq!(before, b.snapshot());
    b.bad(
        &["references", "harmoncs", "--from", "src/part1/second.md"],
        "did you mean harmonics",
    );
    b.bad(
        &[
            "explain",
            "harmonics::17 result:interval",
            "--from",
            "src/part1/missing.md",
        ],
        "actual SUMMARY chapter",
    );
    b.bad(
        &["explain", "harmonics param:threshold"],
        "invalid arguments",
    );
    assert!(b.good(&["--help"]).contains("Usage:"));
    assert!(b.good(&["--version"]).contains("0.1.0"));
    assert_eq!(before, b.snapshot());
}

#[test]
fn unused_validation_scopes_and_absence() {
    let b = Book::new();
    b.config();
    b.write(
        "src/SUMMARY.md",
        "# Summary\n- [A](a/page.md)\n- [B](b/page.md)\n",
    );
    b.write("src/a/page.md", "{{#ms ideal::first-below coordinate}}\n");
    b.write("src/b/page.md", "# B\n");
    b.write("src/a/maths/x.toml", IDEAL);
    b.write("src/b/maths/x.toml", &IDEAL.replace("1200 *", "1100 *"));
    assert_eq!(b.good(&["list"]).matches("ideal  scope=").count(), 2);
    let refs = b.good(&["references", "ideal"]);
    assert_eq!(refs.matches("scope=").count(), 2);
    assert!(refs.contains("src/a/page.md:1:1") && refs.contains("(no uses)"));
    let only_b = b.good(&["references", "ideal", "--from", "src/b/page.md"]);
    assert!(only_b.contains("(no uses)") && !only_b.contains("src/a/page.md"));
    b.write(
        "src/b/maths/x.toml",
        &IDEAL.replace("1200 * log2((n + 1) / n)", "log2(0)"),
    );
    assert!(b.good(&["list"]).contains("src/b/maths/x.toml"));
    assert!(b.good(&["references", "ideal"]).contains("scope=src/b"));
    b.bad(&["check"], "coordinate 1");
    b.write(
        "src/b/maths/x.toml",
        &IDEAL.replace("threshold = 100", "threshold = 0"),
    );
    b.write("src/b/page.md", "~~~mathscribe,selection\ncalculation='ideal'\nselection='first-below'\n~~~\n\n~~~mathscribe,table\ncalculation='ideal'\ncaption='Empty'\ncolumns=['coordinate','column:interval']\nrange=[200,201]\n~~~\n");
    b.good(&["check"]);
    b.write("src/b/page.md", "{{#ms ideal::first-below coordinate}}\n");
    b.bad(&["check"], "use a selection display");
    b.write(
        "src/b/maths/x.toml",
        &IDEAL.replace("threshold = 100", "threshold = 0"),
    );
    b.write("src/SUMMARY.md", "# Summary\n- [Missing](missing.md)\n");
    let missing = b.snapshot();
    for args in [
        vec!["check"],
        vec!["list"],
        vec!["references", "ideal"],
        vec![
            "explain",
            "ideal param:threshold",
            "--from",
            "src/missing.md",
        ],
    ] {
        b.bad(&args, "cannot read chapter");
        assert_eq!(missing, b.snapshot());
    }
}

#[test]
fn derived_lineage_recurses_and_raw_origins_remain_typed() {
    let b = Book::example();
    let path = "src/part1/definition.md";
    let text = fs::read_to_string(b.0.join(path)).unwrap();
    let text = text.replace("[select.first-below]", "[derive.double]\nexpression = \"interval * 2\"\ndescription = \"Double\"\nunit = \"cents\"\n\n[derive.quad]\nexpression = \"double * 2\"\ndescription = \"Quadruple\"\nunit = \"cents\"\n\n[select.first-below]");
    b.write(path, &text);
    let trace = b.good(&[
        "explain",
        "harmonics::17 result:quad",
        "--from",
        "src/part1/second.md",
    ]);
    assert!(
        trace.contains("Derived quad at 17")
            && trace.contains("Derived double at 17")
            && trace.contains("Derived interval at 17")
    );
    assert!(trace.contains("Expression: double * 2") && trace.contains("Field frequency_hz at 18"));
    let generated = b.good(&[
        "explain",
        "ideal::128 result:interval",
        "--from",
        "src/part1/beyond.md",
    ]);
    assert!(
        generated.contains("Input kind: generated")
            && generated.contains("Derived interval at 128")
    );
    assert!(!generated.contains(b.0.to_str().unwrap()));
    let mut data: serde_json::Value = serde_json::from_str(C2).unwrap();
    data["series"][16]["midi"]["name"] = "x\ny".into();
    b.write(
        "src/part1/data/c2.json",
        &serde_json::to_string(&data).unwrap(),
    );
    let raw = b.good(&[
        "explain",
        "harmonics::17 field:midi.name",
        "--from",
        "src/part1/second.md",
    ]);
    assert!(raw.contains("Raw: \"x\\ny\""));
    assert!(raw.contains("raw field \"midi.name\", coordinate 17"));
    data["series"][16]["midi"]["name"] = "x\u{1}y".into();
    b.write(
        "src/part1/data/c2.json",
        &serde_json::to_string(&data).unwrap(),
    );
    b.bad(
        &[
            "explain",
            "harmonics::17 field:midi.name",
            "--from",
            "src/part1/second.md",
        ],
        "forbidden in XML",
    );
}

#[test]
fn native_order_guards_and_renderer_configuration() {
    let b = Book::new();
    b.config();
    b.write("src/SUMMARY.md", "# Summary\n- [A](./part/README.md)\n");
    b.write("src/part/maths/ideal.toml", IDEAL);
    let page = "# A\n\n\\{{#ms ideal param:threshold}}\n\n\\\\{{#ms absent param:x}}\n\n~~~text\n{{#title A title}}\n{{#include private}}\n~~~\n";
    b.write("src/part/README.md", page);
    b.bad(&["check"], "unsupported links helper include");
    for helper in ["rustdoc_include", "playground", "playpen"] {
        b.write(
            "src/part/README.md",
            &format!("~~~text\n{{{{#{helper} private}}}}\n~~~\n"),
        );
        b.bad(&["list"], helper);
    }
    b.write(
        "src/part/README.md",
        &page.replace("{{#include private}}", "\\{{#include private}}"),
    );
    b.good(&["check"]);
    let refs = b.good(&["references", "ideal", "--from", "src/part/README.md"]);
    assert_eq!(refs.matches("  inline").count(), 1);
    b.bad(
        &[
            "explain",
            "ideal param:threshold",
            "--from",
            "src/part/index.md",
        ],
        "actual SUMMARY chapter",
    );
    b.write("book.toml", "[book]\ntitle='Test'\n[preprocessor.other]\nbefore=['mathscribe']\n[preprocessor.mathscribe]\nafter=['index','links']\n");
    b.bad(&["check"], "unsupported earlier preprocessor \"other\"");
    b.write("book.toml", "[book]\ntitle='Test'\n[preprocessor.other]\nbefore=['mathscribe']\nrenderers=['epub']\n[preprocessor.later]\nafter=['mathscribe']\n[preprocessor.mathscribe]\nafter=['index','links']\n");
    b.good(&["check"]);
    b.write("book.toml", "[book]\ntitle='Test'\n[preprocessor.mathscribe]\nafter=['other']\n[preprocessor.other]\nafter=['mathscribe']\n");
    b.bad(&["check"], "cyclic");
    for field in ["command=5", "optional='yes'"] {
        b.write("book.toml", &format!("[book]\ntitle='Test'\n[preprocessor.mathscribe]\n[preprocessor.later]\nafter=['mathscribe']\n{field}\n"));
        b.bad(&["check"], "invalid preprocessor configuration");
    }
    b.write("book.toml", "[book]\ntitle='Test'\n[preprocessor.mathscribe]\n[preprocessor.later]\nafter=['mathscribe']\ncommand='never-run'\noptional=true\n");
    b.good(&["check"]);
    b.write("book.toml", "[book]\ntitle='Test'\n[build]\nuse-default-preprocessors=false\n[preprocessor.links]\nrenderers=['epub']\n[preprocessor.mathscribe]\nafter=['links']\n");
    b.write("src/part/README.md", "# A\n\n\\{{#ms absent param:x}}\n");
    b.good(&["check"]);
    b.write(
        "book.toml",
        "[book]\ntitle='Test'\n[preprocessor.mathscribe]\nrenderers=['epub']\n",
    );
    b.bad(&["check"], "not enabled for html");
}

#[test]
fn actual_host_agrees_on_transformed_literals_and_bom() {
    let b = Book::new();
    b.config();
    b.write(
        "src/SUMMARY.md",
        "# Summary\n- [A](./part/README.md)\n  - [Child](part/child.md)\n- [Draft]()\n",
    );
    b.write("src/part/maths/ideal.toml", IDEAL);
    b.write("src/part/README.md", "\u{feff}\u{feff}# A\n\n\\{{#ms ideal param:threshold precision=0}}\n\n\\\\{{#ms absent param:x}}\n\n~~~text\n{{#ms absent param:x}}\n~~~\n\n{{#title Changed title}}\n");
    b.write("src/part/child.md", "# Child\n");
    b.good(&["check"]);
    let refs = b.good(&["references", "ideal"]);
    assert_eq!(refs.matches("  inline").count(), 1);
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
        .arg(&b.0)
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let html = fs::read_to_string(b.0.join("book/part/index.html")).unwrap();
    assert_eq!(html.matches("class=\"mathscribe-value\"").count(), 1);
    assert!(html.contains("{{#ms absent param:x}}") && html.contains("Changed title"));
}

#[test]
fn native_environment_and_private_root() {
    let b = Book::example();
    let config = fs::read_to_string(b.0.join("book.toml")).unwrap().replace(
        "[preprocessor.mathscribe]",
        "[preprocessor.mathscribe]\ndata-root='private'",
    );
    b.write("book.toml", &config);
    b.write("private/part1/data/c2.json", C2);
    fs::remove_file(b.0.join("src/part1/data/c2.json")).unwrap();
    for name in ["population.json", "irregular.json"] {
        fs::rename(
            b.0.join("src/part1/data").join(name),
            b.0.join("private/part1/data").join(name),
        )
        .unwrap();
    }
    b.good(&["check"]);
    let before = b.snapshot();
    let out = Command::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .current_dir(&b.0)
        .env(
            "MDBOOK_PREPROCESSOR__MATHSCRIBE__VARIANTS__NARROW__THRESHOLD",
            "95",
        )
        .args([
            "explain",
            "harmonics::first-below coordinate variant=narrow",
            "--from",
            "src/part1/second.md",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("first coordinate: 18")
    );
    assert_eq!(before, b.snapshot());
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
    let host_out = Command::new(host)
        .arg("build")
        .arg(&b.0)
        .arg("--dest-dir")
        .arg(b.0.join("rendered"))
        .env("PATH", path)
        .env(
            "MDBOOK_PREPROCESSOR__MATHSCRIBE__VARIANTS__NARROW__THRESHOLD",
            "95",
        )
        .output()
        .unwrap();
    assert!(
        host_out.status.success(),
        "{}",
        String::from_utf8_lossy(&host_out.stderr)
    );
    let html = fs::read_to_string(b.0.join("rendered/part1/second.html")).unwrap();
    assert!(html.contains(r#"class="mathscribe-value">93.60 cents"#));
}

#[test]
fn unused_missing_data_is_checked_and_authored_marker_is_rejected() {
    let b = Book::example();
    b.write("src/part1/maths/unused.toml", "schema=1\nid='unused'\n[data]\nsource='../data/missing.json'\nrecords='series'\norder-by='partial'\n[derive.test]\nexpression='partial * 2'\ndescription='Twice'\n");
    b.good(&["list"]);
    b.good(&["references", "unused"]);
    b.bad(&["check"], "data resolution failed");
    b.write("book.toml", "[book]\ntitle='Test'\n[preprocessor.mathscribe]\n[preprocessor.mathscribe.variants.bad]\nthreshold={ '$serde_json::private::Number'='90' }\n");
    b.bad(&["check"], "variants require numeric overrides");
}

#[test]
fn native_environment_objects_keep_their_types() {
    let b = Book::example();
    let run = |value: &str| {
        Command::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
            .current_dir(&b.0)
            .env(
                "MDBOOK_PREPROCESSOR__MATHSCRIBE__VARIANTS__NARROW__THRESHOLD",
                value,
            )
            .args(["check"])
            .output()
            .unwrap()
    };
    for value in [
        "true",
        "\"95\"",
        "{\"$serde_json::private::Number\":\"95\"}",
    ] {
        let out = run(value);
        assert!(!out.status.success() && out.stdout.is_empty());
        assert!(
            String::from_utf8(out.stderr)
                .unwrap()
                .contains("variants require numeric overrides")
        );
    }
    assert!(run("95").status.success());
}

#[test]
fn native_toml_syntax_and_ancestor_environment() {
    let b = Book::new();
    // TOML 1.1 supports the hexadecimal escape in a basic string.
    b.write("book.toml", "[book]\ntitle='Test'\n[preprocessor.mathscribe]\nafter=['index','links']\n[preprocessor.mathscribe.variants.narrow]\nthreshold=100\n[output.html]\n");
    let config = fs::read_to_string(b.0.join("book.toml"))
        .unwrap()
        .replace("title='Test'", "title=\"\\x41\"");
    b.write("book.toml", &config);
    b.write("src/SUMMARY.md", "# Summary\n- [Page](page.md)\n");
    b.write("src/maths/ideal.toml", IDEAL);
    b.write(
        "src/page.md",
        "{{#ms ideal::first-below coordinate variant=narrow}}\n",
    );
    b.good(&["check"]);
    let out = Command::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .current_dir(&b.0)
        .env(
            "MDBOOK_PREPROCESSOR__MATHSCRIBE__VARIANTS",
            r#"{"narrow":{"threshold":90}}"#,
        )
        .args([
            "explain",
            "ideal::first-below coordinate variant=narrow",
            "--from",
            "src/page.md",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("Parameter threshold: 90")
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
    let out = Command::new(host)
        .arg("build")
        .arg(&b.0)
        .arg("--dest-dir")
        .arg(b.0.join("rendered"))
        .env("PATH", path)
        .env(
            "MDBOOK_PREPROCESSOR__MATHSCRIBE__VARIANTS",
            r#"{"narrow":{"threshold":90}}"#,
        )
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let html = fs::read_to_string(b.0.join("rendered/page.html")).unwrap();
    assert!(
        html.contains(r#"class="mathscribe-value">19</span>"#),
        "{html}"
    );
}

#[test]
fn environment_can_repair_a_malformed_native_processor() {
    let b = Book::new();
    b.write(
        "book.toml",
        "[book]\ntitle='Test'\n[preprocessor]\nmathscribe=5\n[output.html]\n",
    );
    b.write("src/SUMMARY.md", "# Summary\n- [Page](page.md)\n");
    b.write("src/maths/ideal.toml", IDEAL);
    b.write(
        "src/page.md",
        "{{#ms ideal::first-below coordinate variant=narrow}}\n",
    );
    b.bad(&["check"], "invalid preprocessor configuration");
    let out = Command::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .current_dir(&b.0)
        .env(
            "MDBOOK_PREPROCESSOR__MATHSCRIBE__VARIANTS",
            r#"{"narrow":{"threshold":90}}"#,
        )
        .args(["check"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn references_scope_errors_identify_known_context_without_partial_output() {
    let b = Book::example();
    let valid = b.good(&["references", "harmonics", "--from", "src/part1/second.md"]);
    assert!(valid.contains("src/part1/second.md:") && valid.contains("scope=src/part1"));

    let summary = fs::read_to_string(b.0.join("src/SUMMARY.md")).unwrap();
    b.write(
        "src/SUMMARY.md",
        &format!("{summary}\n- [Outside](outside.md)\n"),
    );
    b.write(
        "src/outside.md",
        "# Outside\n\n{{#ms harmonics::17 result:interval}}\n",
    );
    let before = b.snapshot();
    let error = b.bad(&["references", "harmonics"], "src/outside.md:3:1");
    assert!(error.contains("references inline") && error.contains("preprocessor input"));
    let error = b.bad(
        &["references", "harmonics", "--from", "src/outside.md"],
        "references --from src/outside.md",
    );
    assert!(
        error.contains("src/outside.md: unknown calculation") && !error.contains("outside.md:3:1"),
        "{error}"
    );
    let error = b.bad(
        &[
            "explain",
            "harmonics::17 result:interval",
            "--from",
            "src/outside.md",
        ],
        "explain from src/outside.md",
    );
    assert!(!error.contains("outside.md:3:1"));
    assert_eq!(before, b.snapshot());
}

#[test]
fn transfer_failures_have_nearby_successes() {
    let b = Book::example();
    b.good(&["check"]);
    let pop = "src/part1/maths/population.toml";
    let pop_source = fs::read_to_string(b.0.join(pop)).unwrap();
    let input = "src/part1/data/population.json";
    let numeric = fs::read_to_string(b.0.join(input)).unwrap();
    // The required field is numeric in the successful original.
    b.write(
        input,
        &numeric.replace("\"count\": 20", "\"count\": \"bad\""),
    );
    b.bad(&["check"], "count");
    b.write(input, &numeric);
    b.good(&["check"]);

    let irregular = "src/part1/maths/irregular.toml";
    let irregular_source = fs::read_to_string(b.0.join(irregular)).unwrap();
    b.write(
        irregular,
        &irregular_source.replace("order-by = \"n\"", "order-by = \"n\"\nstep = 1"),
    );
    b.bad(&["check"], "StepMismatch");
    b.write(irregular, &irregular_source);
    b.good(&["check"]);

    // A no-match display in the book is valid. A value request for it fails.
    let page = "src/part1/population.md";
    let original = fs::read_to_string(b.0.join(page)).unwrap();
    b.write(
        page,
        &(original.clone() + "\n" + include_str!("fixtures/slice04/no-match.md")),
    );
    let error = b.bad(&["check"], "selection display");
    assert!(error.contains("population.md"));
    b.write(page, &original);
    b.good(&["check"]);

    let ideal = "src/part1/maths/ideal.toml";
    let ideal_source = fs::read_to_string(b.0.join(ideal)).unwrap();
    b.write(ideal, &ideal_source.replace("end = 128", "end = 4096"));
    b.good(&["check"]);
    b.write(ideal, &ideal_source.replace("end = 128", "end = 4097"));
    b.bad(&["check"], "generated count");
    b.write(ideal, &ideal_source);
    b.good(&["check"]);

    for (bad, expected) in [
        (
            pop_source.replace("growth / elapsed", "rate / elapsed"),
            "cycle",
        ),
        (pop_source.replace("next(day) - day", "0"), "zero"),
        (
            pop_source.replace("scale * log2(next(count) / count)", "log2(0)"),
            "log",
        ),
        (
            pop_source.replace("../data/population.json", "../../../../outside.json"),
            "escapes",
        ),
    ] {
        b.write(pop, &bad);
        b.bad(&["check"], expected);
        b.write(pop, &pop_source);
        b.good(&["check"]);
    }
    let mut duplicate: serde_json::Value = serde_json::from_str(&numeric).unwrap();
    duplicate[0]["sample"] = 2.into();
    b.write(input, &serde_json::to_string(&duplicate).unwrap());
    b.bad(&["check"], "DuplicateCoordinate");
    b.write(input, &numeric);
    b.good(&["check"]);
    let trace = b.good(&[
        "explain",
        "population::slow result:rate",
        "--from",
        "src/part1/population.md",
    ]);
    assert!(trace.contains("Derived growth at 2") && trace.contains("Derived elapsed at 2"));
    assert!(trace.contains("Field count at 2") && trace.contains("Field count at 3"));
    assert!(trace.contains("Field day at 2") && trace.contains("Field day at 3"));
    assert!(
        trace.contains("Parameter scale: 1") && trace.contains("original index 0, ordered index 2")
    );
    let scaled = b.good(&[
        "explain",
        "population::2 result:rate variant=scaled",
        "--from",
        "src/part1/population.md",
    ]);
    assert!(scaled.contains("Parameter scale: 2") && scaled.contains("Parameter threshold: 0.75"));
    let irregular = b.good(&[
        "explain",
        "irregular::2 result:ratio",
        "--from",
        "src/part1/irregular.md",
    ]);
    assert!(
        irregular.contains("Field value at 5")
            && irregular.contains("original index 2, ordered index 1")
    );
}
