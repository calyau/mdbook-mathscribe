//! Bounded, explicit post-processing of mdbook-epub 0.5.4 EPUB3 packages.
use anyhow::{Context, Result, bail, ensure};
use roxmltree::{Document, Node};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{Cursor, Read, Seek, SeekFrom, Write},
    ops::Range,
    path::{Path, PathBuf},
};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const MAX_MEMBERS: usize = 4096;
const MAX_MEMBER: u64 = 32 * 1024 * 1024;
const MAX_TOTAL: u64 = 128 * 1024 * 1024;
const OPF: &str = "http://www.idpf.org/2007/opf";
const MATH: &str = "http://www.w3.org/1998/Math/MathML";
type Files = BTreeMap<String, Vec<u8>>;

fn safe_name(s: &str) -> bool {
    !s.is_empty()
        && !s.contains(['\\', ':', '\0', '?', '#'])
        && s.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
}

// ZipArchive indexes by filename and can collapse duplicate central entries.
// Inspect the bounded ZIP32 directory before constructing that index.
fn check_directory(file: &mut File) -> Result<()> {
    let size = file.metadata()?.len();
    ensure!((22..=MAX_TOTAL).contains(&size), "invalid EPUB size");
    let tail_len = size.min(65_557);
    file.seek(SeekFrom::End(-(tail_len as i64)))?;
    let mut tail = vec![0; tail_len as usize];
    file.read_exact(&mut tail)?;
    let u16_at = |b: &[u8], i: usize| -> Result<usize> {
        Ok(u16::from_le_bytes(
            b.get(i..i + 2)
                .context("truncated ZIP directory")?
                .try_into()?,
        ) as usize)
    };
    let u32_at = |b: &[u8], i: usize| -> Result<usize> {
        Ok(u32::from_le_bytes(
            b.get(i..i + 4)
                .context("truncated ZIP directory")?
                .try_into()?,
        ) as usize)
    };
    let end = (0..=tail.len() - 22)
        .rev()
        .find(|&i| {
            tail[i..].starts_with(b"PK\x05\x06")
                && u16_at(&tail, i + 20).is_ok_and(|n| i + 22 + n == tail.len())
        })
        .context("missing ZIP end record")?;
    ensure!(
        u16_at(&tail, end + 4)? == 0 && u16_at(&tail, end + 6)? == 0,
        "multi-disk ZIP unsupported"
    );
    let count = u16_at(&tail, end + 10)?;
    ensure!(
        count > 0 && count <= MAX_MEMBERS && u16_at(&tail, end + 8)? == count,
        "invalid ZIP member count"
    );
    let length = u32_at(&tail, end + 12)?;
    let offset = u32_at(&tail, end + 16)?;
    ensure!(
        length <= 16 * 1024 * 1024
            && offset.checked_add(length) == Some(size as usize - tail.len() + end),
        "invalid ZIP directory extent"
    );
    file.seek(SeekFrom::Start(offset as u64))?;
    let mut directory = vec![0; length];
    file.read_exact(&mut directory)?;
    let mut pos = 0;
    let mut names = BTreeSet::new();
    for _ in 0..count {
        let header = directory
            .get(pos..pos + 46)
            .context("truncated ZIP directory")?;
        ensure!(
            header.starts_with(b"PK\x01\x02"),
            "invalid ZIP directory entry"
        );
        ensure!(u16_at(header, 8)? & 1 == 0, "encrypted ZIP member");
        ensure!(
            matches!(u16_at(header, 10)?, 0 | 8),
            "unsupported ZIP compression"
        );
        let name_len = u16_at(header, 28)?;
        let extra = u16_at(header, 30)?;
        let comment = u16_at(header, 32)?;
        let name = std::str::from_utf8(
            directory
                .get(pos + 46..pos + 46 + name_len)
                .context("truncated ZIP name")?,
        )?;
        ensure!(
            safe_name(name) && names.insert(name.to_owned()),
            "unsafe or duplicate ZIP member {name:?}"
        );
        pos = pos
            .checked_add(46 + name_len + extra + comment)
            .context("ZIP directory overflow")?;
    }
    ensure!(pos == directory.len(), "unexpected ZIP directory data");
    file.seek(SeekFrom::Start(0))?;
    Ok(())
}

