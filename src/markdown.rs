use anyhow::{Context, Result, bail, ensure};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use serde::Deserialize;
use std::ops::Range;

pub struct Equation {
    pub range: Range<usize>,
    pub calculation: String,
    pub expression: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    calculation: String,
    expression: String,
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

fn active(header: &str) -> Result<bool> {
    if !header.starts_with("mathscribe") {
        return Ok(false);
    }
    let suffix = &header["mathscribe".len()..];
    if suffix
        .chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-')
    {
        return Ok(false);
    }
    match header {
        "mathscribe,equation" => Ok(true),
        "mathscribe" => bail!("missing operation; use mathscribe,equation"),
        "mathscribe,define"
        | "mathscribe,selection"
        | "mathscribe,worked-example"
        | "mathscribe,table"
        | "mathscribe,provenance" => bail!("operation not yet supported; use mathscribe,equation"),
        _ => bail!("invalid header; use mathscribe,equation with no spaces"),
    }
}

pub fn equations(text: &str) -> Result<Vec<Equation>> {
    let mut result = Vec::new();
    let mut current: Option<(Range<usize>, String)> = None;
    let mut container_depth = 0usize;
    for (event, range) in Parser::new(text).into_offset_iter() {
        match event {
            Event::Start(Tag::Item | Tag::BlockQuote(_)) => container_depth += 1,
            Event::End(TagEnd::Item | TagEnd::BlockQuote(_)) => container_depth -= 1,
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(header))) => {
                let (line, col) = position(text, range.start);
                if active(&header).with_context(|| format!("fence at {line}:{col}"))? {
                    let start = text[..range.start].rfind('\n').map_or(0, |p| p + 1);
                    ensure!(
                        container_depth == 0 && text[start..range.start].chars().all(|c| c == ' '),
                        "fence at {line}:{col}: active fences inside lists or quotes are unsupported"
                    );
                    current = Some((range, String::new()));
                }
            }
            Event::Text(body) => {
                if let Some((_, text)) = &mut current {
                    text.push_str(&body);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((range, body)) = current.take() {
                    let (line, col) = position(text, range.start);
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
                    result.push(Equation {
                        range,
                        calculation: options.calculation,
                        expression: options.expression,
                    });
                }
            }
            _ => {}
        }
    }
    Ok(result)
}
