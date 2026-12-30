mod data;
mod index;
mod markdown;

use anyhow::{Context, Result, bail, ensure};
use mdbook_preprocessor::{
    MDBOOK_VERSION, PreprocessorContext,
    book::{Book, BookItem, Chapter},
};
use std::{
    io::{self, Write},
    path::{Component, Path, PathBuf},
    process::ExitCode,
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("mdbook-mathscribe: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| anyhow::anyhow!("arguments must be UTF-8"))
        })
        .collect::<Result<_>>()?;
    match args.as_slice() {
        [command, renderer] if command == "supports" => {
            ensure!(renderer == "html", "unsupported renderer");
            return Ok(());
        }
        [] => {}
        _ => bail!("expected no arguments or supports <renderer>"),
    }
    // The Book schema varies by host version. Check the typed context before
    // interpreting the second tuple member as this version's Book.
    let (ctx, raw_book): (PreprocessorContext, serde_json::Value) =
        serde_json::from_reader(io::stdin().lock()).context("invalid preprocessor input")?;
    ensure!(
        ctx.mdbook_version == MDBOOK_VERSION && MDBOOK_VERSION == "0.5.4",
        "requires mdBook 0.5.4, received {}",
        ctx.mdbook_version
    );
    ensure!(
        ctx.renderer == "html",
        "unsupported renderer {}",
        ctx.renderer
    );
    let mut book: Book = serde_json::from_value(raw_book).context("invalid mdBook 0.5.4 Book")?;
    let directory: Option<String> = ctx.config.get("preprocessor.mathscribe.directory")?;
    let directory = directory.as_deref().unwrap_or("maths");
    ensure!(
        is_component(Path::new(directory)),
        "directory must be one normal path component"
    );
    ensure!(
        safe_relative(&ctx.config.book.src),
        "book.src must be a safe relative path"
    );
    let source = ctx
        .root
        .join(&ctx.config.book.src)
        .canonicalize()
        .context("cannot resolve book source root")?;
    let data_root = match ctx
        .config
        .get::<PathBuf>("preprocessor.mathscribe.data-root")?
    {
        None => source.clone(),
        Some(relative) => {
            ensure!(
                safe_relative(&relative),
                "data-root must be a nonempty book-relative path"
            );
            let book_root = ctx
                .root
                .canonicalize()
                .context("cannot resolve book root")?;
            let root = book_root
                .join(relative)
                .canonicalize()
                .context("cannot resolve data-root")?;
            ensure!(
                root.starts_with(&book_root) && root.is_dir(),
                "data-root escapes book root or is not a directory"
            );
            root
        }
    };
    let mut index = index::Index::discover(&source, directory)
        .with_context(|| format!("{} definition discovery", ctx.renderer))?;
    let mut pending = Vec::new();
    collect_definitions(&book.items, &source, &ctx.renderer, &mut pending)
        .with_context(|| format!("{} definition collection", ctx.renderer))?;
    pending.sort_by(|a: &Pending, b| (&a.path, a.start).cmp(&(&b.path, b.start)));
    for definition in pending {
        index
            .add_embedded(
                &definition.path,
                &definition.chapter,
                definition.start,
                definition.body_start,
                &definition.body,
            )
            .with_context(|| format!("{} definition collection", ctx.renderer))?;
    }
    index
        .validate()
        .with_context(|| format!("{} definition validation", ctx.renderer))?;
    let mut resolver = data::HostResolver::new(data_root);
    process_items(
        &mut book.items,
        &source,
        &index,
        &mut resolver,
        &ctx.renderer,
    )?;
    let output = serde_json::to_vec(&book).context("serialize book")?;
    io::stdout().lock().write_all(&output).context("write book")
}

fn is_component(path: &Path) -> bool {
    let mut components = path.components();
    matches!(components.next(), Some(Component::Normal(_)))
        && components.next().is_none()
        && path.as_os_str() == path.file_name().unwrap_or_default()
}

fn safe_relative(path: &Path) -> bool {
    path.to_str().is_some_and(|s| {
        !s.contains(['\\', ':', '\0'])
            && s.split('/')
                .all(|part| !part.is_empty() && part != "." && part != "..")
    }) && path.components().all(|c| matches!(c, Component::Normal(_)))
}

fn chapter_location(chapter: &Chapter, source: &Path) -> Result<Option<PathBuf>> {
    let Some(path) = &chapter.source_path else {
        return Ok(None);
    };
    ensure!(safe_relative(path), "unsafe chapter source path");
    let physical = source
        .join(path)
        .canonicalize()
        .context("cannot resolve chapter source path")?;
    ensure!(
        physical.starts_with(source) && physical.is_file(),
        "chapter source outside source root or not a file"
    );
    let relative = physical
        .strip_prefix(source)
        .context("chapter source outside source root")?;
    Ok(Some(relative.to_owned()))
}

struct Pending {
    path: PathBuf,
    chapter: String,
    start: usize,
    body_start: usize,
    body: String,
}

fn collect_definitions(
    items: &[BookItem],
    source: &Path,
    renderer: &str,
    pending: &mut Vec<Pending>,
) -> Result<()> {
    for item in items {
        if let BookItem::Chapter(chapter) = item {
            let label = chapter
                .source_path
                .as_deref()
                .unwrap_or_else(|| Path::new("(draft)"));
            let blocks = markdown::blocks(&chapter.content)
                .with_context(|| format!("{renderer} {}", label.display()))?;
            if !blocks.is_empty() {
                let path = chapter_location(chapter, source)?
                    .context("active Mathscribe fence needs a chapter source path")?;
                for block in blocks {
                    if let markdown::Operation::Define { body, body_start } = block.operation {
                        pending.push(Pending {
                            path: path.clone(),
                            chapter: chapter.content.clone(),
                            start: block.range.start,
                            body_start,
                            body,
                        });
                    }
                }
            }
            collect_definitions(&chapter.sub_items, source, renderer, pending)?;
        }
    }
    Ok(())
}

fn process_items(
    items: &mut [BookItem],
    source: &Path,
    index: &index::Index,
    resolver: &mut data::HostResolver,
    renderer: &str,
) -> Result<()> {
    for item in items {
        if let BookItem::Chapter(chapter) = item {
            let blocks = markdown::blocks(&chapter.content)?;
            if !blocks.is_empty() {
                let path = chapter_location(chapter, source)?
                    .context("active Mathscribe fence needs a chapter source path")?;
                let scope = path.parent().unwrap_or_else(|| Path::new(""));
                let label = chapter
                    .source_path
                    .as_deref()
                    .unwrap_or_else(|| Path::new("(draft)"));
                let mut output = String::new();
                let mut end = 0;
                for block in blocks {
                    let (line, column) = markdown::position(&chapter.content, block.range.start);
                    let replacement = match block.operation {
                        markdown::Operation::Define { .. } => String::new(),
                        markdown::Operation::Equation {
                            calculation,
                            expression,
                        } => index
                            .render(scope, &calculation, &expression, resolver)
                            .with_context(|| {
                                format!("{renderer} {}:{line}:{column}", label.display())
                            })?,
                    };
                    output.push_str(&chapter.content[end..block.range.start]);
                    output.push_str(&replacement);
                    end = block.range.end;
                }
                output.push_str(&chapter.content[end..]);
                chapter.content = output;
            }
            process_items(&mut chapter.sub_items, source, index, resolver, renderer)?;
        }
    }
    Ok(())
}
