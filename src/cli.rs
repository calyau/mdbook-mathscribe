use crate::{
    index::{Definition, SourceKind},
    markdown::{self, Operation},
    prepared::{self, Prepared},
    request::Request,
    runtime::{self, Runtime},
};
use anyhow::{Context, Result, bail, ensure};
use mathscribe::{
    CellOrigin, DataScalar, DocumentEvaluation, DocumentOrigin, DocumentRow, SourceIdentity,
    ValueRef,
};
use mdbook_preprocessor::book::{BookItem, Chapter};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    io::{self, Write},
    path::{Path, PathBuf},
};

const HELP: &str = "Usage: mdbook-mathscribe <command>\n\n  check                                  Validate definitions and requests\n  list                                   List calculation definitions\n  explain 'DOCUMENT SELECTOR' --from FILE Explain a published value\n  references ID [--from FILE]             Find uses of a calculation\n  finish-epub INPUT OUTPUT                Finish a new offline EPUB archive\n  --help                                 Show this help\n  --version                              Show version\n\nRun check, list, explain and references from the book root. FILE is a book-relative chapter path.\nfinish-epub takes explicit paths and creates a new output without loading a book.\nLocations refer to input after preceding built-in preprocessors.\n";

enum Command<'a> {
    Check,
    List,
    Explain(&'a str, &'a str),
    References(&'a str, Option<&'a str>),
}

pub(crate) fn run(args: &[String]) -> Result<()> {
    let command = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["--help" | "-h" | "help"] => return output(HELP),
        ["--version" | "-V"] => {
            return output(concat!(
                "mdbook-mathscribe ",
                env!("CARGO_PKG_VERSION"),
                "\n"
            ));
        }
        ["check"] => Command::Check,
        ["list"] => Command::List,
        ["explain", body, "--from", from] => Command::Explain(body, from),
        ["references", id] => Command::References(id, None),
        ["references", id, "--from", from] => Command::References(id, Some(from)),
        _ => bail!("invalid arguments; use --help for usage"),
    };
    let host = crate::host::Host::load()?;
    let (source, data_root, directory) = prepared::settings(&host.ctx.config, &host.ctx.root)?;
    let variants = host.variants;
    let mut prepared = Prepared::new(&host.book, &source, data_root, &directory, variants, "html")?;
    let prefix = &host.ctx.config.book.src;
    let mut out = String::new();
    match command {
        Command::Check => {
            prepared.index_runtime.check_definitions()?;
            let mut chapters = Vec::new();
            chapters_in(&host.book.items, &mut chapters);
            for (chapter, plan) in chapters.into_iter().zip(&prepared.plans) {
                if let Some((path, label, blocks)) = plan {
                    for block in blocks {
                        let (line, col) = markdown::position(&chapter.content, block.range.start);
                        let scope = path.parent().unwrap_or(Path::new(""));
                        let result = match &block.operation {
                            Operation::Define { .. } => Ok(String::new()),
                            Operation::Inline(r) => prepared.index_runtime.inline(scope, r),
                            Operation::View(v) => prepared.index_runtime.publish(scope, v),
                        };
                        result.with_context(|| {
                            format!(
                                "{}:{line}:{col} (preprocessor input)",
                                book_path(prefix, label)
                            )
                        })?;
                    }
                }
            }
            out.push_str("All Mathscribe definitions and requests are valid.\n");
        }
        Command::List => {
            for d in prepared.index_runtime.index().definitions() {
                writeln!(
                    out,
                    "{}  scope={}  {}  {}",
                    d.document.id(),
                    book_path(prefix, &d.scope),
                    kind(d),
                    origin(prefix, d)
                )?;
            }
        }
        Command::Explain(body, from) => {
            let request = Request::parse(body)?;
            let path = chapter_scope(&host.book.items, &source, prefix, from)?;
            let scope = path.parent().unwrap_or(Path::new(""));
            explain(
                &mut out,
                &mut prepared.index_runtime,
                scope,
                prefix,
                body,
                from,
                &request,
            )
            .with_context(|| format!("explain from {}", from.escape_debug()))?;
        }
        Command::References(id, from) => {
            ensure!(
                crate::request::identifier(id),
                "invalid calculation identifier"
            );
            let index = prepared.index_runtime.index();
            let keys: Vec<usize> = if let Some(from) = from {
                let path = chapter_scope(&host.book.items, &source, prefix, from)?;
                vec![
                    index
                        .lookup(path.parent().unwrap_or(Path::new("")), id)
                        .with_context(|| format!("references --from {}", from.escape_debug()))?,
                ]
            } else {
                index
                    .definitions()
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.document.id() == id)
                    .map(|(i, _)| i)
                    .collect()
            };
            ensure!(
                !keys.is_empty(),
                "unknown calculation {id:?}; use list to see definitions"
            );
            let mut uses: BTreeMap<usize, Vec<(PathBuf, usize, usize, &'static str)>> =
                BTreeMap::new();
            let mut chapters = Vec::new();
            chapters_in(&host.book.items, &mut chapters);
            for (chapter, plan) in chapters.into_iter().zip(&prepared.plans) {
                if let Some((path, label, blocks)) = plan {
                    let scope = path.parent().unwrap_or(Path::new(""));
                    for block in blocks {
                        let (doc, operation) = match &block.operation {
                            Operation::Define { .. } => continue,
                            Operation::Inline(r) => (r.document.as_str(), "inline"),
                            Operation::View(v) => (v.calculation(), v.kind()),
                        };
                        if doc != id {
                            continue;
                        }
                        let (line, col) = markdown::position(&chapter.content, block.range.start);
                        let key = index.lookup(scope, doc).with_context(|| {
                            format!(
                                "references {operation} at {}:{line}:{col} (preprocessor input)",
                                book_path(prefix, label)
                            )
                        })?;
                        uses.entry(key)
                            .or_default()
                            .push((label.clone(), line, col, operation));
                    }
                }
            }
            out.push_str("Locations in preprocessor input after preceding built-ins.\n");
            for key in keys {
                let d = index.definition(key);
                writeln!(
                    out,
                    "{}  {}  scope={}",
                    d.document.id(),
                    origin(prefix, d),
                    book_path(prefix, &d.scope)
                )?;
                if let Some(entries) = uses.get_mut(&key) {
                    entries.sort();
                    for (path, line, col, operation) in entries {
                        writeln!(
                            out,
                            "  {}:{line}:{col}  {operation}",
                            book_path(prefix, path)
                        )?;
                    }
                } else {
                    out.push_str("  (no uses)\n");
                }
            }
        }
    }
    output(&out)
}

