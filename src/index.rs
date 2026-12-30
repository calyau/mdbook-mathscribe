use anyhow::{Context, Result, bail, ensure};
use mathscribe::Document;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

struct Definition {
    scope: PathBuf,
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
        let mut definitions: Vec<Definition> = Vec::new();
        for path in paths {
            let physical = root
                .join(&path)
                .canonicalize()
                .context("cannot resolve definition")?;
            ensure!(
                physical.starts_with(root),
                "definition escapes source root: {}",
                path.display()
            );
            let metadata = fs::metadata(&physical).context("cannot inspect definition")?;
            ensure!(
                metadata.is_file(),
                "definition is not a regular file: {}",
                path.display()
            );
            ensure!(
                metadata.len() <= 65_536,
                "definition exceeds 65536 bytes: {}",
                path.display()
            );
            let file = fs::File::open(&physical).context("cannot open definition")?;
            let mut bytes = Vec::new();
            file.take(65_537)
                .read_to_end(&mut bytes)
                .context("cannot read definition")?;
            ensure!(
                bytes.len() <= 65_536,
                "definition exceeds 65536 bytes: {}",
                path.display()
            );
            let text = std::str::from_utf8(&bytes).context("definition must be UTF-8")?;
            let document = Document::parse(&path, text)
                .map_err(|e| {
                    anyhow::anyhow!(
                        "{}",
                        e.to_string().lines().next().unwrap_or("invalid document")
                    )
                })
                .with_context(|| format!("definition {}", path.display()))?;
            let scope = path
                .parent()
                .and_then(Path::parent)
                .unwrap_or_else(|| Path::new(""))
                .to_owned();
            for prior in &definitions {
                if prior.document.id() == document.id()
                    && (scope.starts_with(&prior.scope) || prior.scope.starts_with(&scope))
                {
                    bail!(
                        "duplicate calculation {} in {} and {}",
                        document.id(),
                        prior.document.location().display(),
                        path.display()
                    );
                }
            }
            definitions.push(Definition { scope, document });
        }
        Ok(Self { definitions })
    }

    pub fn render(&self, scope: &Path, calculation: &str, expression: &str) -> Result<String> {
        let visible: Vec<_> = self
            .definitions
            .iter()
            .filter(|d| scope.starts_with(&d.scope))
            .collect();
        let Some(definition) = visible.iter().find(|d| d.document.id() == calculation) else {
            let mut ids: Vec<_> = visible.iter().map(|d| d.document.id()).collect();
            ids.sort_unstable();
            bail!(
                "unknown calculation {calculation:?}; visible calculations: {}",
                ids.join(", ")
            );
        };
        let location = definition.document.location();
        ensure!(
            definition.document.data_request().is_none(),
            "definition {}: external data is not supported yet",
            location.display()
        );
        let run = definition
            .document
            .evaluate_generated(&[])
            .with_context(|| format!("evaluate {}", location.display()))?;
        let math = run.publication().equation(expression).with_context(|| {
            format!(
                "definition {} expression {expression:?}",
                location.display()
            )
        })?;
        let label = escape(&format!("Equation: {expression}"));
        Ok(format!(
            "\n<div class=\"mathscribe-equation\" role=\"region\" aria-label=\"{label}\" tabindex=\"0\" style=\"max-width:100%;overflow-x:auto;padding:0.5em 0\">\n{}\n</div>\n",
            math.mathml()
        ))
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
        if kind.is_dir() {
            if entry.file_name() == directory {
                let children =
                    fs::read_dir(entry.path()).context("cannot read definitions directory")?;
                for child in children {
                    let child = child.context("cannot enumerate definitions")?;
                    if child.path().extension().is_some_and(|e| e == "toml") {
                        paths.push(path.join(child.file_name()));
                    }
                }
            }
            discover(root, &path, directory, paths)?;
        } else if kind.is_symlink() && entry.file_name() == directory {
            let physical = entry
                .path()
                .canonicalize()
                .context("cannot resolve definitions directory")?;
            ensure!(
                physical.starts_with(root),
                "definitions directory escapes source root: {}",
                path.display()
            );
            ensure!(
                physical.is_dir(),
                "definitions directory is not a directory: {}",
                path.display()
            );
            let children = fs::read_dir(physical).context("cannot read definitions directory")?;
            for child in children {
                let child = child.context("cannot enumerate definitions")?;
                if child.path().extension().is_some_and(|e| e == "toml") {
                    paths.push(path.join(child.file_name()));
                }
            }
        }
    }
    Ok(())
}
