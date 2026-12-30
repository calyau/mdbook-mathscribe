use anyhow::{Context, Result, bail, ensure};
use mathscribe::{DataRequest, DataResolver, InputSource};
use std::{
    collections::HashMap,
    fmt, fs,
    io::Read,
    path::{Component, Path, PathBuf},
};

pub const TOML_LIMIT: u64 = 65_536;
const JSON_LIMIT: u64 = 1_048_576;

// Check containment before opening, and bound the read even if the file grows.
pub fn read_file(root: &Path, relative: &Path, limit: u64) -> Result<(PathBuf, Vec<u8>)> {
    let physical = root
        .join(relative)
        .canonicalize()
        .context("file is missing or cannot be resolved")?;
    ensure!(physical.starts_with(root), "file escapes permitted root");
    let metadata = fs::metadata(&physical).context("cannot inspect file")?;
    ensure!(metadata.is_file(), "expected a regular file");
    ensure!(metadata.len() <= limit, "file exceeds {limit} bytes");
    let mut bytes = Vec::new();
    fs::File::open(&physical)
        .context("cannot open file")?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .context("cannot read file")?;
    ensure!(bytes.len() as u64 <= limit, "file exceeds {limit} bytes");
    Ok((physical, bytes))
}

pub struct HostResolver {
    root: PathBuf,
    captures: HashMap<PathBuf, InputSource>,
    #[cfg(test)]
    pub captures_read: usize,
}

impl HostResolver {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            captures: HashMap::new(),
            #[cfg(test)]
            captures_read: 0,
        }
    }

    fn capture(&mut self, request: &DataRequest) -> Result<InputSource> {
        let reference = request.source_reference();
        ensure!(
            !reference.is_empty()
                && !reference.contains(['\\', ':', '\0'])
                && !Path::new(reference).is_absolute(),
            "data reference must be a local relative path"
        );
        let relative = normalize(request.resolved_path())?;
        let physical = self
            .root
            .join(&relative)
            .canonicalize()
            .context("data file is missing or cannot be resolved")?;
        ensure!(
            physical.starts_with(&self.root),
            "data file escapes permitted root"
        );
        if let Some(input) = self.captures.get(&physical) {
            return Ok(input.clone());
        }
        #[cfg(test)]
        {
            self.captures_read += 1;
        }
        let (physical, bytes) = read_file(&self.root, &relative, JSON_LIMIT)?;
        let logical = physical
            .strip_prefix(&self.root)
            .context("data file escapes permitted root")?;
        let id = logical.to_str().context("data path must be UTF-8")?;
        let input = InputSource::new(id, "unversioned", "json", &bytes)
            .context("invalid input identity")?;
        self.captures.insert(physical, input.clone());
        Ok(input)
    }
}

// Resolve parent components without requiring intermediate directories to exist
// in a mirrored private root. Canonical containment is checked after this step.
fn normalize(path: &Path) -> Result<PathBuf> {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => result.push(part),
            Component::CurDir => {}
            Component::ParentDir if result.pop() => {}
            _ => bail!("data reference escapes permitted root"),
        }
    }
    ensure!(
        !result.as_os_str().is_empty(),
        "data reference must name a file"
    );
    Ok(result)
}

#[derive(Debug)]
pub struct ResolveError(String);
impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ResolveError {}

impl DataResolver for HostResolver {
    type Error = ResolveError;
    fn resolve(&mut self, request: &DataRequest) -> Result<InputSource, Self::Error> {
        self.capture(request)
            .map_err(|e| ResolveError(format!("{e:#}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_resolver_preserves_c2_identity_and_bytes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/between-the-harmonics/src")
            .canonicalize()
            .unwrap();
        let text = include_str!("../examples/between-the-harmonics/src/part1/definition.md");
        let body = text
            .split("```mathscribe,define\n")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap()
            .replace("data/c2.json", "../data/c2.json");
        let doc = mathscribe::Document::parse("part1/maths/harmonics.toml", &body).unwrap();
        let mut resolver = HostResolver::new(root.clone());
        let input = resolver.resolve(doc.data_request().unwrap()).unwrap();
        assert_eq!(input.identity().id(), "part1/data/c2.json");
        assert_eq!(input.identity().version(), "unversioned");
        assert_eq!(input.identity().schema(), "json");
        assert_eq!(
            input.identity().sha256(),
            "b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5"
        );
        assert_eq!(
            input.bytes(),
            include_bytes!("../examples/between-the-harmonics/src/part1/data/c2.json")
        );
    }
}
