use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    process::Command,
};
use zip::ZipArchive;

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("mathscribe-editions-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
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
fn member(path: &Path, name: &str) -> String {
    let mut archive = ZipArchive::new(Cursor::new(fs::read(path).unwrap())).unwrap();
    let mut out = String::new();
    archive
        .by_name(name)
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    out
}
fn text(xml: &str) -> String {
    let xml = xml.replace("<!DOCTYPE html>", "");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    doc.descendants()
        .filter(|n| n.is_text())
        .filter_map(|n| n.text())
        .collect()
}

fn readings(xml: &str) -> Vec<String> {
    let xml = xml.replace("<!DOCTYPE html>", "");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    doc.descendants()
        .filter(|n| n.attribute("class") == Some("mathscribe-reading"))
        .map(|n| {
            n.descendants()
                .filter(|c| c.is_text())
                .filter_map(|c| c.text())
                .collect::<String>()
        })
        .collect()
}

fn table(page: &str) -> &str {
    let start = page.find("<table>").unwrap();
    let end = page[start..].find("</table>").unwrap() + start + "</table>".len();
    &page[start..end]
}

fn finish(input: &Path, output: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .arg("finish-epub")
        .arg(input)
        .arg(output)
        .output()
        .unwrap()
}

#[test]
fn companion_listing_matches_shipped_source() {
    let page = include_str!("../examples/between-the-harmonics/src/part1/companion.md");
    let source = include_str!("../examples/between-the-harmonics/src/companion.rs");
    assert_eq!(
        page.split("````rust\n")
            .nth(1)
            .unwrap()
            .split("````")
            .next()
            .unwrap(),
        source
    );
}

#[test]
fn real_editions_rebuild_from_changed_source_and_input() {
    let temp = Temp::new();
    let book = temp.0.join("book");
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/between-the-harmonics"),
        &book,
    );
    let host = std::env::var_os("MDBOOK_054")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("mdbook"));
    let bin = Path::new(env!("CARGO_BIN_EXE_mdbook-mathscribe"))
        .parent()
        .unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin.to_owned())
            .chain(std::env::split_paths(&host.parent().unwrap().as_os_str()))
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let build = |label: &str| -> (String, String) {
        let dest = temp.0.join(label);
        let output = Command::new(&host)
            .arg("build")
            .arg(&book)
            .arg("--dest-dir")
            .arg(&dest)
            .env("PATH", &path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let raw = dest.join("epub/Between the harmonics.epub");
        let done = temp.0.join(format!("{label}.epub"));
        let original = fs::read(&raw).unwrap();
        let output = finish(&raw, &done);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(original, fs::read(&raw).unwrap());
        let saved = fs::read(&done).unwrap();
        assert!(!finish(&raw, &done).status.success());
        assert_eq!(saved, fs::read(&done).unwrap());
        let page = member(&done, "OEBPS/part1/second.html");
        assert!(page.contains("aria-hidden=\"true\"") && page.contains("mathscribe-reading"));
        assert!(page.contains("inclusive") && page.contains("divided by"));
        assert!(member(&done, "OEBPS/content.opf").contains("mathml"));
        let beyond = member(&done, "OEBPS/part1/beyond.html");
        assert!(
            beyond.contains("<mn>128</mn>")
                && text(&beyond).contains("128 plus 1")
                && text(&beyond).contains("1 through 128 inclusive")
        );
        let irregular = member(&done, "OEBPS/part1/irregular.html");
        assert!(text(&irregular).contains("Valid coordinates: [2, 5]"));
        assert!(irregular.contains("<mn>5</mn>") && irregular.contains("<mn>2</mn>"));
        let population = member(&done, "OEBPS/part1/population.html");
        assert!(text(&population).contains("no match in D"));
        let html = fs::read_to_string(dest.join("html/part1/second.html")).unwrap();
        assert!(!html.contains("mathscribe-reading"));
        (html, page)
    };
    let baseline = build("base");
    assert!(baseline.1.contains("<mo>=</mo><mn>17</mn>"));
    assert!(baseline.1.contains("<mn>98.95</mn>"));
    let base_readings = readings(&baseline.1);
    assert!(
        base_readings
            .iter()
            .any(|s| s.contains("Selection") && s.contains("equals 17"))
    );
    assert!(
        base_readings
            .iter()
            .any(|s| s.contains("98.95 cents") && s.contains("1177.3150438526939"))
    );
    let definition = book.join("src/part1/definition.md");
    let source = fs::read_to_string(&definition).unwrap();
    let edited = source.replace("threshold = 100", "threshold = 90");
    assert_ne!(source, edited);
    fs::write(&definition, edited).unwrap();
    let threshold = build("threshold");
    assert_ne!(baseline.0, threshold.0);
    assert_ne!(baseline.1, threshold.1);
    assert!(threshold.1.contains("<mo>=</mo><mn>19</mn>"));
    assert!(threshold.1.contains("<mn>88.80</mn>"));
    let threshold_readings = readings(&threshold.1);
    assert!(
        threshold_readings
            .iter()
            .any(|s| s.contains("Selection") && s.contains("equals 19"))
    );
    assert!(threshold_readings.iter().any(|s| s.contains("88.80 cents")));
    assert_eq!(table(&baseline.0), table(&threshold.0));
    assert_eq!(table(&baseline.1), table(&threshold.1));
    fs::write(&definition, source).unwrap();
    let data = book.join("src/part1/data/c2.json");
    let source = fs::read_to_string(&data).unwrap();
    let edited = source.replacen("1177.3150438526939", "1189.0881942912208", 1);
    assert_ne!(source, edited);
    fs::write(&data, edited).unwrap();
    let input = build("input");
    assert_ne!(baseline.0, input.0);
    assert_ne!(baseline.1, input.1);
    assert!(input.1.contains("<mo>=</mo><mn>18</mn>"));
    assert!(input.1.contains("<mn>1189.0881942912208</mn>"));
    assert!(text(&input.1).contains("1189.0881942912208"));
    let input_readings = readings(&input.1);
    assert!(
        input_readings
            .iter()
            .any(|s| s.contains("Selection") && s.contains("equals 18"))
    );
    assert!(
        input_readings
            .iter()
            .any(|s| s.contains("1189.0881942912208") && s.contains("1111.908652527544"))
    );
    fs::write(data, source).unwrap();
    let restored = build("restored");
    assert_eq!(baseline, restored);
    let config = book.join("book.toml");
    let original = fs::read_to_string(&config).unwrap();
    let two = original.replace(
        r#"["Mathscribe teaching examples"]"#,
        r#"["First author", "Second author"]"#,
    );
    assert_ne!(original, two);
    fs::write(&config, two).unwrap();
    build("two-authors");
    let opf = member(&temp.0.join("two-authors.epub"), "OEBPS/content.opf");
    assert!(opf.contains("First author") && opf.contains("Second author"));
    fs::write(config, original).unwrap();
}
