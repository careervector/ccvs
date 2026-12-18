//! The generated leaves (`src/leaves.rs`) against `tests/leaves.sha256`, the sha256 of every leaf
//! file the generator makes, taken from the files that used to be committed.
//!
//! A change of the generator that changes any leaf fails here. When the change is meant, run
//! `CCVS_BLESS_LEAVES=1 cargo test --test leaves` and commit the new manifest with the generator.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};

const MANIFEST: &str = "tests/leaves.sha256";

fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(root, &path, out);
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("toml" | "typ" | "md" | "json" | "txt" | "tmpl")
        ) {
            let rel = path.strip_prefix(root).unwrap();
            out.push((
                rel.to_string_lossy().replace('\\', "/"),
                fs::read_to_string(&path).unwrap(),
            ));
        }
    }
}

fn sha256(text: &str) -> String {
    let mut hex = String::new();
    for byte in Sha256::digest(text.as_bytes()) {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

/// The manifest: path to sha256.
fn manifest(root: &Path) -> BTreeMap<String, String> {
    fs::read_to_string(root.join(MANIFEST))
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let (hash, path) = line.split_once("  ").expect("`<sha256>  <path>` lines");
            (path.to_owned(), hash.to_owned())
        })
        .collect()
}

/// The generator's output over the source files on disk, taking the files the manifest names out of the sources
/// so that an old committed copy cannot stand in for the generated one.
fn generated(root: &Path, named: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut files = Vec::new();
    walk(root, &root.join("outputs"), &mut files);
    let sources: Vec<(&str, &str)> = files
        .iter()
        .filter(|(path, _)| !named.contains_key(path))
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    ccvs::generate_leaves(&sources)
        .unwrap()
        .into_iter()
        .collect()
}

#[test]
fn generated_leaves_match_the_manifest() {
    let root = Path::new(ccvs::STYLES_ROOT);
    let named = manifest(root);
    let made = generated(root, &named);
    let hashes: BTreeMap<String, String> = made
        .iter()
        .map(|(path, text)| (path.clone(), sha256(text)))
        .collect();
    if std::env::var_os("CCVS_BLESS_LEAVES").is_some() {
        let mut text = String::new();
        for (path, hash) in &hashes {
            writeln!(text, "{hash}  {path}").unwrap();
        }
        fs::write(root.join(MANIFEST), text).unwrap();
        return;
    }
    assert!(
        hashes.len() >= 100,
        "only {} leaves generated",
        hashes.len()
    );
    let missing: Vec<_> = named.keys().filter(|p| !hashes.contains_key(*p)).collect();
    let extra: Vec<_> = hashes.keys().filter(|p| !named.contains_key(*p)).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "manifest leaves not generated: {missing:?}; generated leaves not in the manifest: {extra:?}"
    );
    let changed: Vec<_> = hashes
        .iter()
        .filter(|(path, hash)| named[*path] != **hash)
        .map(|(path, _)| path)
        .collect();
    assert!(
        changed.is_empty(),
        "generated leaves differ from the manifest: {changed:?}"
    );
}

/// The embedded table carries every generated leaf, the same text.
#[test]
fn embedded_table_holds_the_generated_leaves() {
    let root = Path::new(ccvs::STYLES_ROOT);
    for (path, hash) in manifest(root) {
        let text = ccvs::file(&path).unwrap_or_else(|| panic!("{path} is not embedded"));
        assert_eq!(sha256(text), hash, "{path}");
    }
}

/// A leaf file that the generator makes is not also committed: it would only repeat the generator, and
/// hide a change of it.
#[test]
fn no_committed_file_repeats_a_generated_leaf() {
    let root = Path::new(ccvs::STYLES_ROOT);
    let repeated: Vec<_> = manifest(root)
        .into_keys()
        .filter(|path| root.join(path).exists())
        .collect();
    assert!(
        repeated.is_empty(),
        "committed leaves the generator makes: {repeated:?}"
    );
}

/// The leaf files that are committed on purpose because a substyle really differs from what the templates make.
/// A committed leaf file wins over the generated one, so each entry must differ from it; a change to a
/// substyle's layout is better made as its `layout.add.toml`, which is appended to the generated text.
const OVERRIDES: &[&str] = &[];

/// `outputs/cvl/<document>/<style>/<substyle>/<language>/<country>/(typst/<document>.typ|strings.toml|layout.toml)`
fn is_leaf_file(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.get(4).copied() != Some("shared")
        && (matches!(
            parts[..],
            [
                "outputs",
                "cvl",
                "cv" | "cl",
                _,
                _,
                _,
                _,
                "layout.toml" | "strings.toml"
            ]
        ) || matches!(
            parts[..],
            [
                "outputs",
                "cvl",
                "cv" | "cl",
                _,
                _,
                _,
                _,
                "typst",
                "cv.typ" | "cl.typ"
            ]
        ))
}