fn read_archive(path: &Path) -> Result<Files> {
    let mut file = File::open(path).context("open input EPUB")?;
    check_directory(&mut file)?;
    ensure!(
        file.metadata()?.len() <= MAX_TOTAL,
        "EPUB exceeds compressed size limit"
    );
    let mut archive = ZipArchive::new(file).context("invalid ZIP archive")?;
    ensure!(archive.len() <= MAX_MEMBERS, "too many ZIP members");
    let mut files = BTreeMap::new();
    let mut total = 0_u64;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).context("read ZIP member")?;
        let name = entry.name().to_owned();
        ensure!(
            safe_name(&name) && !entry.is_dir(),
            "unsafe ZIP member {name:?}"
        );
        ensure!(
            entry
                .unix_mode()
                .is_none_or(|m| matches!(m & 0o170000, 0 | 0o100000)),
            "nonregular ZIP member"
        );
        ensure!(!entry.encrypted(), "encrypted ZIP member {name}");
        ensure!(
            matches!(
                entry.compression(),
                CompressionMethod::Stored | CompressionMethod::Deflated
            ),
            "unsupported ZIP compression"
        );
        ensure!(entry.size() <= MAX_MEMBER, "ZIP member exceeds size limit");
        total = total
            .checked_add(entry.size())
            .context("ZIP size overflow")?;
        ensure!(total <= MAX_TOTAL, "ZIP exceeds uncompressed size limit");
        ensure!(!files.contains_key(&name), "duplicate ZIP member {name}");
        let size = entry.size();
        let mut bytes = Vec::new();
        (&mut entry)
            .take(MAX_MEMBER + 1)
            .read_to_end(&mut bytes)
            .context("read member bytes")?;
        ensure!(bytes.len() as u64 == size, "incorrect ZIP member size");
        files.insert(name, bytes);
    }
    ensure!(
        files
            .get("mimetype")
            .is_some_and(|v| v == b"application/epub+zip"),
        "invalid EPUB mimetype"
    );
    Ok(files)
}

fn xml<'a>(files: &'a Files, name: &str) -> Result<&'a str> {
    std::str::from_utf8(
        files
            .get(name)
            .with_context(|| format!("missing member {name}"))?,
    )
    .with_context(|| format!("non-UTF-8 XML {name}"))
}

fn parse<'a>(s: &'a str, name: &str) -> Result<Document<'a>> {
    // The renderer emits the simple HTML5 doctype. Disallow internal subsets,
    // external identifiers and entity declarations.
    let without_html_doctype = s.replace("<!DOCTYPE html>", "");
    ensure!(
        !without_html_doctype.contains("<!DOCTYPE") && !s.contains("<!ENTITY"),
        "unsupported XML DTD"
    );
    let options = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    Document::parse_with_options(s, options).with_context(|| format!("invalid XML {name}"))
}

// Resolve an EPUB-relative URI without accepting paths outside the archive.
fn resolve(base: &str, target: &str) -> Result<String> {
    ensure!(
        !target.starts_with('/') && !target.contains(['\\', ':', '?']),
        "unsafe local reference {target:?}"
    );
    let mut parts: Vec<&str> = base
        .rsplit_once('/')
        .map_or_else(Vec::new, |(dir, _)| dir.split('/').collect());
    for part in target.split('/') {
        match part {
            "." => (),
            ".." => {
                ensure!(parts.pop().is_some(), "reference escapes EPUB");
            }
            "" => bail!("empty reference component"),
            p => parts.push(p),
        }
    }
    let result = parts.join("/");
    ensure!(safe_name(&result), "unsafe resolved reference");
    Ok(result)
}

type Edits = Vec<(Range<usize>, String)>;
fn apply(s: &str, mut edits: Edits) -> Result<String> {
    edits.sort_by_key(|(range, _)| range.start);
    let mut result = String::new();
    let mut end = 0;
    for (range, replacement) in edits {
        ensure!(
            range.start >= end && range.end <= s.len(),
            "overlapping XML edits"
        );
        result.push_str(s.get(end..range.start).context("invalid XML span")?);
        result.push_str(&replacement);
        end = range.end;
    }
    result.push_str(&s[end..]);
    Ok(result)
}

fn attr<'a>(n: Node<'a, '_>, key: &str) -> Result<&'a str> {
    n.attribute(key)
        .with_context(|| format!("missing {key} on {}", n.tag_name().name()))
}

