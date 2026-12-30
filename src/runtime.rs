use crate::{
    data::HostResolver,
    index::{self, Index},
    request::{self, Request},
};
use anyhow::{Context, Result, bail, ensure};
use mathscribe::{DisplaySettings, DocumentEvaluation, PublicationError, PublishedCell};
use std::{collections::BTreeMap, path::Path, rc::Rc};

type Bindings = Vec<(String, u64)>;
type Variants = BTreeMap<String, BTreeMap<String, f64>>;

pub struct Runtime {
    index: Index,
    resolver: HostResolver,
    variants: Variants,
    bases: BTreeMap<usize, Rc<DocumentEvaluation>>,
    replays: BTreeMap<(usize, Bindings), Rc<DocumentEvaluation>>,
    views: BTreeMap<(usize, Bindings, u8), Rc<DocumentEvaluation>>,
    #[cfg(test)]
    counts: Counts,
}

#[cfg(test)]
#[derive(Default, Debug)]
struct Counts {
    base: usize,
    replay: usize,
    display: usize,
}

impl Runtime {
    pub fn new(index: Index, resolver: HostResolver, config: Option<toml::Value>) -> Result<Self> {
        let mut variants = BTreeMap::new();
        if let Some(config) = config {
            let table = config.as_table().context("variants must be a table")?;
            for (variant, value) in table {
                ensure!(request::identifier(variant), "invalid variant name");
                let fields = value.as_table().context("each variant must be a table")?;
                let mut overrides = BTreeMap::new();
                for (name, value) in fields {
                    let number = match value {
                        toml::Value::Integer(n) => *n as f64,
                        toml::Value::Float(n) => *n,
                        _ => bail!("variant {variant} requires numeric overrides"),
                    };
                    ensure!(
                        number.is_finite(),
                        "variant {variant} requires finite overrides"
                    );
                    overrides.insert(name.clone(), number);
                }
                variants.insert(variant.clone(), overrides);
            }
        }
        Ok(Self {
            index,
            resolver,
            variants,
            bases: BTreeMap::new(),
            replays: BTreeMap::new(),
            views: BTreeMap::new(),
            #[cfg(test)]
            counts: Counts::default(),
        })
    }

    fn view(
        &mut self,
        scope: &Path,
        id: &str,
        variant: Option<&str>,
        precision: u8,
    ) -> Result<(Rc<DocumentEvaluation>, usize)> {
        let key = self.index.lookup(scope, id)?;
        let definition = self.index.definition(key);
        let overrides = match variant {
            Some(name) => Some(
                self.variants
                    .get(name)
                    .with_context(|| format!("unknown variant {name}"))?,
            ),
            None => None,
        };
        if !self.bases.contains_key(&key) {
            #[cfg(test)]
            {
                self.counts.base += 1;
            }
            let run = if definition.document.data_request().is_some() {
                definition.document.evaluate(&mut self.resolver, &[])
            } else {
                definition.document.evaluate_generated(&[])
            }
            .map_err(|e| index::document_error(e, None))
            .with_context(|| format!("evaluate definition {}", definition.origin))?;
            self.bases.insert(key, Rc::new(run));
        }
        let base = &self.bases[&key];
        let mut effective: BTreeMap<String, u64> = base
            .parameters()
            .iter()
            .map(|(n, v)| (n.clone(), v.to_bits()))
            .collect();
        if let Some(overrides) = overrides {
            for (name, value) in overrides {
                let binding = effective
                    .get_mut(name)
                    .with_context(|| {
                        format!(
                            "unknown parameter {name} for variant {}",
                            variant.unwrap_or_default()
                        )
                    })
                    .with_context(|| format!("definition {}", definition.origin))?;
                *binding = value.to_bits();
            }
        }
        let bindings: Bindings = effective.into_iter().collect();
        let base_bindings: Bindings = base
            .parameters()
            .iter()
            .map(|(n, v)| (n.clone(), v.to_bits()))
            .collect::<BTreeMap<_, _>>()
            .into_iter()
            .collect();
        let view_key = (key, bindings.clone(), precision);
        if let Some(view) = self.views.get(&view_key) {
            return Ok((Rc::clone(view), key));
        }
        let run = if bindings == base_bindings {
            Rc::clone(base)
        } else if let Some(replay) = self.replays.get(&(key, bindings.clone())) {
            Rc::clone(replay)
        } else {
            let changes: Vec<_> = bindings
                .iter()
                .map(|(n, bits)| (n.as_str(), f64::from_bits(*bits)))
                .collect();
            #[cfg(test)]
            {
                self.counts.replay += 1;
            }
            let replay = base
                .replay(&changes)
                .map_err(|e| index::document_error(e, None))
                .with_context(|| format!("replay definition {}", definition.origin))?;
            let replay = Rc::new(replay);
            self.replays.insert((key, bindings), Rc::clone(&replay));
            replay
        };
        let settings = DisplaySettings::new(precision)?;
        #[cfg(test)]
        {
            self.counts.display += 1;
        }
        let view = Rc::new(run.with_display_settings(settings));
        self.views.insert(view_key, Rc::clone(&view));
        Ok((view, key))
    }