fn output(text: &str) -> Result<()> {
    io::stdout()
        .lock()
        .write_all(text.as_bytes())
        .context("write output")
}

fn book_path(prefix: &Path, relative: &Path) -> String {
    let path = if relative.as_os_str().is_empty() {
        prefix.to_owned()
    } else {
        prefix.join(relative)
    };
    path.to_string_lossy().escape_debug().to_string()
}

fn origin(prefix: &Path, d: &Definition) -> String {
    let path = book_path(prefix, &d.origin.path);
    match d.kind {
        SourceKind::Embedded => format!(
            "{path}:{}:{} (transformed input)",
            d.origin.line, d.origin.column
        ),
        SourceKind::External => path,
    }
}
fn kind(d: &Definition) -> &'static str {
    match d.kind {
        SourceKind::Embedded => "embedded",
        SourceKind::External => "external",
    }
}
fn chapters_in<'a>(items: &'a [BookItem], chapters: &mut Vec<&'a Chapter>) {
    for item in items {
        if let BookItem::Chapter(ch) = item {
            chapters.push(ch);
            chapters_in(&ch.sub_items, chapters);
        }
    }
}

fn chapter_scope(items: &[BookItem], source: &Path, prefix: &Path, from: &str) -> Result<PathBuf> {
    let path = Path::new(from);
    ensure!(
        prepared::safe_relative(path),
        "--from must be a safe book-relative chapter path"
    );
    let relative = path
        .strip_prefix(prefix)
        .context("--from must name a chapter under book.src")?;
    let mut chapters = Vec::new();
    chapters_in(items, &mut chapters);
    let chapter = chapters
        .into_iter()
        .find(|ch| ch.source_path.as_deref() == Some(relative))
        .context("--from does not name an actual SUMMARY chapter")?;
    prepared::chapter_location(chapter, source)?.context("--from requires a physical chapter")
}

fn identity(out: &mut String, label: &str, source: &SourceIdentity) -> Result<()> {
    writeln!(
        out,
        "{label} ID: {} (version {}, schema {}, SHA-256 {})",
        source.id().escape_debug(),
        source.version().escape_debug(),
        source.schema().escape_debug(),
        source.sha256()
    )?;
    Ok(())
}

