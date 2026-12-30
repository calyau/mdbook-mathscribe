use crate::request;
use anyhow::{Context, Result, ensure};
use mathscribe::{CoordinateRange, DocumentEvaluation, InputKind, PublishedMath, TableColumn};
use serde::Deserialize;
use std::fmt::Write;

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum At {
    Coordinate(i64),
    Selection(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Equation {
    calculation: String,
    expression: String,
    variant: Option<String>,
    latex: Option<bool>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Worked {
    calculation: String,
    expression: String,
    at: At,
    variant: Option<String>,
    precision: Option<u8>,
    latex: Option<bool>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Selection {
    calculation: String,
    selection: String,
    variant: Option<String>,
    latex: Option<bool>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    calculation: String,
    caption: String,
    columns: Vec<String>,
    range: Option<Vec<i64>>,
    precision: Option<u8>,
    variant: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Provenance {
    calculation: String,
    variant: Option<String>,
    precision: Option<u8>,
}

pub enum View {
    Equation(Equation),
    Worked(Worked),
    Selection(Selection),
    Table(Table),
    Provenance(Provenance),
}

impl View {
    pub fn parse(header: &str, body: &str) -> Result<Self> {
        fn parse<T: serde::de::DeserializeOwned>(body: &str, header: &str) -> Result<T> {
            toml::from_str(body)
                .map_err(|e| anyhow::anyhow!("invalid {header} TOML: {}", e.message()))
        }
        let view = match header {
            "equation" => Self::Equation(parse(body, header)?),
            "worked-example" => Self::Worked(parse(body, header)?),
            "selection" => Self::Selection(parse(body, header)?),
            "table" => Self::Table(parse(body, header)?),
            "provenance" => Self::Provenance(parse(body, header)?),
            _ => anyhow::bail!("unknown view {header}"),
        };
        ensure!(
            request::identifier(view.calculation()),
            "calculation must be a nonempty identifier"
        );
        if let Some(v) = view.variant() {
            ensure!(request::identifier(v), "invalid variant name");
        }
        ensure!(view.precision() <= 15, "precision must be 0..15");
        match &view {
            Self::Equation(v) => ensure!(request::name(&v.expression), "invalid expression name"),
            Self::Worked(v) => {
                ensure!(request::name(&v.expression), "invalid expression name");
                match &v.at {
                    At::Coordinate(n) => {
                        ensure!(request::safe_coordinate(*n), "at coordinate out of range")
                    }
                    At::Selection(s) => {
                        ensure!(
                            !s.as_bytes()
                                .first()
                                .is_some_and(|c| c.is_ascii_digit() || *c == b'+' || *c == b'-'),
                            "at must be an unquoted integer coordinate"
                        );
                        ensure!(
                            request::identifier(s),
                            "at must be an integer coordinate or selection name"
                        );
                    }
                }
            }
            Self::Selection(v) => {
                ensure!(request::identifier(&v.selection), "invalid selection name")
            }
            Self::Table(v) => {
                ensure!(!v.caption.trim().is_empty(), "caption must be nonempty");
                validate_text(&v.caption)?;
                ensure!(!v.columns.is_empty(), "columns must be nonempty");
                for col in &v.columns {
                    parse_column(col)?;
                }
                if let Some(range) = &v.range {
                    let [a, b] = range.as_slice() else {
                        anyhow::bail!("range must contain exactly two coordinates");
                    };
                    ensure!(
                        request::safe_coordinate(*a) && request::safe_coordinate(*b) && a <= b,
                        "range must contain ordered safe integer coordinates"
                    );
                }
            }
            Self::Provenance(_) => {}
        }
        Ok(view)
    }
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Equation(_) => "equation",
            Self::Worked(_) => "worked-example",
            Self::Selection(_) => "selection",
            Self::Table(_) => "table",
            Self::Provenance(_) => "provenance",
        }
    }
    pub fn calculation(&self) -> &str {
        match self {
            Self::Equation(v) => &v.calculation,
            Self::Worked(v) => &v.calculation,
            Self::Selection(v) => &v.calculation,
            Self::Table(v) => &v.calculation,
            Self::Provenance(v) => &v.calculation,
        }
    }
    pub fn variant(&self) -> Option<&str> {
        match self {
            Self::Equation(v) => v.variant.as_deref(),
            Self::Worked(v) => v.variant.as_deref(),
            Self::Selection(v) => v.variant.as_deref(),
            Self::Table(v) => v.variant.as_deref(),
            Self::Provenance(v) => v.variant.as_deref(),
        }
    }
    pub fn precision(&self) -> u8 {
        match self {
            Self::Worked(v) => v.precision,
            Self::Table(v) => v.precision,
            Self::Provenance(v) => v.precision,
            _ => None,
        }
        .unwrap_or(2)
    }

    pub fn render(&self, run: &DocumentEvaluation, epub: bool) -> Result<String> {
        let publication = run.publication();
        let label = match self {
            Self::Equation(v) => &v.expression,
            Self::Worked(v) => &v.expression,
            Self::Selection(v) => &v.selection,
            _ => "",
        };
        let title = match self {
            Self::Equation(_) => "Equation",
            Self::Worked(_) => "Worked example",
            Self::Selection(_) => "Selection",
            _ => "",
        };
        let unit = if let Self::Equation(v) = self {
            run.column(&v.expression)
                .and_then(|column| column.unit())
                .map(|u| format!(" ({u})"))
                .unwrap_or_default()
        } else {
            String::new()
        };
        let label = format!(
            "{title} · {} · {label}{unit}{}",
            self.calculation(),
            self.variant()
                .map(|v| format!(" ({v})"))
                .unwrap_or_default()
        );
        match self {
            Self::Equation(v) => math(
                publication.equation(&v.expression)?,
                v.latex.unwrap_or(false),
                epub,
                &label,
            ),
            Self::Worked(v) => {
                let coordinate = match &v.at {
                    At::Coordinate(n) => *n,
                    At::Selection(s) => {
                        let selected = run
                            .selection(s)
                            .with_context(|| format!("unknown selection {s}"))?;
                        selected.first().ok_or_else(|| anyhow::anyhow!("no match for {s}; use a selection display to explain an absent match"))?.coordinate()
                    }
                };
                math(
                    publication.worked(&v.expression, coordinate)?,
                    v.latex.unwrap_or(false),
                    epub,
                    &label,
                )
            }
            Self::Selection(v) => math(
                publication.selection(&v.selection)?,
                v.latex.unwrap_or(false),
                epub,
                &label,
            ),
            Self::Table(v) => {
                let columns = v
                    .columns
                    .iter()
                    .map(|s| parse_column(s))
                    .collect::<Result<Vec<_>>>()?;
                let range = v
                    .range
                    .as_deref()
                    .map(|r| {
                        let [a, b] = r else {
                            anyhow::bail!("range must contain exactly two coordinates");
                        };
                        Ok(CoordinateRange::new(*a, *b)?)
                    })
                    .transpose()?;
                let table = publication.table(&columns, range)?;
                let mut out = format!(
                    "\n<div class=\"mathscribe-table\" role=\"region\" aria-label=\"{}\" tabindex=\"0\" style=\"max-width:100%;overflow-x:auto\">\n<table>\n<caption>{}</caption>\n<thead><tr>",
                    text(&v.caption)?,
                    text(&v.caption)?
                );
                for col in &v.columns {
                    write!(out, "<th scope=\"col\">{}</th>", text(col)?)?;
                }
                out.push_str("</tr></thead>\n<tbody>\n");
                for row in table.rows() {
                    write!(out, "<tr data-coordinate=\"{}\">", row.coordinate())?;
                    for (col, cell) in columns.iter().zip(row.cells()) {
                        let tag = if matches!(col, TableColumn::Coordinate) {
                            "th scope=\"row\""
                        } else {
                            "td"
                        };
                        let close = if matches!(col, TableColumn::Coordinate) {
                            "th"
                        } else {
                            "td"
                        };
                        let mut value = cell.text().to_owned();
                        if let Some(unit) = cell.unit() {
                            value.push(' ');
                            value.push_str(unit);
                        }
                        write!(out, "<{tag}>{}</{close}>", text(&value)?)?;
                    }
                    out.push_str("</tr>\n");
                }
                out.push_str("</tbody>\n</table>\n");
                if table.rows().is_empty() {
                    out.push_str("<p>No rows in this range.</p>\n");
                }
                out.push_str("</div>\n");
                Ok(out)
            }
            Self::Provenance(_) => provenance(run),
        }
    }
}

fn parse_column(s: &str) -> Result<TableColumn<'_>> {
    if s == "coordinate" {
        return Ok(TableColumn::Coordinate);
    }
    if let Some(path) = s.strip_prefix("field:") {
        ensure!(request::path(path), "invalid table field path {path:?}");
        return Ok(TableColumn::Field(path));
    }
    if let Some(name) = s.strip_prefix("column:") {
        ensure!(request::name(name), "invalid table column name {name:?}");
        return Ok(TableColumn::Column(name));
    }
    anyhow::bail!("invalid table column {s:?}; use coordinate, field:PATH or column:NAME")
}

fn validate_text(s: &str) -> Result<()> {
    ensure!(s.chars().all(|c| matches!(c, '\t'|'\n'|'\r'|'\u{20}'..='\u{d7ff}'|'\u{e000}'..='\u{fffd}'|'\u{10000}'..='\u{10ffff}')), "text contains a character forbidden in XML");
    Ok(())
}

// Encode punctuation and line breaks as character references so Markdown
// cannot interpret text or terminate the surrounding HTML block.
pub fn text(s: &str) -> Result<String> {
    validate_text(s)?;
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_punctuation() || c.is_ascii_control() {
            write!(out, "&#{};", u32::from(c))?;
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

fn math(m: PublishedMath, latex: bool, epub: bool, label: &str) -> Result<String> {
    let native = if epub {
        m.mathml()
            .replacen("<math ", "<math aria-hidden=\"true\" ", 1)
    } else {
        m.mathml().to_owned()
    };
    let mut out = format!(
        "\n<div class=\"mathscribe-equation\" role=\"region\" aria-label=\"Mathematical expression\" tabindex=\"0\" style=\"max-width:100%;overflow-x:auto;padding:0.5em 0\">\n{}\n</div>\n",
        native
    );
    if epub {
        let reading = crate::notation::reading(&m)?;
        writeln!(
            out,
            "<div class=\"mathscribe-reading\"><p class=\"mathscribe-reading-title\"><strong>{}</strong></p><p>{}</p></div>",
            text(label)?,
            text(&reading)?
        )?;
    }
    if latex {
        write!(
            out,
            "\n<details class=\"mathscribe-latex\"><summary>LaTeX source</summary><pre><code>{}</code></pre></details>\n",
            text(m.latex())?
        )?;
    }
    Ok(out)
}

fn provenance(run: &DocumentEvaluation) -> Result<String> {
    let p = run.provenance();
    let mut fields = vec![
        ("Schema".to_owned(), p.schema().to_string()),
        ("Document".into(), p.document_id().into()),
        (
            "Location".into(),
            p.location().to_string_lossy().into_owned(),
        ),
        ("Source SHA-256".into(), p.source_sha256().into()),
        ("Software".into(), p.software().into()),
        (
            "Parameters".into(),
            p.parameters()
                .iter()
                .map(|(n, v)| format!("{n} = {v}"))
                .collect::<Vec<_>>()
                .join(", "),
        ),
        (
            "Input".into(),
            match p.input_kind() {
                InputKind::External => "external".into(),
                InputKind::Generated(_) => "generated".into(),
                _ => "unknown".into(),
            },
        ),
        ("Input ID".into(), p.input().id().into()),
        ("Input version".into(), p.input().version().into()),
        ("Input schema".into(), p.input().schema().into()),
        ("Input SHA-256".into(), p.input().sha256().into()),
        (
            "Display precision".into(),
            p.display().decimal_places().to_string(),
        ),
        ("Run identity".into(), p.identity().into()),
    ];
    if let InputKind::Generated(d) = p.input_kind() {
        fields.push((
            "Generated domain".into(),
            format!(
                "{}: start {}, end {}, step {}, count {}",
                d.variable(),
                d.start(),
                d.end(),
                d.step(),
                d.count()
            ),
        ));
    }
    let mut out = String::from(
        "\n<div class=\"mathscribe-provenance\" style=\"overflow-wrap:anywhere\">\n<dl>\n",
    );
    for (label, value) in fields {
        writeln!(out, "<dt>{}</dt><dd>{}</dd>", text(&label)?, text(&value)?)?;
    }
    out.push_str("</dl>\n</div>\n");
    Ok(out)
}
