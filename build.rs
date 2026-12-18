//! Generates the table of embedded text style files (`.toml`, `.typ`, `.md`, `.json`, `.txt`, `.tmpl`) and
//! the leaf files the style generator makes (`src/leaves.rs`). Binary assets (PDF, PNG, fonts)
//! stay on disk next to the crate; see `STYLES_ROOT`.
use std::cmp::Ordering;
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

#[path = "src/leaves.rs"]
mod leaves;

enum Entry<'a> {
    File(&'a str),
    Generated(&'a str, &'a str),
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk(root, &path, out);
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("toml" | "typ" | "md" | "json" | "txt" | "tmpl")
        ) {
            out.push(
                path.strip_prefix(root)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .replace('\\', "/"),
            );
        }
    }
}

/// Path order as the directory walk has it: component by component.
fn by_components(a: &str, b: &str) -> Ordering {
    a.split('/').cmp(b.split('/'))
}

fn main() {
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&root);
    let mut files = Vec::new();
    for top in ["outputs", ".agent/typst"] {
        println!("cargo:rerun-if-changed={top}");
        walk(root, &root.join(top), &mut files);
    }
    // The generated leaves: a pure function of the text files under `outputs/`.
    let texts: Vec<(String, String)> = files
        .iter()
        .filter(|f| f.starts_with("outputs/"))
        .map(|f| (f.clone(), fs::read_to_string(root.join(f)).unwrap()))
        .collect();
    let sources: Vec<(&str, &str)> = texts
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let generated = leaves::generate(&sources).unwrap_or_else(|error| panic!("leaves: {error}"));

    let mut entries: Vec<(&str, Entry)> = files
        .iter()
        .map(|f| (f.as_str(), Entry::File(f)))
        .chain(
            generated
                .iter()
                .map(|(path, text)| (path.as_str(), Entry::Generated(path, text))),
        )
        .collect();
    // `outputs` first, then `.agent/typst`, each in path order, as the directory walk lists them.
    entries.sort_by(|a, b| {
        let tree = |path: &str| !path.starts_with("outputs/");
        tree(a.0)
            .cmp(&tree(b.0))
            .then_with(|| by_components(a.0, b.0))
    });

    let mut code = String::from("pub const EMBEDDED: &[(&str, &str)] = &[\n");
    for (path, entry) in &entries {
        match entry {
            Entry::File(f) => {
                let abs = root.join(f).to_str().unwrap().replace('\\', "/");
                writeln!(code, "    ({path:?}, include_str!({abs:?})),").unwrap();
            }
            Entry::Generated(path, text) => {
                writeln!(code, "    ({path:?}, {text:?}),").unwrap();
            }
        }
    }
    code.push_str("];\n");
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("embedded.rs"),
        code,
    )
    .unwrap();
}
