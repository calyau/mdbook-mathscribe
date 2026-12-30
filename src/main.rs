mod archive;
mod cli;
mod data;
mod host;
mod index;
mod markdown;
mod notation;
mod prepared;
mod request;
mod runtime;
mod views;

use anyhow::{Context, Result, ensure};
use mdbook_preprocessor::{MDBOOK_VERSION, PreprocessorContext, book::Book};
use std::{
    io::{self, Write},
    process::ExitCode,
};

#[derive(serde::Deserialize)]
struct HostHeader {
    mdbook_version: String,
    renderer: String,
}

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
            ensure!(
                matches!(renderer.as_str(), "html" | "epub"),
                "unsupported renderer"
            );
            return Ok(());
        }
        [command, input, output] if command == "finish-epub" => {
            return archive::finish(input, output);
        }
        [] => {}
        _ => return cli::run(&args),
    }
    // The Book schema varies by host version. Check the typed context before
    // interpreting the second tuple member as this version's Book.
    let (raw_context, raw_book): (
        Box<serde_json::value::RawValue>,
        Box<serde_json::value::RawValue>,
    ) = serde_json::from_reader(io::stdin().lock()).context("invalid preprocessor input")?;
    let header: HostHeader =
        serde_json::from_str(raw_context.get()).context("invalid preprocessor context")?;
    ensure!(
        header.mdbook_version == MDBOOK_VERSION && MDBOOK_VERSION == "0.5.4",
        "requires mdBook 0.5.4, received {}",
        header.mdbook_version
    );
    ensure!(
        matches!(header.renderer.as_str(), "html" | "epub"),
        "unsupported renderer {}",
        header.renderer
    );
    let variants = runtime::protocol_variants(raw_context.get())?;
    let ctx: PreprocessorContext =
        serde_json::from_str(raw_context.get()).context("invalid preprocessor context")?;
    let mut book: Book =
        serde_json::from_str(raw_book.get()).context("invalid mdBook 0.5.4 Book")?;
    let (source, data_root, directory) = prepared::settings(&ctx.config, &ctx.root)?;
    prepared::Prepared::new(
        &book,
        &source,
        data_root,
        &directory,
        variants,
        &ctx.renderer,
    )?
    .publish(&mut book, &ctx.renderer)?;
    let output = serde_json::to_vec(&book).context("serialize book")?;
    io::stdout().lock().write_all(&output).context("write book")
}