    pub fn equation(
        &mut self,
        scope: &Path,
        id: &str,
        expression: &str,
        variant: Option<&str>,
    ) -> Result<String> {
        let (run, key) = self.view(scope, id, variant, 2)?;
        let math = run.publication().equation(expression).with_context(|| {
            format!(
                "definition {} expression {expression:?}",
                self.index.definition(key).origin
            )
        })?;
        let label = index::escape(&format!("Equation: {expression}"));
        Ok(format!(
            "\n<div class=\"mathscribe-equation\" role=\"region\" aria-label=\"{label}\" tabindex=\"0\" style=\"max-width:100%;overflow-x:auto;padding:0.5em 0\">\n{}\n</div>\n",
            math.mathml()
        ))
    }

    pub fn inline(&mut self, scope: &Path, request: &Request) -> Result<String> {
        let reference = request.reference()?;
        let (run, key) = self.view(
            scope,
            &request.document,
            request.variant.as_deref(),
            request.precision,
        )?;
        let cell = run
            .publication()
            .resolve(reference)
            .map_err(|error| {
                if matches!(error, PublicationError::NoMatch(_)) {
                    anyhow::anyhow!("{error}; use a selection display to explain an absent match")
                } else {
                    anyhow::Error::new(error)
                }
            })
            .with_context(|| format!("definition {}", self.index.definition(key).origin))?;
        render_cell(&cell)
    }
}