fn explain(
    out: &mut String,
    runtime: &mut Runtime,
    scope: &Path,
    prefix: &Path,
    body: &str,
    from: &str,
    request: &Request,
) -> Result<()> {
    let (run, key) = runtime.view(
        scope,
        &request.document,
        request.variant.as_deref(),
        request.precision,
    )?;
    let reference = request.reference()?;
    let cell = run
        .publication()
        .resolve(reference)
        .map_err(|error| {
            if matches!(error, mathscribe::PublicationError::NoMatch(_)) {
                anyhow::anyhow!("{error}; use a selection display to explain an absent match")
            } else {
                anyhow::Error::new(error)
            }
        })
        .with_context(|| {
            format!(
                "definition {}",
                origin(prefix, runtime.index().definition(key))
            )
        })?;
    // Exercise the same XML-safe publication boundary used by inline output.
    runtime::render_cell(&cell)?;
    let d = runtime.index().definition(key);
    writeln!(
        out,
        "Reference: {body:?}\nFrom: {} (chapter source scope)\nDefinition: {} ({}, {})",
        from.escape_debug(),
        origin(prefix, d),
        d.document.id(),
        kind(d)
    )?;
    let p = run.provenance();
    writeln!(
        out,
        "Input kind: {}",
        if matches!(p.input_kind(), mathscribe::InputKind::External) {
            "external"
        } else {
            "generated"
        }
    )?;
    identity(out, "Input", p.input())?;
    writeln!(
        out,
        "Document source SHA-256: {}\nRun identity: {}\nDisplay precision: {}",
        p.source_sha256(),
        p.identity(),
        p.display().decimal_places()
    )?;
    for (name, value) in run.parameters() {
        writeln!(out, "Parameter {name}: {value}")?;
    }
    let selection = match reference {
        ValueRef::SelectedCoordinate(s)
        | ValueRef::SelectedField { selection: s, .. }
        | ValueRef::SelectedColumn { selection: s, .. } => Some(s),
        _ => None,
    };
    if let Some(name) = selection {
        let selection = run.selection(name).context("unknown selection")?;
        if let Some(first) = selection.first() {
            writeln!(
                out,
                "Selection {name}: {} ; first coordinate: {} (original index {}, ordered index {})",
                selection.predicate_source(),
                first.coordinate(),
                first.original_index(),
                first.ordered_index()
            )?;
        }
    }
    match cell.value() {
        DataScalar::Number(n) => writeln!(out, "Raw: {n}")?,
        DataScalar::Integer(n) => writeln!(out, "Raw: {n}")?,
        DataScalar::Text(s) => writeln!(out, "Raw: {s:?}")?,
    }
    let mut published = cell.text().to_owned();
    if let Some(unit) = cell.unit() {
        published.push(' ');
        published.push_str(unit);
    }
    writeln!(out, "Published: {published:?}")?;
    match cell.origin() {
        CellOrigin::Parameter { name } => writeln!(out, "Origin: parameter {name}")?,
        CellOrigin::Raw {
            source,
            path,
            coordinate,
            original_index,
            ordered_index,
        } => {
            writeln!(
                out,
                "Origin: raw field {path:?}, coordinate {coordinate}, original index {original_index}, ordered index {ordered_index}"
            )?;
            identity(out, "Source", source)?;
        }
        CellOrigin::Derived(row) => trace(out, &run, row, &mut BTreeSet::new())?,
        _ => bail!("unsupported cell origin"),
    }
    Ok(())
}

fn trace(
    out: &mut String,
    run: &DocumentEvaluation,
    row: &DocumentRow,
    visited: &mut BTreeSet<(String, i64)>,
) -> Result<()> {
    if !visited.insert((row.name().into(), row.coordinate())) {
        return Ok(());
    }
    let column = run.column(row.name()).context("missing derived column")?;
    writeln!(
        out,
        "Derived {} at {}: {} (original index {}, ordered index {})\nExpression: {}",
        row.name(),
        row.coordinate(),
        row.value(),
        row.original_index(),
        row.ordered_index(),
        column.expression_source()
    )?;
    for operand in row.operands() {
        writeln!(
            out,
            "  Operand {} ({}): {}",
            operand.name(),
            if operand.is_next() { "next" } else { "current" },
            operand.value()
        )?;
        match operand.origin() {
            DocumentOrigin::Field(f) => {
                writeln!(
                    out,
                    "    Field {} at {} ({}; original index {}, ordered index {}): {}",
                    f.path(),
                    f.coordinate(),
                    if f.is_next() { "next" } else { "current" },
                    f.original_index(),
                    f.ordered_index(),
                    f.value()
                )?;
                identity(out, "    Source", f.source())?;
            }
            DocumentOrigin::Parameter(p) => {
                writeln!(out, "    Parameter {}: {}", p.name(), p.value())?
            }
            DocumentOrigin::Derived(r) => {
                writeln!(out, "    Derived {} at {}", r.name(), r.coordinate())?;
                trace(out, run, r, visited)?;
            }
            _ => bail!("unsupported operand origin"),
        }
    }
    Ok(())
}
