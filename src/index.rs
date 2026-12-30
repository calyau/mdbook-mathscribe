use crate::{
    data::{HostResolver, TOML_LIMIT, read_file},
    markdown,
};
use anyhow::{Context, Result, bail, ensure};
use mathscribe::{Document, DocumentError};
use std::{
    fmt, fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
struct Origin {
    path: PathBuf,
    line: usize,
    column: usize,
}
impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.path.display(), self.line, self.column)
    }
}

struct Definition {
    scope: PathBuf,
    origin: Origin,
    document: Document,
}

pub struct Index {
    definitions: Vec<Definition>,
}

impl Index {
    pub fn discover(root: &Path, directory: &str) -> Result<Self> {
        let mut paths = Vec::new();
        discover(root, Path::new(""), directory, &mut paths)?;
        paths.sort();
        let mut index = Self {
            definitions: Vec::new(),
        };
        for path in paths {
            let (physical, bytes) = read_file(root, &path, TOML_LIMIT)
                .with_context(|| format!("definition {}", path.display()))?;
            ensure!(
                physical == root.join(&path),
                "definition symlink aliases are unsupported: {}",
                path.display()
            );
            let text = std::str::from_utf8(&bytes).context("definition must be UTF-8")?;
            let scope = path
                .parent()
                .and_then(Path::parent)
                .unwrap_or_else(|| Path::new(""))
                .to_owned();
            index.add(scope, path.clone(), (1, 1), (1, 1), text)?;
        }
        Ok(index)
    }

    pub fn add_embedded(
        &mut self,
        path: &Path,
        chapter: &str,
        range_start: usize,
        body_start: usize,
        body: &str,
    ) -> Result<()> {
        let scope = path.parent().unwrap_or_else(|| Path::new("")).to_owned();
        self.add(
            scope,
            path.to_owned(),
            markdown::position(chapter, range_start),
            markdown::position(chapter, body_start),
            body,
        )
    }

    fn add(
        &mut self,
        scope: PathBuf,
        path: PathBuf,
        start: (usize, usize),
        body_start: (usize, usize),
        body: &str,
    ) -> Result<()> {
        let origin = Origin {
            path: path.clone(),
            line: start.0,
            column: start.1,
        };
        if let Some(existing) = self.definitions.iter().find(|d| {
            d.origin.path == path && d.origin.line == start.0 && d.origin.column == start.1
        }) {
            ensure!(
                existing.document.source() == body,
                "inconsistent content for definition {origin}"
            );
            return Ok(());
        }
        let document = Document::parse(&path, body)
            .map_err(|error| document_error(error, Some((body, body_start))))
            .with_context(|| format!("definition {origin}"))?;
        self.definitions.push(Definition {
            scope,
            origin,
            document,
        });
        Ok(())
    }

    // Check the complete set in source order, independent of chapter order.
    pub fn validate(&mut self) -> Result<()> {
        self.definitions.sort_by(|a, b| {
            (&a.origin.path, a.origin.line, a.origin.column).cmp(&(
                &b.origin.path,
                b.origin.line,
                b.origin.column,
            ))
        });
        for (i, current) in self.definitions.iter().enumerate() {
            for prior in &self.definitions[..i] {
                if prior.document.id() == current.document.id()
                    && (current.scope.starts_with(&prior.scope)
                        || prior.scope.starts_with(&current.scope))
                {
                    let affected = if current.scope.starts_with(&prior.scope) {
                        &current.scope
                    } else {
                        &prior.scope
                    };
                    bail!(
                        "duplicate calculation {} in {} and {} (conflicting scope {})",
                        current.document.id(),
                        prior.origin,
                        current.origin,
                        scope_label(affected)
                    );
                }
            }
        }
        Ok(())
    }