fn render_cell(cell: &PublishedCell) -> Result<String> {
    let mut text = cell.text().to_owned();
    if let Some(unit) = cell.unit() {
        text.push(' ');
        text.push_str(unit);
    }
    // Numeric references prevent Markdown syntax from interpreting authored
    // scalar text. HTML decodes them once in the final text node.
    let mut escaped = String::from("<span class=\"mathscribe-value\">");
    for c in text.chars() {
        ensure!(
            matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}'),
            "value contains a character forbidden in XML"
        );
        if c.is_ascii_punctuation() || c.is_ascii_control() {
            use std::fmt::Write;
            write!(&mut escaped, "&#{};", u32::from(c))?;
        } else {
            escaped.push(c);
        }
    }
    escaped.push_str("</span>");
    Ok(escaped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn production_boundaries_share_only_equivalent_captures() -> Result<()> {
        let root = std::env::temp_dir().join(format!("mathscribe-runtime-{}", std::process::id()));
        fs::create_dir(&root)?;
        let root = root.canonicalize()?;
        let result = (|| -> Result<()> {
            let page = include_str!("../examples/between-the-harmonics/src/part1/definition.md");
            let body = page
                .split("```mathscribe,define\n")
                .nth(1)
                .unwrap()
                .split("```")
                .next()
                .unwrap()
                .replace("data/c2.json", "../../data/c2.json")
                .replace("threshold = 100", "threshold = 100\nalpha = 1");
            fs::create_dir(root.join("data"))?;
            fs::write(
                root.join("data/c2.json"),
                include_bytes!("../examples/between-the-harmonics/src/part1/data/c2.json"),
            )?;
            for (scope, formula) in [("a", "1200 *"), ("b", "1100 *")] {
                fs::create_dir_all(root.join(scope).join("maths"))?;
                let doc = if scope == "a" {
                    body.clone()
                } else {
                    body.replace("1200 *", formula)
                };
                fs::write(root.join(scope).join("maths/h.toml"), doc)?;
            }
            let mut index = Index::discover(&root, "maths")?;
            index.validate()?;
            let config: toml::Value = toml::from_str(
                "[narrow]\nthreshold=90\n[equivalent]\nthreshold=90\n[base]\nthreshold=100\nalpha=1\n",
            )?;
            let mut runtime = Runtime::new(index, HostResolver::new(root.clone()), Some(config))?;
            let mut identities = Vec::new();
            for (scope, body) in [
                ("a", "harmonics::first-below coordinate"),
                ("a", "harmonics::first-below coordinate variant=narrow"),
                ("a", "harmonics::first-below coordinate variant=equivalent"),
                ("a", "harmonics::first-below coordinate variant=base"),
                ("a", "harmonics::first-below coordinate precision=6"),
                ("b", "harmonics::first-below coordinate"),
                ("b", "harmonics::first-below coordinate variant=narrow"),
            ] {
                let request = Request::parse(body)?;
                let (view, _) = runtime.view(
                    Path::new(scope),
                    &request.document,
                    request.variant.as_deref(),
                    request.precision,
                )?;
                identities.push(view.provenance().identity().to_owned());
                let rendered = runtime.inline(Path::new(scope), &request)?;
                if scope == "a" {
                    let expected = if body.contains("narrow") || body.contains("equivalent") {
                        "19"
                    } else {
                        "17"
                    };
                    assert!(rendered.contains(expected), "{rendered}");
                }
            }
            assert_eq!(identities[0], identities[3]);
            assert_eq!(identities[1], identities[2]);
            assert_ne!(identities[0], identities[4]);
            assert_ne!(identities[0], identities[5]);
            assert_eq!(runtime.counts.base, 2);
            assert_eq!(runtime.counts.replay, 2);
            assert_eq!(runtime.counts.display, 5);
            assert_eq!(runtime.resolver.captures_read, 1);
            let (replay, _) = runtime.view(Path::new("a"), "harmonics", Some("narrow"), 2)?;
            let reference = mathscribe::ValueRef::SelectedColumn {
                selection: "first-below",
                column: "interval",
            };
            let replay_value = replay.publication().resolve(reference)?.value().clone();
            let source_digest = replay.provenance().source_sha256().to_owned();
            let input_digest = replay.provenance().input().sha256().to_owned();
            drop(runtime);
            let edited = body.replace("threshold = 100", "threshold = 90");
            fs::write(root.join("a/maths/h.toml"), edited)?;
            let mut index = Index::discover(&root, "maths")?;
            index.validate()?;
            let mut fresh = Runtime::new(index, HostResolver::new(root.clone()), None)?;
            let (base, _) = fresh.view(Path::new("a"), "harmonics", None, 2)?;
            assert_ne!(source_digest, base.provenance().source_sha256());
            assert_eq!(input_digest, base.provenance().input().sha256());
            assert_eq!(
                &replay_value,
                base.publication().resolve(reference)?.value()
            );
            let invalid: toml::Value = toml::from_str(
                "[bad]
threshold = inf
",
            )?;
            let index = Index::discover(&root, "maths")?;
            assert!(Runtime::new(index, HostResolver::new(root.clone()), Some(invalid)).is_err());
            Ok(())
        })();
        fs::remove_dir_all(root)?;
        result
    }
}
