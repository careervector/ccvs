//! CareerVector style library: the style catalogue, contracts, Typst templates and
//! style assets that used to live in `ccvl`.
//!
//! The data files keep their repository layout (`outputs/<document>/<style>/...` and
//! `.agent/typst/`). Text files are embedded in the crate ([`file`]); binary assets
//! (PDF, PNG, fonts) are not part of the published crate; in a repository checkout they are plain
//! files under [`STYLES_ROOT`].
//!
//! The boilerplate of a leaf directory (`typst/cv.typ`, `typst/cl.typ`, `strings.toml`,
//! `layout.toml`) is not kept in git: [`generate_leaves`] makes it from the substyle's path and the
//! style's shared parts, `build.rs` embeds the result, so [`file`] and [`files`] return it like any
//! other file.

use std::collections::BTreeSet;

use anyhow::{Context, Result};

mod contract;
pub use contract::validate_contract;

mod leaves;
pub use leaves::generate as generate_leaves;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded.rs"));
}

/// Directory holding the plain data files (valid when built from source).
pub const STYLES_ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Normalize a locale in `language-country` form.
pub fn normalize_locale(value: &str) -> Result<String> {
    use anyhow::ensure;
    let value = ctyp::correspondence::normalize_locale_id(value);
    let (language, country) = value
        .split_once('-')
        .context("locale must be language-country")?;
    ensure!(
        (2..=3).contains(&language.len())
            && country.len() == 2
            && language.bytes().all(|c| c.is_ascii_lowercase())
            && country.bytes().all(|c| c.is_ascii_lowercase()),
        "unsupported locale: {value}; expected language-country"
    );
    Ok(value)
}

/// Every embedded text file as `(repository-relative path, contents)`.
#[must_use]
pub fn files() -> &'static [(&'static str, &'static str)] {
    embedded::EMBEDDED
}

/// One embedded text file by repository-relative path.
#[must_use]
pub fn file(path: &str) -> Option<&'static str> {
    embedded::EMBEDDED
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, c)| *c)
}

/// A style: a directory under `outputs/` that carries a `contract.toml`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Style {
    /// Directory relative to the repository root, e.g. `outputs/cvl/cv/harvard`.
    pub dir: String,
    /// Document family, the path below `outputs/`, e.g. `cvl/cv` or `flyers`.
    pub document: String,
    /// Style name (last path component).
    pub name: String,
}

impl Style {
    /// The raw `contract.toml` of this style.
    #[must_use]
    pub fn contract_source(&self) -> Option<&'static str> {
        file(&format!("{}/contract.toml", self.dir))
    }

    /// The parsed and validated contract.
    pub fn contract(&self) -> Result<serde_json::Value> {
        let source = self
            .contract_source()
            .with_context(|| format!("{} has no contract.toml", self.dir))?;
        load_contract(source).with_context(|| format!("contract of {}", self.dir))
    }
}

/// Parse a contract TOML text and validate it.
pub fn load_contract(source: &str) -> Result<serde_json::Value> {
    let value: serde_json::Value = toml::from_str(source).context("contract is not valid TOML")?;
    validate_contract(&value)?;
    Ok(value)
}