fn repair(files: &mut Files) -> Result<()> {
    let container = parse(xml(files, "META-INF/container.xml")?, "container")?;
    let roots: Vec<_> = container
        .descendants()
        .filter(|n| n.has_tag_name("rootfile"))
        .collect();
    ensure!(roots.len() == 1, "expected one package root");
    let opf_name = attr(roots[0], "full-path")?.to_owned();
    ensure!(safe_name(&opf_name), "unsafe package path");
    let source = xml(files, &opf_name)?;
    let doc = parse(source, &opf_name)?;
    let root = doc.root_element();
    ensure!(
        root.has_tag_name((OPF, "package")) && attr(root, "version")? == "3.0",
        "expected EPUB3 package"
    );
    let metadata = root
        .children()
        .find(|n| n.has_tag_name((OPF, "metadata")))
        .context("missing metadata")?;
    let manifest = root
        .children()
        .find(|n| n.has_tag_name((OPF, "manifest")))
        .context("missing manifest")?;
    let spine = root
        .children()
        .find(|n| n.has_tag_name((OPF, "spine")))
        .context("missing spine")?;
    let mut ids = BTreeMap::<&str, Vec<Node<'_, '_>>>::new();
    for n in root.descendants().filter(Node::is_element) {
        if let Some(id) = n.attribute("id") {
            ensure!(!id.is_empty(), "empty package ID");
            ids.entry(id).or_default().push(n);
        }
    }
    let mut edits = Vec::new();
    let mut used: BTreeSet<String> = ids.keys().map(|s| (*s).to_owned()).collect();
    for (id, nodes) in &ids {
        if nodes.len() <= 1 {
            continue;
        }
        ensure!(
            nodes.iter().all(|n| n.parent() == Some(metadata)),
            "duplicate non-metadata ID {id}"
        );
        // An ID reference to a duplicate is ambiguous even if its text looks familiar.
        let referenced = root.descendants().filter(Node::is_element).any(|n| {
            n.attributes().any(|a| {
                a.name() != "id" && (a.value() == *id || a.value().strip_prefix('#') == Some(*id))
            })
        });
        // The pinned renderer assigns its first creator ID to language too.
        // A role refinement can only describe the unique creator in this shape.
        let creator_shape = nodes.len() == 2
            && nodes
                .iter()
                .any(|n| n.has_tag_name(("http://purl.org/dc/elements/1.1/", "language")))
            && nodes
                .iter()
                .any(|n| n.has_tag_name(("http://purl.org/dc/elements/1.1/", "creator")))
            && root
                .descendants()
                .filter(Node::is_element)
                .filter(|n| {
                    n.attributes().any(|a| {
                        a.name() != "id"
                            && (a.value() == *id || a.value().strip_prefix('#') == Some(*id))
                    })
                })
                .all(|n| {
                    n.parent() == Some(metadata)
                        && n.has_tag_name((OPF, "meta"))
                        && n.attribute("refines") == Some(&format!("#{id}"))
                        && n.attribute("property") == Some("role")
                        && n.attribute("scheme") == Some("marc:relators")
                        && n.text() == Some("aut")
                });
        ensure!(
            !referenced || creator_shape,
            "ambiguous referenced metadata ID {id}"
        );
        let relabel: Vec<_> = if creator_shape {
            nodes
                .iter()
                .copied()
                .filter(|n| n.has_tag_name(("http://purl.org/dc/elements/1.1/", "language")))
                .collect()
        } else {
            nodes.iter().copied().skip(1).collect()
        };
        for (index, n) in relabel.into_iter().enumerate() {
            let mut new_id = format!("{id}-unique-{index}");
            while used.contains(&new_id) {
                new_id.push('x');
            }
            used.insert(new_id.clone());
            let a = n
                .attributes()
                .find(|a| a.name() == "id")
                .context("missing ID attribute")?;
            edits.push((a.range_value(), new_id));
        }
    }
    let mut manifest_ids = BTreeMap::new();
    let mut xhtml_ids = BTreeSet::new();
    let mut paths = BTreeSet::new();
    let mut nav = 0;
    for item in manifest.children().filter(Node::is_element) {
        ensure!(item.has_tag_name((OPF, "item")), "unknown manifest element");
        let id = attr(item, "id")?;
        let href = attr(item, "href")?;
        let path = resolve(&opf_name, &decode_uri(href)?)?;
        ensure!(paths.insert(path.clone()), "duplicate manifest path {path}");
        ensure!(
            manifest_ids.insert(id, path.clone()).is_none(),
            "duplicate manifest ID"
        );
        let bytes = files
            .get(&path)
            .with_context(|| format!("missing manifest resource {path}"))?;
        let media = attr(item, "media-type")?;
        let props = item.attribute("properties").unwrap_or("");
        let is_nav = props.split_whitespace().any(|p| p == "nav");
        if is_nav {
            nav += 1;
            ensure!(
                media == "application/xhtml+xml",
                "navigation item must be XHTML"
            );
        }
        if media == "application/xhtml+xml" {
            xhtml_ids.insert(id);
            let page = parse(std::str::from_utf8(bytes)?, &path)?;
            if is_nav {
                ensure!(
                    page.root_element()
                        .has_tag_name(("http://www.w3.org/1999/xhtml", "html")),
                    "navigation resource must be an XHTML document"
                );
            }
            let has_math = page.descendants().any(|n| n.has_tag_name((MATH, "math")));
            let has_property = props.split_whitespace().any(|p| p == "mathml");
            if has_math && !has_property {
                if let Some(a) = item.attributes().find(|a| a.name() == "properties") {
                    edits.push((a.range_value(), format!("{} mathml", a.value())));
                } else {
                    let end = item.range().start
                        + source[item.range()].find('>').context("invalid item tag")?;
                    let pos = if source.as_bytes().get(end.wrapping_sub(1)) == Some(&b'/') {
                        end - 1
                    } else {
                        end
                    };
                    edits.push((pos..pos, " properties=\"mathml\"".into()));
                }
            } else {
                ensure!(
                    !has_property || has_math,
                    "mathml property without MathML in {path}"
                );
            }
        }
    }
    ensure!(nav == 1, "expected one navigation document");
    let mut spine_count = 0;
    for item in spine.children().filter(Node::is_element) {
        ensure!(item.has_tag_name((OPF, "itemref")), "unknown spine element");
        let id = attr(item, "idref")?;
        ensure!(
            manifest_ids.contains_key(id) && xhtml_ids.contains(id),
            "unknown or non-content spine ID {id}"
        );
        spine_count += 1;
    }
    ensure!(spine_count > 0, "empty spine");
    let unique = attr(root, "unique-identifier")?;
    ensure!(
        ids.get(unique)
            .is_some_and(|nodes| matches!(nodes.as_slice(), [identifier]
            if identifier.parent() == Some(metadata)
                && identifier.has_tag_name(("http://purl.org/dc/elements/1.1/", "identifier"))
                && identifier.text().is_some_and(|text| !text.trim().is_empty()))),
        "package unique-identifier must reference a nonempty DC identifier"
    );
    let output = apply(source, edits)?;
    parse(&output, &opf_name)?;
    files.insert(opf_name, output.into_bytes());
    validate_documents(files)?;
    Ok(())
}

