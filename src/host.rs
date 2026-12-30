use crate::{data::read_file, prepared::safe_relative};
use anyhow::{Context, Result, bail, ensure};
use mdbook_driver::{
    builtin_preprocessors::{IndexPreprocessor, LinkPreprocessor},
    config::Config,
};
use mdbook_preprocessor::{
    Preprocessor, PreprocessorContext,
    book::{Book, BookItem, Chapter},
};
use mdbook_summary::{Link, SummaryItem, parse_summary};
use regex::Regex;
use serde::Deserialize;
use std::{path::Path, sync::LazyLock};
use topological_sort::TopologicalSort;

const TEXT_LIMIT: u64 = 4 * 1024 * 1024;

#[derive(Deserialize)]
struct PreprocessorConfig {
    #[serde(rename = "command")]
    _command: Option<String>,
    #[serde(default, rename = "optional")]
    _optional: bool,
    #[serde(default)]
    before: Vec<String>,
    #[serde(default)]
    after: Vec<String>,
}

pub(crate) struct Host {
    pub ctx: PreprocessorContext,
    pub book: Book,
    pub variants: Option<crate::runtime::VariantConfig>,
}

impl Host {
    pub fn load() -> Result<Self> {
        let root = std::env::current_dir()?.canonicalize()?;
        let (_, config) = read_file(&root, Path::new("book.toml"), TEXT_LIMIT)
            .context("cannot read book.toml")?;
        let config = std::str::from_utf8(&config).context("book.toml must be UTF-8")?;
        let mut config: Config = config
            .parse()
            .map_err(|_| anyhow::anyhow!("invalid book.toml"))?;
        let variants = native_variants(&config)?;
        config
            .update_from_env()
            .map_err(|_| anyhow::anyhow!("invalid mdBook environment configuration"))?;
        ensure!(
            safe_relative(&config.book.src),
            "book.src must be a safe relative path"
        );
        let source = root
            .join(&config.book.src)
            .canonicalize()
            .context("cannot resolve book source")?;
        ensure!(
            source.starts_with(&root) && source.is_dir(),
            "source escapes book root or is not a directory"
        );
        let (_, summary) = read_file(&source, Path::new("SUMMARY.md"), TEXT_LIMIT)
            .context("cannot read SUMMARY.md")?;
        let summary = std::str::from_utf8(&summary).context("SUMMARY.md must be UTF-8")?;
        let summary = parse_summary(summary).context("invalid SUMMARY.md")?;
        let items = summary
            .prefix_chapters
            .iter()
            .chain(&summary.numbered_chapters)
            .chain(&summary.suffix_chapters)
            .map(|item| load_item(item, &source, &[]))
            .collect::<Result<Vec<_>>>()?;
        let mut book = Book::new_with_items(items);
        let ctx = PreprocessorContext::new(root, config, "html".into());
        for name in preceding(&ctx.config)? {
            match name.as_str() {
                "index" => book = IndexPreprocessor::new().run(&ctx, book)?,
                "links" => {
                    guard_items(&book.items)?;
                    book = LinkPreprocessor::new().run(&ctx, book)?;
                }
                _ => bail!(
                    "unsupported earlier preprocessor {name:?}; its source changes cannot be reproduced safely"
                ),
            }
        }
        Ok(Self {
            ctx,
            book,
            variants,
        })
    }
}

fn load_item(item: &SummaryItem, root: &Path, parents: &[String]) -> Result<BookItem> {
    Ok(match item {
        SummaryItem::Separator => BookItem::Separator,
        SummaryItem::PartTitle(title) => BookItem::PartTitle(title.clone()),
        SummaryItem::Link(link) => BookItem::Chapter(load_chapter(link, root, parents)?),
        _ => bail!("unsupported SUMMARY.md item"),
    })
}