/// The catalogue of every style, sorted.
#[must_use]
pub fn catalogue() -> Vec<Style> {
    let mut dirs = BTreeSet::new();
    for (path, _) in embedded::EMBEDDED {
        if let Some(dir) = path.strip_suffix("/contract.toml") {
            dirs.insert(dir);
        }
    }
    dirs.into_iter()
        .filter_map(|dir| {
            let rest = dir.strip_prefix("outputs/")?;
            let (document, name) = rest.rsplit_once('/')?;
            Some(Style {
                dir: dir.to_owned(),
                document: document.to_owned(),
                name: name.to_owned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_not_empty_and_every_contract_validates() {
        let styles = catalogue();
        assert!(styles.len() >= 8, "found {} styles", styles.len());
        for style in &styles {
            style
                .contract()
                .unwrap_or_else(|e| panic!("{}: {e:#}", style.dir));
        }
    }

    #[test]
    fn catalogue_lists_every_contract_on_disk() {
        fn walk(dir: &std::path::Path, out: &mut BTreeSet<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.file_name().is_some_and(|n| n == "contract.toml") {
                    let rel = path.parent().unwrap().strip_prefix(STYLES_ROOT).unwrap();
                    out.insert(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        let mut on_disk = BTreeSet::new();
        walk(
            &std::path::Path::new(STYLES_ROOT).join("outputs"),
            &mut on_disk,
        );
        let embedded: BTreeSet<String> = catalogue().into_iter().map(|s| s.dir).collect();
        assert_eq!(embedded, on_disk);
    }

    /// Every style that has a designed substyle declares the plain names a reader sees:
    /// `name` for the style and `substyle_names.<id>` for each designed substyle, never derived from prose.
    #[test]
    fn every_designed_substyle_has_a_declared_name() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.file_name().is_some_and(|n| n == "style.toml") {
                    out.push(path);
                }
            }
        }
        let mut files = Vec::new();
        walk(
            &std::path::Path::new(STYLES_ROOT).join("outputs"),
            &mut files,
        );
        let mut checked = 0;
        let blank = |v: Option<&toml::Value>| {
            v.and_then(toml::Value::as_str)
                .is_none_or(|s| s.trim().is_empty())
        };
        for path in files {
            let style: toml::Table = toml::from_str(&std::fs::read_to_string(&path).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let list = |key: &str| -> Vec<&str> {
                style
                    .get(key)
                    .and_then(toml::Value::as_array)
                    .map(|a| a.iter().filter_map(toml::Value::as_str).collect())
                    .unwrap_or_default()
            };
            let empty = list("empty_substyles");
            let designed: Vec<&str> = list("substyles")
                .into_iter()
                .filter(|s| !empty.contains(s))
                .collect();
            if style.get("empty").and_then(toml::Value::as_bool) == Some(true)
                || designed.is_empty()
            {
                continue;
            }
            assert!(!blank(style.get("name")), "{}: no `name`", path.display());
            let names = style.get("substyle_names").and_then(toml::Value::as_table);
            for substyle in designed {
                assert!(
                    !blank(names.and_then(|t| t.get(substyle))),
                    "{}: no `substyle_names.{substyle}`",
                    path.display()
                );
                checked += 1;
            }
        }
        assert!(checked >= 17, "only {checked} designed substyles found");
    }

    /// The Harvard entries are data: each locale's `wording.toml` holds the pages that
    /// `src/entries.typ` renders, and the page shapes of `contract.toml` hold for them.
    mod harvard_entries {
        use super::super::*;
        use std::collections::HashMap;

        const LOCALES: [&str; 2] = ["de", "en"];

        fn table(path: &str) -> toml::Table {
            toml::from_str(file(path).unwrap_or_else(|| panic!("{path} is not embedded")))
                .unwrap_or_else(|e| panic!("{path}: {e}"))
        }

        fn pages(locale: &str) -> Vec<toml::Value> {
            let wording = table(&format!(
                "outputs/cvl/cv/harvard/content/{locale}/ch/wording.toml"
            ));
            wording["cv"]["pages"]
                .as_array()
                .unwrap_or_else(|| panic!("{locale}: no cv.pages"))
                .clone()
        }

        fn items(page: &toml::Value) -> Vec<&toml::Table> {
            page["blocks"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|b| b["items"].as_array().unwrap())
                .map(|i| i.as_table().unwrap())
                .collect()
        }

        fn entries<'a>(page: &'a toml::Value, kind: &str) -> Vec<&'a toml::Table> {
            items(page)
                .into_iter()
                .filter(|i| i["kind"].as_str() == Some("entry") && i["type"].as_str() == Some(kind))
                .collect()
        }

        fn ids(page: &toml::Value, kind: &str) -> Vec<String> {
            entries(page, kind)
                .iter()
                .map(|e| e["id"].as_str().unwrap().to_owned())
                .collect()
        }

        /// Cluster's pages 2 to 4 are Harvard's continuation, so Cluster declares Harvard's
        /// layout contract and the frozen measurement budgets that go with it: the build then
        /// validates Cluster's pages like Harvard's.
        #[test]
        fn cluster_declares_harvards_layout_contract() {
            let harvard = table("outputs/cvl/cv/harvard/contract.toml");
            let cluster = table("outputs/cvl/cv/cluster/contract.toml");
            for key in [
                "layout_contract",
                "presets",
                "summary_lines",
                "summary_fill",
                "last_line_maximum",
            ] {
                assert_eq!(
                    cluster.get(key),
                    harvard.get(key),
                    "cluster contract `{key}` must equal Harvard's"
                );
                assert!(cluster.get(key).is_some(), "cluster has no `{key}`");
            }
        }

        #[test]
        fn pages_are_numbered_one_to_four() {
            for locale in LOCALES {
                let numbers: Vec<i64> = pages(locale)
                    .iter()
                    .map(|p| p["number"].as_integer().unwrap())
                    .collect();
                assert_eq!(numbers, [1, 2, 3, 4], "{locale}");
            }
        }

        #[test]
        fn page_shapes_match_the_harvard_contract() {
            let contract = table("outputs/cvl/cv/harvard/contract.toml");
            let layout = &contract["layout_contract"];
            for locale in LOCALES {
                let pages = pages(locale);
                let page_one = entries(&pages[0], "station").len();
                let bounds = &layout["page_1"]["entries"];
                let (min, max) = (
                    usize::try_from(bounds["minimum"].as_integer().unwrap()).unwrap(),
                    usize::try_from(bounds["maximum"].as_integer().unwrap()).unwrap(),
                );
                assert!(
                    (min..=max).contains(&page_one),
                    "{locale}: page 1 has {page_one}"
                );
                for (index, kind, key) in [(1, "station", "page_2"), (2, "project", "page_3")] {
                    let found = entries(&pages[index], kind);
                    assert_eq!(
                        i64::try_from(found.len()).unwrap(),
                        layout[key]["entries"].as_integer().unwrap(),
                        "{locale}: {key} entries"
                    );
                    for entry in found {
                        assert_eq!(
                            i64::try_from(entry["bullets"].as_array().unwrap().len()).unwrap(),
                            layout[key]["bullets_per_entry"].as_integer().unwrap(),
                            "{locale}: {}",
                            entry["id"]
                        );
                    }
                }
                let competencies = entries(&pages[3], "competency");
                let groups = &layout["page_4"];
                assert_eq!(
                    i64::try_from(competencies.len()).unwrap(),
                    groups["groups"].as_integer().unwrap()
                        * groups["entries_per_group"].as_integer().unwrap(),
                    "{locale}: page 4 entries"
                );
                for entry in competencies {
                    assert_eq!(
                        i64::try_from(entry["bullets"].as_array().unwrap().len()).unwrap(),
                        groups["bullets_per_entry"].as_integer().unwrap(),
                        "{locale}: {}",
                        entry["id"]
                    );
                }
            }
        }

        #[test]
        fn every_entry_has_one_owner_and_the_locales_agree() {
            let mut seen: HashMap<&str, Vec<Vec<String>>> = HashMap::new();
            for locale in LOCALES {
                let pages = pages(locale);
                let mut owners = HashMap::new();
                for (number, page) in pages.iter().enumerate() {
                    for entry in items(page)
                        .into_iter()
                        .filter(|i| i["kind"].as_str() == Some("entry"))
                    {
                        let id = entry["id"].as_str().unwrap();
                        assert!(
                            owners.insert(id.to_owned(), number + 1).is_none(),
                            "{locale}: entry {id} appears twice"
                        );
                    }
                }
                for kind in ["station", "project", "competency"] {
                    let per_page: Vec<Vec<String>> = pages.iter().map(|p| ids(p, kind)).collect();
                    seen.entry(kind).or_default().push(per_page.concat());
                }
            }
            for (kind, lists) in seen {
                assert_eq!(
                    lists[0], lists[1],
                    "{kind}: the locales differ in ids or order"
                );
            }
        }

        #[test]
        fn wording_is_markup_without_code_and_every_heading_key_has_a_string() {
            for locale in LOCALES {
                let strings = table(&format!(
                    "outputs/cvl/cv/harvard/d-plus/{locale}/ch/strings.toml"
                ));
                for page in pages(locale) {
                    if let Some(key) = page.get("superheading").and_then(toml::Value::as_str) {
                        assert!(strings.contains_key(key), "{locale}: no string {key}");
                    }
                    for item in items(&page) {
                        let mut texts: Vec<&str> = Vec::new();
                        match item["kind"].as_str().unwrap() {
                            "heading" => {
                                let key = item["key"].as_str().unwrap();
                                assert!(strings.contains_key(key), "{locale}: no string {key}");
                                assert!(
                                    ["compact", "spacious"]
                                        .contains(&item["style"].as_str().unwrap())
                                );
                            }
                            "line" => texts.push(item["text"].as_str().unwrap()),
                            "entry" => {
                                texts.push(item["heading"].as_str().unwrap());
                                texts.extend(item.get("subheading").and_then(toml::Value::as_str));
                                texts.extend(
                                    item["bullets"]
                                        .as_array()
                                        .unwrap()
                                        .iter()
                                        .filter_map(toml::Value::as_str),
                                );
                                assert_ne!(item["bullets"].as_array().unwrap().len(), 0);
                            }
                            other => panic!("{locale}: unknown item kind {other}"),
                        }
                        for text in texts {
                            assert_ne!(text.trim(), "");
                            assert!(!text.contains('#'), "{locale}: code in {text}");
                            assert_eq!(
                                text.matches("{{").count(),
                                text.matches("}}").count(),
                                "{text}"
                            );
                        }
                    }
                }
            }
        }

        #[test]
        fn the_entries_files_hold_no_text() {
            for locale in LOCALES {
                let source =
                    file(&format!("outputs/cvl/cv/harvard/src/entries-{locale}.typ")).unwrap();
                assert!(
                    !source.contains("#cv-b[") && !source.contains("ccvl-station"),
                    "entries-{locale}.typ must stay a binding to the wording"
                );
            }
        }
    }

    #[test]
    fn engine_package_files_are_embedded() {
        for path in [
            ".agent/typst/typst.toml",
            ".agent/typst/lib.typ",
            ".agent/typst/document-settings.json",
        ] {
            assert!(file(path).is_some(), "{path} is not embedded");
        }
    }

    #[test]
    fn rejects_bad_contract() {
        assert!(load_contract("shared_pages = [0]").is_err());
    }
}