fn decode_uri(s: &str) -> Result<String> {
    let mut bytes = Vec::new();
    let mut input = s.as_bytes().iter().copied();
    while let Some(c) = input.next() {
        if c == b'%' {
            let hi = input.next().context("truncated URI escape")?;
            let lo = input.next().context("truncated URI escape")?;
            let hex = |v: u8| char::from(v).to_digit(16).context("invalid URI escape");
            bytes.push((hex(hi)? * 16 + hex(lo)?) as u8);
        } else {
            bytes.push(c);
        }
    }
    String::from_utf8(bytes).context("invalid UTF-8 URI")
}

fn validate_documents(files: &Files) -> Result<()> {
    let mut identifiers = BTreeMap::<&str, BTreeSet<String>>::new();
    let mut references = Vec::new();
    for (name, bytes) in files {
        if ![".xml", ".opf", ".ncx", ".xhtml", ".html"]
            .iter()
            .any(|ext| name.ends_with(ext))
        {
            continue;
        }
        let s = std::str::from_utf8(bytes)?;
        let doc = parse(s, name)?;
        let mut ids = BTreeSet::new();
        for node in doc.descendants().filter(Node::is_element) {
            if let Some(id) = node.attribute("id") {
                ensure!(
                    !id.is_empty() && ids.insert(id.to_owned()),
                    "duplicate or empty ID {id} in {name}"
                );
            }
            for key in ["href", "src", "refines"] {
                let Some(target) = node.attribute(key) else {
                    continue;
                };
                if target.starts_with("https://")
                    || target.starts_with("http://")
                    || target.starts_with("mailto:")
                {
                    ensure!(
                        key == "href" && node.tag_name().name() == "a",
                        "remote resource in {name}"
                    );
                    continue;
                }
                let (path, fragment) = target
                    .split_once('#')
                    .map_or((target, None), |(p, f)| (p, Some(f)));
                let resolved = if path.is_empty() {
                    name.clone()
                } else {
                    resolve(name, &decode_uri(path)?)?
                };
                ensure!(
                    files.contains_key(&resolved),
                    "missing reference {target} in {name}"
                );
                if let Some(fragment) = fragment {
                    ensure!(!fragment.is_empty(), "empty fragment in {name}");
                    references.push((name.clone(), resolved, decode_uri(fragment)?));
                }
            }
        }
        identifiers.insert(name, ids);
    }
    for (source, target, id) in references {
        ensure!(
            identifiers
                .get(target.as_str())
                .is_some_and(|ids| ids.contains(id.as_str())),
            "missing fragment {id} in {target}, referenced from {source}"
        );
    }
    Ok(())
}