fn load_chapter(link: &Link, root: &Path, parents: &[String]) -> Result<Chapter> {
    let mut chapter = if let Some(path) = &link.location {
        // Match the host's join/strip-prefix path representation before
        // applying the plugin's own source_path contract.
        let joined = root.join(path);
        let path = joined
            .strip_prefix(root)
            .context("unsafe chapter source path")?
            .to_owned();
        ensure!(safe_relative(&path), "unsafe chapter source path");
        let (_, bytes) = read_file(root, &path, TEXT_LIMIT)
            .with_context(|| format!("cannot read chapter {}", path.display()))?;
        let content = std::str::from_utf8(&bytes).context("chapter must be UTF-8")?;
        let content = content
            .strip_prefix('\u{feff}')
            .unwrap_or(content)
            .to_owned();
        Chapter::new(&link.name, content, path, parents.to_vec())
    } else {
        Chapter::new_draft(&link.name, parents.to_vec())
    };
    chapter.number = link.number.clone();
    let mut next = parents.to_vec();
    next.push(link.name.clone());
    chapter.sub_items = link
        .nested_items
        .iter()
        .map(|item| load_item(item, root, &next))
        .collect::<Result<_>>()?;
    Ok(chapter)
}

// Match mdBook 0.5.4's lexical topological levels and renderer rules. No
// external supports probes or commands are run.
fn preceding(config: &Config) -> Result<Vec<String>> {
    let table: std::collections::BTreeMap<String, PreprocessorConfig> = config
        .preprocessors()
        .map_err(|_| anyhow::anyhow!("invalid preprocessor configuration"))?;
    let defaults = config.build.use_default_preprocessors;
    let mut sort = TopologicalSort::<String>::new();
    if defaults {
        for name in ["links", "index"] {
            sort.insert(name);
        }
    }
    for name in table.keys() {
        sort.insert(name.clone());
    }
    let exists =
        |name: &str| table.contains_key(name) || (defaults && matches!(name, "index" | "links"));
    for (name, cfg) in &table {
        for after in &cfg.before {
            if exists(after) {
                sort.add_dependency(name.clone(), after.clone());
            }
        }
        for before in &cfg.after {
            if exists(before) {
                sort.add_dependency(before.clone(), name.clone());
            }
        }
    }
    let mut ordered = Vec::new();
    loop {
        let mut level = sort.pop_all();
        if level.is_empty() {
            break;
        }
        level.sort();
        ordered.extend(level);
    }
    ensure!(sort.is_empty(), "cyclic preprocessor dependencies");
    ensure!(
        table.contains_key("mathscribe"),
        "mathscribe must be configured"
    );
    let enabled = |name: &str| -> Result<bool> {
        if defaults && matches!(name, "index" | "links") {
            return Ok(true);
        }
        let key = format!("preprocessor.{name}.renderers");
        let renderers: Option<Vec<String>> = config
            .get(&key)
            .map_err(|_| anyhow::anyhow!("invalid renderer configuration for {name}"))?;
        Ok(renderers.is_none_or(|r| r.iter().any(|x| x == "html")))
    };
    ensure!(enabled("mathscribe")?, "mathscribe is not enabled for html");
    let mut result = Vec::new();
    for name in ordered {
        if name == "mathscribe" {
            return Ok(result);
        }
        if enabled(&name)? {
            result.push(name);
        }
    }
    bail!("mathscribe missing from preprocessor order")
}

// This is the exact escaped-first pattern used by mdBook's links processor.
// It scans whole source, including code fences. Unknown helpers are consumed
// by the same regex so their captures cannot expose overlapping matches.
fn guard_items(items: &[BookItem]) -> Result<()> {
    static LINK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?x) \\\{\{\#.*\}\} | \{\{\s* \#([a-zA-Z0-9_]+) \s+ ([^}]+) \}\}")
            .expect("constant mdBook link pattern")
    });
    for item in items {
        if let BookItem::Chapter(ch) = item {
            if ch.path.is_some() {
                for capture in LINK.captures_iter(&ch.content) {
                    if let (Some(kind), Some(target)) = (capture.get(1), capture.get(2))
                        && matches!(
                            kind.as_str(),
                            "include" | "rustdoc_include" | "playground" | "playpen"
                        )
                        && target.as_str().split_whitespace().next().is_some()
                    {
                        let path = ch
                            .source_path
                            .as_deref()
                            .unwrap_or_else(|| Path::new("(draft)"));
                        bail!(
                            "{}: unsupported links helper {} in source context; remove it or place mathscribe before links",
                            path.display(),
                            kind.as_str()
                        );
                    }
                }
            }
            guard_items(&ch.sub_items)?;
        }
    }
    Ok(())
}