/// The committed leaf files of the substyles in `files`: a leaf file counts when its substyle directory has a
/// `substyle.toml`.
fn committed_leaf_files(files: &[(String, String)]) -> Vec<&str> {
    let has_substyle_file = |path: &str| {
        // outputs/cvl/<document>/<style>/<substyle>/...: the substyle directory is the first five components,
        // whether the file is `strings.toml` or the entry point under `typst/`.
        let dir = path.split('/').take(5).collect::<Vec<_>>().join("/");
        files
            .iter()
            .any(|(p, _)| *p == format!("{dir}/substyle.toml"))
    };
    files
        .iter()
        .map(|(path, _)| path.as_str())
        .filter(|path| is_leaf_file(path) && has_substyle_file(path))
        .collect()
}

/// A stale committed entry point of a substyle is found, as well as a stale strings or layout file.
#[test]
fn a_stale_committed_entry_point_is_found() {
    let file = |path: &str| (path.to_owned(), String::new());
    let files = vec![
        file("outputs/cvl/cv/modern/new/substyle.toml"),
        file("outputs/cvl/cv/modern/new/en/ch/content.toml"),
        file("outputs/cvl/cv/modern/new/en/ch/typst/cv.typ"),
        file("outputs/cvl/cv/modern/new/en/ch/strings.toml"),
        file("outputs/cvl/cv/modern/src/en/ch/strings.toml"),
    ];
    assert_eq!(
        committed_leaf_files(&files),
        [
            "outputs/cvl/cv/modern/new/en/ch/typst/cv.typ",
            "outputs/cvl/cv/modern/new/en/ch/strings.toml",
        ]
    );
}

/// Only the listed overrides are committed leaf files, and each really differs from the generated text.
/// (`content/` holds a style's wording, not leaves; it has no `substyle.toml`.)
#[test]
fn committed_leaf_files_are_only_the_listed_overrides() {
    let root = Path::new(ccvs::STYLES_ROOT);
    let mut files = Vec::new();
    walk(root, &root.join("outputs"), &mut files);
    let committed = committed_leaf_files(&files);
    let unlisted: Vec<_> = committed
        .iter()
        .filter(|path| !OVERRIDES.contains(path))
        .collect();
    assert!(
        unlisted.is_empty(),
        "committed leaf files that are not listed overrides: {unlisted:?}"
    );
    let sources: Vec<(&str, &str)> = files
        .iter()
        .filter(|(path, _)| !OVERRIDES.contains(&path.as_str()))
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let would: BTreeMap<String, String> = ccvs::generate_leaves(&sources)
        .unwrap()
        .into_iter()
        .collect();
    for listed in OVERRIDES {
        let text = &files.iter().find(|(p, _)| p == listed).unwrap().1;
        assert_ne!(
            would.get(*listed),
            Some(text),
            "{listed} repeats what the generator makes"
        );
    }
}

/// A style of `outputs/cvl` that has substyles has a template for its entry point, and every leaf that has a
/// `content.toml` ends up with an entry point, strings and a layout: nothing is skipped silently.
#[test]
fn every_style_with_substyles_has_a_template_and_every_leaf_is_complete() {
    let root = Path::new(ccvs::STYLES_ROOT);
    let mut files = Vec::new();
    walk(root, &root.join("outputs"), &mut files);
    let sources: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let made: BTreeMap<String, String> = ccvs::generate_leaves(&sources)
        .unwrap()
        .into_iter()
        .collect();
    let has = |path: &str| made.contains_key(path) || files.iter().any(|(p, _)| p == path);
    let mut styles = 0;
    let mut leaves = 0;
    for (path, _) in &files {
        let parts: Vec<&str> = path.split('/').collect();
        // outputs/cvl/<document>/<style>/<substyle>/substyle.toml
        let [
            "outputs",
            "cvl",
            document @ ("cv" | "cl"),
            style,
            substyle,
            "substyle.toml",
        ] = parts[..]
        else {
            continue;
        };
        if substyle == "shared" {
            continue;
        }
        let style_dir = format!("outputs/cvl/{document}/{style}");
        assert!(
            has(&format!("{style_dir}/leaf.typ.tmpl")),
            "{style_dir} has substyles but no leaf.typ.tmpl"
        );
        styles += 1;
        for (content, _) in &files {
            let Some(leaf) = content
                .strip_prefix(&format!("{style_dir}/{substyle}/"))
                .and_then(|rest| rest.strip_suffix("/content.toml"))
            else {
                continue;
            };
            for name in [
                format!("typst/{document}.typ"),
                "strings.toml".to_owned(),
                "layout.toml".to_owned(),
            ] {
                let file = format!("{style_dir}/{substyle}/{leaf}/{name}");
                assert!(has(&file), "{file} is neither committed nor generated");
            }
            leaves += 1;
        }
    }
    assert!(styles >= 17, "only {styles} substyles checked");
    assert!(leaves >= 34, "only {leaves} leaves checked");
}