fn pack(files: &Files) -> Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("mimetype", stored)?;
    zip.write_all(b"application/epub+zip")?;
    let compressed = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, bytes) in files.iter().filter(|(name, _)| name.as_str() != "mimetype") {
        zip.start_file(name, compressed)?;
        zip.write_all(bytes)?;
    }
    Ok(zip.finish()?.into_inner())
}

pub(crate) fn finish(input: &str, output: &str) -> Result<()> {
    let input = PathBuf::from(input);
    let output = PathBuf::from(output);
    ensure!(!output.exists(), "output already exists");
    let mut files = read_archive(&input)?;
    repair(&mut files)?;
    let bytes = pack(&files)?;
    // Exclusive creation also prevents a race with an existing file or symlink.
    let mut dest = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output)
        .context("create new output")?;
    if let Err(error) = dest.write_all(&bytes).and_then(|()| dest.sync_all()) {
        drop(dest);
        let _ = fs::remove_file(&output);
        return Err(error).context("write finished EPUB");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(authors: usize) -> Files {
        let mut metadata = String::from(
            "<dc:identifier id=\"uid\">urn:test</dc:identifier><dc:language id=\"creator0\">en</dc:language>",
        );
        for i in 0..authors {
            metadata.push_str(&format!("<dc:creator id=\"creator{i}\">Author {i}</dc:creator><meta refines=\"#creator{i}\" property=\"role\" scheme=\"marc:relators\">aut</meta>"));
        }
        if authors == 0 {
            metadata = metadata.replace(" id=\"creator0\"", "");
        }
        let opf = format!(
            r#"<package xmlns="{OPF}" version="3.0" unique-identifier="uid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/">{metadata}</metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="page" href="page.xhtml" media-type="application/xhtml+xml" properties="scripted"/></manifest><spine><itemref idref="page"/></spine></package>"#
        );
        let page = r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p id="here"><math xmlns="http://www.w3.org/1998/Math/MathML"><mn>2</mn></math></p><a href="nav.xhtml#toc">Contents</a></body></html>"#;
        let nav = r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p id="toc"><a href="page.xhtml#here">Page</a></p></body></html>"#;
        BTreeMap::from([
            ("mimetype".into(), b"application/epub+zip".to_vec()),
            (
                "META-INF/container.xml".into(),
                br#"<container><rootfile full-path="OEBPS/content.opf"/></container>"#.to_vec(),
            ),
            ("OEBPS/content.opf".into(), opf.into_bytes()),
            ("OEBPS/page.xhtml".into(), page.as_bytes().to_vec()),
            ("OEBPS/nav.xhtml".into(), nav.as_bytes().to_vec()),
        ])
    }

    #[test]
    fn metadata_and_properties_are_repaired_without_touching_pages() -> Result<()> {
        for authors in 0..=2 {
            let mut files = fixture(authors);
            let page = files["OEBPS/page.xhtml"].clone();
            repair(&mut files)?;
            let opf = xml(&files, "OEBPS/content.opf")?;
            assert!(opf.contains("properties=\"scripted mathml\""));
            assert_eq!(
                opf.matches("id=\"creator0\"").count(),
                usize::from(authors > 0)
            );
            assert_eq!(files["OEBPS/page.xhtml"], page);
            let bytes = pack(&files)?;
            assert_eq!(bytes, pack(&files)?);
            let mut zip = ZipArchive::new(Cursor::new(bytes))?;
            let first = zip.by_index(0)?;
            assert_eq!(first.name(), "mimetype");
            assert_eq!(first.compression(), CompressionMethod::Stored);
        }
        Ok(())
    }

    #[test]
    fn reject_ambiguous_metadata_and_broken_references() {
        for (member, from, to) in [
            ("OEBPS/content.opf", ">aut</meta>", ">edt</meta>"),
            ("OEBPS/content.opf", "marc:relators", "unknown"),
            ("OEBPS/content.opf", "idref=\"page\"", "idref=\"missing\""),
            (
                "OEBPS/content.opf",
                "idref=\"page\"",
                "idref=\"nav-missing\"",
            ),
            ("OEBPS/page.xhtml", "nav.xhtml#toc", "nav.xhtml#missing"),
            ("OEBPS/page.xhtml", "nav.xhtml#toc", "#missing"),
            ("OEBPS/page.xhtml", "nav.xhtml#toc", "../../escape"),
            ("OEBPS/page.xhtml", "nav.xhtml#toc", "%2e%2e/%2e%2e/escape"),
            ("OEBPS/page.xhtml", "nav.xhtml#toc", "nav.xhtml#%ZZ"),
            (
                "OEBPS/page.xhtml",
                "nav.xhtml#toc",
                "https://example.com/image",
            ),
            (
                "OEBPS/page.xhtml",
                "</body>",
                "<img src=\"https://example.com/image\"/></body>",
            ),
            ("OEBPS/page.xhtml", "</body>", "<p id=\"here\"/></body>"),
            ("OEBPS/page.xhtml", "</body>", "<broken></body>"),
        ] {
            let mut files = fixture(1);
            let source = String::from_utf8(files[member].clone()).unwrap();
            assert!(source.contains(from));
            files.insert(member.into(), source.replace(from, to).into_bytes());
            // Ordinary external hyperlinks are allowed.
            if to == "https://example.com/image" {
                assert!(repair(&mut files).is_ok());
            } else {
                assert!(repair(&mut files).is_err(), "{member}: {to}");
            }
        }
    }

    #[test]
    fn encoded_manifest_and_fragment_targets_resolve_once() -> Result<()> {
        let mut files = fixture(0);
        let opf = xml(&files, "OEBPS/content.opf")?.replace("nav.xhtml", "nav%20page.xhtml");
        files.insert("OEBPS/content.opf".into(), opf.into_bytes());
        let nav = files.remove("OEBPS/nav.xhtml").unwrap();
        files.insert("OEBPS/nav page.xhtml".into(), nav);
        let page =
            xml(&files, "OEBPS/page.xhtml")?.replace("nav.xhtml#toc", "nav%20page.xhtml#t%6Fc");
        files.insert("OEBPS/page.xhtml".into(), page.into_bytes());
        repair(&mut files)?;
        Ok(())
    }

    #[test]
    fn malformed_archive_never_creates_output() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("mathscribe-zip-test-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let input = dir.join("input.epub");
        let output = dir.join("output.epub");
        let result = (|| -> Result<()> {
            fs::write(&input, b"not a zip")?;
            assert!(finish(input.to_str().unwrap(), output.to_str().unwrap()).is_err());
            assert!(!output.exists());
            let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
            zip.start_file("../escape", SimpleFileOptions::default())?;
            zip.write_all(b"unsafe")?;
            fs::write(&input, zip.finish()?.into_inner())?;
            assert!(finish(input.to_str().unwrap(), output.to_str().unwrap()).is_err());
            assert!(!output.exists());
            // Two equal-length names become identical in both local and central records.
            let mut files = fixture(0);
            files.insert("OEBPS/aaaa.txt".into(), vec![]);
            files.insert("OEBPS/bbbb.txt".into(), vec![]);
            let mut bytes = pack(&files)?;
            for i in 0..bytes.len().saturating_sub(3) {
                if bytes[i..].starts_with(b"bbbb.txt") {
                    bytes[i..i + 8].copy_from_slice(b"aaaa.txt");
                }
            }
            fs::write(&input, bytes)?;
            assert!(finish(input.to_str().unwrap(), output.to_str().unwrap()).is_err());
            assert!(!output.exists());
            Ok(())
        })();
        fs::remove_dir_all(dir)?;
        result
    }

    #[test]
    fn local_paths_and_uri_decoding() -> Result<()> {
        assert_eq!(
            resolve("OEBPS/part/page.html", "../nav.xhtml")?,
            "OEBPS/nav.xhtml"
        );
        assert_eq!(decode_uri("a%20b")?, "a b");
        assert!(resolve("page", "../escape").is_err());
        for path in ["", "/absolute", "a/../b", "a//b", "a\\b", "a:b"] {
            assert!(!safe_name(path));
        }
        Ok(())
    }
}
