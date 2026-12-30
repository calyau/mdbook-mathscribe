use anyhow::{Result, bail, ensure};
use mathscribe::{RowOffset, ValueRef};

#[derive(Debug, Clone)]
enum Anchor {
    Selection(String),
    Coordinate(i64),
}

#[derive(Debug, Clone)]
enum Selector {
    Parameter(String),
    Coordinate,
    Field(String),
    Next(String),
    Result(String),
}

#[derive(Debug, Clone)]
pub struct Request {
    pub document: String,
    anchor: Option<Anchor>,
    selector: Selector,
    pub precision: u8,
    pub variant: Option<String>,
}

pub fn identifier(s: &str) -> bool {
    let mut bytes = s.bytes();
    s.len() <= 64
        && bytes.next().is_some_and(|c| c.is_ascii_alphabetic())
        && bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

pub(crate) fn path(s: &str) -> bool {
    s.len() <= 255
        && s.split('.').count() <= 16
        && s.split('.').all(|part| {
            let mut b = part.bytes();
            b.next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
                && b.all(|c| c.is_ascii_alphanumeric() || c == b'_')
        })
}

pub(crate) fn name(s: &str) -> bool {
    path(s) && s != "next" && s != "log2"
}

pub(crate) fn safe_coordinate(n: i64) -> bool {
    (-9_007_199_254_740_991..=9_007_199_254_740_991).contains(&n)
}

fn coordinate(s: &str) -> Result<i64> {
    let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
    ensure!(
        !digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit()),
        "expected a decimal integer coordinate"
    );
    let value: i64 = s
        .parse()
        .map_err(|_| anyhow::anyhow!("coordinate out of range"))?;
    ensure!(safe_coordinate(value), "coordinate out of range");
    Ok(value)
}

fn unknown_selector(token: &str) -> anyhow::Error {
    let choices = ["param", "coordinate", "field", "next", "result"];
    let nearest = choices
        .iter()
        .min_by_key(|c| crate::markdown::edit_distance(token, c));
    let suggestion = nearest
        .filter(|c| crate::markdown::edit_distance(token, c) <= 3)
        .map(|c| format!("; did you mean {c}?"))
        .unwrap_or_default();
    anyhow::anyhow!(
        "unknown selector; use param:NAME, coordinate, field:PATH, next:PATH or result:NAME{suggestion}"
    )
}

impl Request {
    pub fn parse(body: &str) -> Result<Self> {
        let mut words = body.split_whitespace();
        let head = words
            .next()
            .ok_or_else(|| anyhow::anyhow!("missing document"))?;
        let (document, anchor) = match head.split_once("::") {
            Some((doc, a)) => {
                ensure!(!a.is_empty(), "missing anchor after ::");
                let anchor = if a
                    .as_bytes()
                    .first()
                    .is_some_and(|c| c.is_ascii_digit() || *c == b'+' || *c == b'-')
                {
                    Anchor::Coordinate(coordinate(a)?)
                } else {
                    ensure!(identifier(a), "invalid selection identifier");
                    Anchor::Selection(a.into())
                };
                (doc, Some(anchor))
            }
            None => (head, None),
        };
        ensure!(identifier(document), "invalid document identifier");
        let token = words.next().ok_or_else(|| {
            anyhow::anyhow!(
                "missing selector; use param:NAME, coordinate, field:PATH, next:PATH or result:NAME"
            )
        })?;
        let selector = if token == "coordinate" {
            Selector::Coordinate
        } else if let Some((kind, operand)) = token.split_once(':') {
            match kind {
                "param" if name(operand) => Selector::Parameter(operand.into()),
                "field" if path(operand) => Selector::Field(operand.into()),
                "next" if path(operand) => Selector::Next(operand.into()),
                "result" if identifier(operand) && !operand.contains('-') && name(operand) => {
                    Selector::Result(operand.into())
                }
                "param" | "field" | "next" | "result" => {
                    bail!("invalid or missing selector operand")
                }
                _ => return Err(unknown_selector(kind)),
            }
        } else {
            bail!(
                "unknown selector; use param:NAME, coordinate, field:PATH, next:PATH or result:NAME"
            )
        };
        match (&anchor, &selector) {
            (None, Selector::Parameter(_))
            | (Some(_), Selector::Coordinate | Selector::Field(_) | Selector::Result(_))
            | (Some(Anchor::Selection(_)), Selector::Next(_)) => {}
            (Some(Anchor::Coordinate(_)), Selector::Next(_)) => {
                bail!("next: requires a named selection")
            }
            _ => bail!(
                "selector requires a matching anchor; use DOCUMENT param:NAME or DOCUMENT::ANCHOR SELECTOR"
            ),
        }
        let mut precision = None;
        let mut variant = None;
        for option in words {
            let (key, value) = option.split_once('=').ok_or_else(|| {
                anyhow::anyhow!("invalid option; use precision=0..15 or variant=NAME")
            })?;
            match key {
                "precision" => {
                    ensure!(precision.is_none(), "duplicate precision");
                    ensure!(
                        !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()),
                        "precision must be 0..15"
                    );
                    let n: u8 = value
                        .parse()
                        .map_err(|_| anyhow::anyhow!("precision must be 0..15"))?;
                    ensure!(n <= 15, "precision must be 0..15");
                    precision = Some(n);
                }
                "variant" => {
                    ensure!(variant.is_none(), "duplicate variant");
                    ensure!(identifier(value), "invalid or missing variant name");
                    variant = Some(value.into());
                }
                _ => bail!("unknown option; use precision=0..15 or variant=NAME"),
            }
        }
        Ok(Self {
            document: document.into(),
            anchor,
            selector,
            precision: precision.unwrap_or(2),
            variant,
        })
    }

    pub fn reference(&self) -> Result<ValueRef<'_>> {
        Ok(match (&self.anchor, &self.selector) {
            (None, Selector::Parameter(n)) => ValueRef::Parameter(n),
            (Some(Anchor::Coordinate(c)), Selector::Coordinate) => ValueRef::Coordinate(*c),
            (Some(Anchor::Coordinate(c)), Selector::Field(p)) => ValueRef::Field {
                path: p,
                coordinate: *c,
            },
            (Some(Anchor::Coordinate(c)), Selector::Result(n)) => ValueRef::Column {
                name: n,
                coordinate: *c,
            },
            (Some(Anchor::Selection(s)), Selector::Coordinate) => ValueRef::SelectedCoordinate(s),
            (Some(Anchor::Selection(s)), Selector::Field(p)) => ValueRef::SelectedField {
                selection: s,
                path: p,
                offset: RowOffset::Current,
            },
            (Some(Anchor::Selection(s)), Selector::Next(p)) => ValueRef::SelectedField {
                selection: s,
                path: p,
                offset: RowOffset::Next,
            },
            (Some(Anchor::Selection(s)), Selector::Result(n)) => ValueRef::SelectedColumn {
                selection: s,
                column: n,
            },
            _ => bail!("invalid anchor and selector combination"),
        })
    }
}
