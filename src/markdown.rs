use crate::{request::Request, views::View};
use anyhow::{Context, Result, bail, ensure};
use pulldown_cmark::{CodeBlockKind, Event, LinkType, Parser, Tag, TagEnd};
use std::ops::Range;

pub struct Block {
    pub range: Range<usize>,
    pub operation: Operation,
}

pub enum Operation {
    Inline(Request),
    Define { body: String, body_start: usize },
    View(View),
}

enum Header {
    Define,
    View(&'static str),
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
        "mathscribe,equation" => Ok(Some(Header::View("equation"))),
        "mathscribe,worked-example" => Ok(Some(Header::View("worked-example"))),
        "mathscribe,selection" => Ok(Some(Header::View("selection"))),
        "mathscribe,table" => Ok(Some(Header::View("table"))),
        "mathscribe,provenance" => Ok(Some(Header::View("provenance"))),
        _ => {
            let operation = suffix.trim_start_matches(',').trim();
            let choices = [
                "define",
                "equation",
                "worked-example",
                "selection",
                "table",
                "provenance",
            ];
            let nearest = choices
                .iter()
                .min_by_key(|choice| edit_distance(operation, choice))
                .copied()
                .unwrap_or("define");
            bail!(
                "invalid or missing operation {header:?}; use mathscribe,{nearest} with no spaces"
            )
        }
    }
}

// Compare header spellings before any document evaluation.
pub(crate) fn edit_distance(a: &str, b: &str) -> usize {
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut current = vec![i + 1];
        for (j, y) in b.bytes().enumerate() {
            current.push(
                (current[j] + 1)
                    .min(previous[j + 1] + 1)
                    .min(previous[j] + usize::from(x != y)),
            );
        }
        previous = current;
    }
    previous[b.len()]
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
                        Header::View(header) => Operation::View(
                            View::parse(header, &body)
                                .with_context(|| format!("mathscribe,{header} at {line}:{col}"))?,
                        ),
                    };
                    result.push(Block { range, operation });
                }
            }
            _ => {}
        }
    }
    result.extend(inline(text)?);
    result.sort_by_key(|block| block.range.start);
    Ok(result)
}