    pub fn render(
        &self,
        scope: &Path,
        calculation: &str,
        expression: &str,
        resolver: &mut HostResolver,
    ) -> Result<String> {
        let visible: Vec<_> = self
            .definitions
            .iter()
            .filter(|d| scope.starts_with(&d.scope))
            .collect();
        let Some(definition) = visible.iter().find(|d| d.document.id() == calculation) else {
            let ids: Vec<_> = visible
                .iter()
                .map(|d| format!("{} ({})", d.document.id(), d.origin))
                .collect();
            bail!(
                "unknown calculation {calculation:?}; visible calculations: {}",
                ids.join(", ")
            );
        };
        let run = if definition.document.data_request().is_some() {
            definition.document.evaluate(resolver, &[])
        } else {
            definition.document.evaluate_generated(&[])
        }
        .map_err(|error| document_error(error, None))
        .with_context(|| format!("evaluate definition {}", definition.origin))?;
        let math = run.publication().equation(expression).with_context(|| {
            format!("definition {} expression {expression:?}", definition.origin)
        })?;
        let label = escape(&format!("Equation: {expression}"));
        Ok(format!(
            "\n<div class=\"mathscribe-equation\" role=\"region\" aria-label=\"{label}\" tabindex=\"0\" style=\"max-width:100%;overflow-x:auto;padding:0.5em 0\">\n{}\n</div>\n",
            math.mathml()
        ))
    }
}

fn scope_label(path: &Path) -> String {
    if path.as_os_str().is_empty() {
        "/".into()
    } else {
        path.display().to_string()
    }
}

// Resolve errors include the author's raw reference in their Display. The
// resolver's own error describes the policy failure without echoing that value.
fn document_error(error: DocumentError, mapping: Option<(&str, (usize, usize))>) -> anyhow::Error {
    match error {
        DocumentError::Resolve { error, .. } => anyhow::anyhow!("data resolution failed: {error}"),
        DocumentError::Expression { name, span, error } => {
            if let Some((body, (line, column))) = mapping
                && span.start <= body.len()
                && body.is_char_boundary(span.start)
            {
                let (l, c) = markdown::position(body, span.start);
                let c = if l == 1 { column + c - 1 } else { c };
                return anyhow::anyhow!(
                    "{name} at {}:{c}, TOML literal bytes {span:?}: {error}",
                    line + l - 1
                );
            }
            anyhow::anyhow!("{name}, TOML literal bytes {span:?}: {error}")
        }
        DocumentError::Evaluation {
            name,
            coordinate,
            error,
        } => anyhow::anyhow!("expression {name}, coordinate {coordinate}: {error}"),
        DocumentError::Schema(message) => {
            // TOML's Display includes source excerpts. Its message carries the
            // parser cause without the excerpt. Reparse only for diagnostics.
            if let Some((body, (line, column))) = mapping
                && let Err(error) = toml::from_str::<toml::Value>(body)
            {
                let location = error
                    .span()
                    .filter(|span| body.is_char_boundary(span.start))
                    .map(|span| {
                        let (l, c) = markdown::position(body, span.start);
                        (line + l - 1, if l == 1 { column + c - 1 } else { c })
                    });
                return match location {
                    Some((l, c)) => anyhow::anyhow!("invalid TOML at {l}:{c}: {}", error.message()),
                    None => anyhow::anyhow!("invalid TOML: {}", error.message()),
                };
            }
            anyhow::anyhow!(
                "invalid document: {}",
                message.lines().next().unwrap_or("invalid TOML")
            )
        }
        other => anyhow::anyhow!("{other}"),
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn discover(root: &Path, relative: &Path, directory: &str, paths: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(root.join(relative)).context("cannot read source directory")?;
    let mut entries = entries
        .collect::<std::io::Result<Vec<_>>>()
        .context("cannot enumerate source directory")?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = relative.join(entry.file_name());
        let kind = entry.file_type().context("cannot inspect source entry")?;
        if kind.is_symlink() && entry.file_name() == directory {
            let physical = entry
                .path()
                .canonicalize()
                .context("cannot resolve definitions directory")?;
            ensure!(
                physical.starts_with(root),
                "definitions directory escapes source root: {}",
                path.display()
            );
            bail!(
                "definition directory symlink aliases are unsupported: {}",
                path.display()
            );
        }
        if kind.is_dir() {
            if entry.file_name() == directory {
                for child in
                    fs::read_dir(entry.path()).context("cannot read definitions directory")?
                {
                    let child = child.context("cannot enumerate definitions")?;
                    if child.path().extension().is_some_and(|e| e == "toml") {
                        paths.push(path.join(child.file_name()));
                    }
                }
            }
            discover(root, &path, directory, paths)?;
        }
    }
    Ok(())
}
