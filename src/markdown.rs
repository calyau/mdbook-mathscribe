use anyhow::{Context, Result, bail, ensure};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use serde::Deserialize;
use std::ops::Range;

pub struct Block {
    pub range: Range<usize>,
    pub operation: Operation,
}

pub enum Operation {
    Define {
        body: String,
        body_start: usize,
    },
    Equation {
        calculation: String,
        expression: String,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    calculation: String,
    expression: String,
}

enum Header {
    Define,
    Equation,
}

pub fn position(text: &str, offset: usize) -> (usize, usize) {
    let prefix = &text[..offset];
    let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
    let column = prefix
        .rsplit('\n')
        .next()
        .unwrap_or_default()
        .chars()
        .count()
        + 1;
    (line, column)
}

fn active(header: &str) -> Result<Option<Header>> {
    if !header.starts_with("mathscribe") {
        return Ok(None);
    }
    let suffix = &header["mathscribe".len()..];
    if suffix
        .chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-')
    {
        return Ok(None);
    }
    match header {
        "mathscribe,define" => Ok(Some(Header::Define)),
        "mathscribe,equation" => Ok(Some(Header::Equation)),
        "mathscribe" => bail!("missing operation; use mathscribe,define or mathscribe,equation"),
        "mathscribe,selection"
        | "mathscribe,worked-example"
        | "mathscribe,table"
        | "mathscribe,provenance" => {
            bail!("operation not yet supported; use mathscribe,define or mathscribe,equation")
        }
        _ => bail!("invalid header; use mathscribe,define or mathscribe,equation with no spaces"),
    }
}

// The parser's text events can normalize indentation and line endings. Slice
// the original standalone fence so TOML byte spans map directly to the chapter.
fn raw_body(text: &str, range: &Range<usize>) -> Result<(usize, String)> {
    let raw = &text[range.clone()];
    let (opening, rest) = raw.split_once('\n').context("unclosed Mathscribe fence")?;
    let marker = opening
        .as_bytes()
        .first()
        .copied()
        .context("missing fence marker")?;
    let count = opening.bytes().take_while(|b| *b == marker).count();
    let trimmed = rest.trim_end_matches(['\r', '\n']);
    let (body, closing) = trimmed.rsplit_once('\n').unwrap_or(("", trimmed));
    let closing = closing.trim();
    let close_count = closing.bytes().take_while(|b| *b == marker).count();
    ensure!(
        close_count >= count && closing[close_count..].is_empty(),
        "unclosed Mathscribe fence"
    );
    let start = range.start + opening.len() + 1;
    // The newline preceding the closing fence belongs to the authored body.
    let body = if trimmed.contains('\n') {
        format!("{body}\n")
    } else {
        String::new()
    };
    Ok((start, body))
}

pub fn blocks(text: &str) -> Result<Vec<Block>> {
    let mut result = Vec::new();
    let mut current: Option<(Range<usize>, Header)> = None;
    let mut container_depth = 0usize;
    for (event, range) in Parser::new(text).into_offset_iter() {
        match event {
            Event::Start(Tag::Item | Tag::BlockQuote(_)) => container_depth += 1,
            Event::End(TagEnd::Item | TagEnd::BlockQuote(_)) => container_depth -= 1,
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(header))) => {
                let (line, col) = position(text, range.start);
                if let Some(operation) =
                    active(&header).with_context(|| format!("fence at {line}:{col}"))?
                {
                    let start = text[..range.start].rfind('\n').map_or(0, |p| p + 1);
                    ensure!(
                        container_depth == 0 && text[start..range.start].chars().all(|c| c == ' '),
                        "fence at {line}:{col}: active fences inside lists or quotes are unsupported"
                    );
                    current = Some((range, operation));
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((range, header)) = current.take() {
                    let (line, col) = position(text, range.start);
                    let (body_start, body) =
                        raw_body(text, &range).with_context(|| format!("fence at {line}:{col}"))?;
                    let operation = match header {
                        Header::Define => Operation::Define { body, body_start },
                        Header::Equation => {
                            let options: Options = toml::from_str(&body)
                                .map_err(|e: toml::de::Error| {
                                    anyhow::anyhow!("invalid equation TOML: {}", e.message())
                                })
                                .with_context(|| format!("fence at {line}:{col}"))?;
                            ensure!(
                                !options.calculation.trim().is_empty()
                                    && !options.expression.trim().is_empty(),
                                "fence at {line}:{col}: calculation and expression must be nonempty"
                            );
                            Operation::Equation {
                                calculation: options.calculation,
                                expression: options.expression,
                            }
                        }
                    };
                    result.push(Block { range, operation });
                }
            }
            _ => {}
        }
    }
    Ok(result)
}
