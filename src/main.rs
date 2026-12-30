mod index;
mod markdown;

use anyhow::{Context, Result, bail, ensure};
use mdbook_preprocessor::{
    MDBOOK_VERSION,
    book::{BookItem, Chapter},
    parse_input,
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
    let (ctx, mut book) = parse_input(io::stdin().lock()).context("invalid preprocessor input")?;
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
    let index = index::Index::discover(&source, directory)?;
    process_items(&mut book.items, &source, &index, &ctx.renderer)?;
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
    !path.as_os_str().is_empty() && path.components().all(|c| matches!(c, Component::Normal(_)))
}

fn chapter_scope(chapter: &Chapter, source: &Path) -> Result<Option<PathBuf>> {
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
    let parent = relative.parent().unwrap_or_else(|| Path::new(""));
    Ok(Some(parent.to_owned()))
}

fn process_items(
    items: &mut [BookItem],
    source: &Path,
    index: &index::Index,
    renderer: &str,
) -> Result<()> {
    for item in items {
        if let BookItem::Chapter(chapter) = item {
            let blocks = markdown::equations(&chapter.content).with_context(|| {
                format!(
                    "{renderer} {}",
                    chapter
                        .source_path
                        .as_deref()
                        .unwrap_or_else(|| Path::new("(draft)"))
                        .display()
                )
            })?;
            if !blocks.is_empty() {
                let scope = chapter_scope(chapter, source)?
                    .context("active equation needs a chapter source path")?;
                let label = chapter
                    .source_path
                    .as_deref()
                    .unwrap_or_else(|| Path::new("(draft)"));
                let mut output = String::new();
                let mut end = 0;
                for block in blocks {
                    let (line, column) = markdown::position(&chapter.content, block.range.start);
                    let rendered = index
                        .render(&scope, &block.calculation, &block.expression)
                        .with_context(|| {
                            format!("{renderer} {}:{line}:{column}", label.display())
                        })?;
                    output.push_str(&chapter.content[end..block.range.start]);
                    output.push_str(&rendered);
                    end = block.range.end;
                }
                output.push_str(&chapter.content[end..]);
                chapter.content = output;
            }
            process_items(&mut chapter.sub_items, source, index, renderer)?;
        }
    }
    Ok(())
}