// Restrict the source scan to parser-recognized paragraphs. Literal ranges are
// taken from the same offset stream. Images and implicit links stay literal.
fn inline(text: &str) -> Result<Vec<Block>> {
    let mut paragraphs = Vec::new();
    let mut paragraph: Option<(Range<usize>, bool)> = None;
    let mut protected: Vec<Range<usize>> = Vec::new();
    let mut html_stack: Vec<String> = Vec::new();
    let mut depth = 0usize;
    let mut links = Vec::new();
    let mut images = 0usize;
    let mut link_ranges: Vec<Range<usize>> = Vec::new();
    let mut labels: Vec<Range<usize>> = Vec::new();
    for (event, range) in Parser::new(text).into_offset_iter() {
        match &event {
            Event::Start(Tag::Link { link_type, .. }) => links.push(explicit_link(*link_type)),
            Event::End(TagEnd::Link) => {
                links.pop();
            }
            Event::Start(Tag::Image { .. }) => images += 1,
            Event::End(TagEnd::Image) => images -= 1,
            _ => {}
        }
        match event {
            Event::Start(Tag::Item | Tag::BlockQuote(_)) => depth += 1,
            Event::End(TagEnd::Item | TagEnd::BlockQuote(_)) => depth -= 1,
            Event::Start(Tag::Paragraph) => {
                paragraph = Some((range, depth != 0));
                protected.clear();
                link_ranges.clear();
                labels.clear();
                html_stack.clear();
            }
            Event::End(TagEnd::Paragraph) => {
                if let Some((span, container)) = paragraph.take() {
                    // Protect destinations and delimiters while retaining text
                    // ranges in link labels as ordinary prose.
                    for link in &link_ranges {
                        let mut cursor = link.start;
                        for label in labels
                            .iter()
                            .filter(|r| r.start >= link.start && r.end <= link.end)
                        {
                            if cursor < label.start {
                                protected.push(cursor..label.start);
                            }
                            cursor = cursor.max(label.end);
                        }
                        if cursor < link.end {
                            protected.push(cursor..link.end);
                        }
                    }
                    paragraphs.push((span, container, std::mem::take(&mut protected)));
                }
            }
            Event::Start(Tag::Link { link_type, .. }) if paragraph.is_some() => {
                if explicit_link(link_type) {
                    link_ranges.push(range);
                } else {
                    protected.push(range);
                }
            }
            Event::Start(Tag::Image { .. }) if paragraph.is_some() => protected.push(range),
            Event::Text(_) | Event::SoftBreak | Event::HardBreak
                if paragraph.is_some()
                    && !links.is_empty()
                    && links.iter().all(|eligible| *eligible)
                    && images == 0
                    && html_stack.is_empty() =>
            {
                labels.push(range)
            }
            Event::Code(_) if paragraph.is_some() => protected.push(range),
            Event::InlineHtml(raw) if paragraph.is_some() || depth > 0 => {
                protected.push(range.clone());
                if let Some((closing, tag)) = html_tag(&raw) {
                    if closing {
                        if let Some(i) = html_stack.iter().rposition(|n| n == &tag) {
                            html_stack.truncate(i);
                        }
                    } else {
                        html_stack.push(tag);
                    }
                }
            }
            Event::Text(_)
                if paragraph.is_none()
                    && depth > 0
                    && links.iter().all(|eligible| *eligible)
                    && images == 0
                    && html_stack.is_empty() =>
            {
                // Tight list items have no Paragraph events.
                for (offset, _) in text[range.clone()].match_indices("{{#ms") {
                    let start = range.start + offset;
                    let after = start + "{{#ms".len();
                    let escaped =
                        text[..start].bytes().rev().take_while(|b| *b == 92).count() % 2 != 0;
                    if !escaped
                        && !text[after..]
                            .chars()
                            .next()
                            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-')
                    {
                        let (line, column) = position(text, start);
                        bail!(
                            "inline request at {line}:{column}: live requests inside lists or quotes are unsupported"
                        );
                    }
                }
            }
            Event::Text(_) | Event::SoftBreak | Event::HardBreak
                if paragraph.is_some() && !html_stack.is_empty() =>
            {
                protected.push(range);
            }
            _ => {}
        }
    }
    let mut result = Vec::new();
    for (span, container, protected) in paragraphs {
        let mut cursor = span.start;
        while let Some(relative) = text[cursor..span.end].find("{{#ms") {
            let start = cursor + relative;
            let after = start + "{{#ms".len();
            cursor = after;
            if text[after..span.end]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-')
            {
                continue;
            }
            let backslashes = text[..start]
                .bytes()
                .rev()
                .take_while(|b| *b == b'\\')
                .count();
            if backslashes % 2 == 1 || protected.iter().any(|r| r.contains(&start)) {
                continue;
            }
            let (line, column) = position(text, start);
            ensure!(
                !container,
                "inline request at {line}:{column}: live requests inside lists or quotes are unsupported"
            );
            let end = text[after..span.end]
                .find("}}")
                .map(|i| after + i + 2)
                .filter(|end| !protected.iter().any(|r| r.start < *end && r.end > start))
                .with_context(|| {
                    format!("inline request at {line}:{column}: missing closing }}}}")
                })?;
            let body = &text[after..end - 2];
            ensure!(
                body.starts_with(char::is_whitespace),
                "inline request at {line}:{column}: expected space after #ms"
            );
            let request = Request::parse(body)
                .with_context(|| format!("inline request at {line}:{column}"))?;
            result.push(Block {
                range: start..end,
                operation: Operation::Inline(request),
            });
            cursor = end;
        }
    }
    Ok(result)
}

// Classify individual parser-provided HTML tokens. Comments and void elements
// do not open a text region. Unpaired opening tags conservatively protect text
// until a matching close or the end of this paragraph.
fn html_tag(raw: &str) -> Option<(bool, String)> {
    let raw = raw.strip_prefix('<')?.strip_suffix('>')?;
    if raw.starts_with(['!', '?']) || raw.ends_with('/') {
        return None;
    }
    let (closing, raw) = raw.strip_prefix('/').map_or((false, raw), |s| (true, s));
    let tag: String = raw
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    if tag.is_empty()
        || matches!(
            tag.to_ascii_lowercase().as_str(),
            "area"
                | "base"
                | "br"
                | "col"
                | "embed"
                | "hr"
                | "img"
                | "input"
                | "link"
                | "meta"
                | "param"
                | "source"
                | "track"
                | "wbr"
        )
    {
        return None;
    }
    Some((closing, tag.to_ascii_lowercase()))
}

// Only links with an independently authored destination or reference key
// have editable label prose. Other link kinds use the label as a target.
fn explicit_link(link_type: LinkType) -> bool {
    matches!(link_type, LinkType::Inline | LinkType::Reference)
}