// The binary and mdBook can have different serde_json feature sets. In
// particular arbitrary_precision can turn a numeric environment override
// into a private Number table during Config::update_from_env. Project the
// native parsed TOML and relevant environment tokens before that conversion.
// An authored table remains a table, including marker-shaped tables.
fn native_variants(config: &Config) -> Result<Option<crate::runtime::VariantConfig>> {
    let mathscribe: Option<toml::Value> = config
        .get("preprocessor.mathscribe")
        .map_err(|_| anyhow::anyhow!("invalid Mathscribe configuration"))?;
    let mut value = toml::Value::Table(Default::default());
    if let Some(mathscribe) = mathscribe {
        insert_value(&mut value, "preprocessor.mathscribe", mathscribe);
    }
    const TARGET: &str = "preprocessor.mathscribe.variants";
    for (key, text) in std::env::vars() {
        let Some(key) = key.strip_prefix("MDBOOK_") else {
            continue;
        };
        let key = key.to_lowercase().replace("__", ".").replace('_', "-");
        if key != TARGET
            && !TARGET.starts_with(&format!("{key}."))
            && !key.starts_with(&format!("{TARGET}."))
        {
            continue;
        }
        let projected = match serde_json::from_str::<Box<serde_json::value::RawValue>>(&text) {
            Ok(raw) => json_toml(raw.get())?,
            Err(_) => toml::Value::String(text),
        };
        insert_value(&mut value, &key, projected);
    }
    let mut current = &value;
    for segment in TARGET.split('.') {
        let Some(next) = current.get(segment) else {
            return Ok(None);
        };
        current = next;
    }
    current.clone().try_into().map(Some).map_err(|_| {
        anyhow::anyhow!("invalid Mathscribe configuration: variants require numeric overrides")
    })
}

fn insert_value(root: &mut toml::Value, key: &str, value: toml::Value) {
    if !root.is_table() {
        *root = toml::Value::Table(Default::default());
    }
    let Some(table) = root.as_table_mut() else {
        return;
    };
    if let Some((head, tail)) = key.split_once('.') {
        let next = table
            .entry(head)
            .or_insert_with(|| toml::Value::Table(Default::default()));
        insert_value(next, tail, value);
    } else {
        table.insert(key.into(), value);
    }
}

fn json_toml(raw: &str) -> Result<toml::Value> {
    let raw = raw.trim();
    match raw.as_bytes().first() {
        Some(b'{') => {
            let entries: std::collections::BTreeMap<String, Box<serde_json::value::RawValue>> =
                serde_json::from_str(raw).context("invalid environment table")?;
            let mut table = toml::map::Map::new();
            for (key, value) in entries {
                table.insert(key, json_toml(value.get())?);
            }
            Ok(toml::Value::Table(table))
        }
        Some(b'[') => {
            let entries: Vec<Box<serde_json::value::RawValue>> = serde_json::from_str(raw)?;
            Ok(toml::Value::Array(
                entries
                    .iter()
                    .map(|v| json_toml(v.get()))
                    .collect::<Result<_>>()?,
            ))
        }
        Some(b'"') => Ok(toml::Value::String(serde_json::from_str(raw)?)),
        Some(b't' | b'f') => Ok(toml::Value::Boolean(serde_json::from_str(raw)?)),
        Some(b'-' | b'0'..=b'9') => {
            if let Ok(integer) = raw.parse::<i64>() {
                Ok(toml::Value::Integer(integer))
            } else {
                Ok(toml::Value::Float(
                    raw.parse().context("invalid environment number")?,
                ))
            }
        }
        _ => bail!("environment value cannot be represented in TOML"),
    }
}
