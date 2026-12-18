//! Renders the showcase leaves of this repository: the PDF and one PNG preview per page.
//!
//! Usage: `cargo run --release --example render -- [filter ...]`
//!
//! A leaf is `outputs/cvl/<document>/<style>/<substyle>/<language>/<country>`. A filter selects
//! the leaves whose path below `outputs/cvl/` contains it (`modern`, `modern/blue`,
//! `cv/harvard/d-plus/en`); no filter renders every leaf. A leaf renders each PDF it already
//! holds (`cv-<pages>.pdf`, `cl.pdf`); a new leaf renders the page count its `content.toml`
//! names. The previews go to `preview/<stem>-<page>.png` at 144 dpi.
//!
//! The leaves' entry points, strings and layouts are not files in the repository: the style generator
//! (`ccvs::generate_leaves`) makes them and they travel with each compile request.
//!
//! The engine is the one the products use (ctyp: the document fonts, the correspondence
//! packages and `@local/ccvl` from `.agent/typst`), with this repository as the project root,
//! so the leaves' input defaults (`/inputs/profile.toml`, `/inputs/assets`) apply unchanged. The
//! workspace manifest the styles read (`/cv.json`, its `documents` roots) is supplied in memory.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use ctyp::blocks::{CORRESPONDENCE_MODULE, correspondence_module};
use ctyp::{CompileRequest, PageConstraint, Typesetter};

const ENGINE_PACKAGE: &str = "@local/ccvl:1.0.0";
/// The part of a CareerVector workspace manifest the styles read: each document's root.
const MANIFEST: &str = r#"{"format":"ccvl-workspace","documents":{"cv":{"root":"outputs/cvl/cv"},"cl":{"root":"outputs/cvl/cl"}}}"#;

fn main() -> ExitCode {
    match run() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(failed) => {
            eprintln!("{failed} document(s) failed");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<usize> {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let filters: Vec<String> = std::env::args().skip(1).collect();
    let generated = generated_leaves(&repo)?;
    let leaves: Vec<Leaf> = leaves(&repo, &generated)?
        .into_iter()
        .filter(|leaf| filters.is_empty() || filters.iter().any(|f| leaf.id.contains(f.as_str())))
        .collect();
    if leaves.is_empty() {
        bail!("no leaf matches {filters:?}");
    }
    let typesetter = typesetter(&repo)?;
    let mut failed = 0;
    for leaf in &leaves {
        for target in leaf.targets()? {
            match render(&typesetter, &repo, leaf, &target, &generated) {
                Ok(pages) => println!("ok    {}/{} ({pages} pages)", leaf.id, target.stem),
                Err(error) => {
                    failed += 1;
                    println!("FAIL  {}/{}: {error:#}", leaf.id, target.stem);
                }
            }
        }
    }
    Ok(failed)
}

fn typesetter(repo: &Path) -> Result<Typesetter> {
    let package_dir = repo.join(".agent/typst");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for entry in fs::read_dir(&package_dir)? {
        let path = entry?.path();
        if path.is_file()
            && matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("typ" | "toml" | "json")
            )
        {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            files.push((name, fs::read(&path)?));
        }
    }
    files.push((
        CORRESPONDENCE_MODULE.to_owned(),
        correspondence_module().into_bytes(),
    ));
    Ok(Typesetter::builder()?
        .root(repo)
        .package(ENGINE_PACKAGE, files)?
        .build()?)
}

struct Leaf {
    /// Path below `outputs/cvl/`, e.g. `cv/modern/blue/en/ch`.
    id: String,
    dir: PathBuf,
    /// `cv` or `cl`.
    document: String,
}

struct Target {
    stem: String,
    pages: Option<usize>,
}

impl Leaf {
    fn targets(&self) -> Result<Vec<Target>> {
        if self.document == "cl" {
            return Ok(vec![Target {
                stem: "cl".into(),
                pages: None,
            }]);
        }
        let mut pages: Vec<usize> = fs::read_dir(self.dir.join("pdf"))
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let name = entry.ok()?.file_name().into_string().ok()?;
                name.strip_prefix("cv-")?.strip_suffix(".pdf")?.parse().ok()
            })
            .collect();
        if pages.is_empty() {
            let content: toml::Value = toml::from_str(
                &fs::read_to_string(self.dir.join("content.toml"))
                    .with_context(|| format!("{}: content.toml", self.id))?,
            )?;
            let declared = content
                .get("options")
                .and_then(|o| o.get("pages"))
                .and_then(toml::Value::as_integer)
                .with_context(|| format!("{}: content.toml has no options.pages", self.id))?;
            pages.push(usize::try_from(declared)?);
        }
        pages.sort_unstable();
        Ok(pages
            .into_iter()
            .map(|n| Target {
                stem: format!("cv-{n}"),
                pages: Some(n),
            })
            .collect())
    }
}

/// The leaf files the style generator makes (typst entry points, strings, layouts), by repository-relative
/// path: the same function `build.rs` embeds, run over the source files on disk.
fn generated_leaves(repo: &Path) -> Result<BTreeMap<String, String>> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                walk(root, &path, out)?;
            } else if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("toml" | "typ" | "md" | "json" | "txt" | "tmpl")
            ) {
                let rel = path
                    .strip_prefix(root)?
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, fs::read_to_string(&path)?));
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(repo, &repo.join("outputs"), &mut files)?;
    let sources: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    Ok(ccvs::generate_leaves(&sources)
        .map_err(anyhow::Error::msg)?
        .into_iter()
        .collect())
}

fn leaves(repo: &Path, generated: &BTreeMap<String, String>) -> Result<Vec<Leaf>> {
    let root = repo.join("outputs/cvl");
    let mut out = Vec::new();
    for document in ["cv", "cl"] {
        for style in subdirs(&root.join(document))? {
            for substyle in subdirs(&root.join(document).join(&style))? {
                let sub_dir = root.join(document).join(&style).join(&substyle);
                for language in subdirs(&sub_dir)? {
                    for country in subdirs(&sub_dir.join(&language))? {
                        let dir = sub_dir.join(&language).join(&country);
                        let entry = dir.join("typst").join(format!("{document}.typ"));
                        let relative = entry
                            .strip_prefix(repo)?
                            .to_string_lossy()
                            .replace('\\', "/");
                        if entry.is_file() || generated.contains_key(&relative) {
                            out.push(Leaf {
                                id: format!("{document}/{style}/{substyle}/{language}/{country}"),
                                dir,
                                document: document.to_owned(),
                            });
                        }
                    }
                }
            }
        }
    }
    Ok(out)
}

fn subdirs(path: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
    }
    names.sort();
    Ok(names)
}

fn render(
    typesetter: &Typesetter,
    repo: &Path,
    leaf: &Leaf,
    target: &Target,
    generated: &BTreeMap<String, String>,
) -> Result<usize> {
    let entry = leaf
        .dir
        .join("typst")
        .join(format!("{}.typ", leaf.document));
    let entry = format!("/{}", entry.strip_prefix(repo)?.to_string_lossy());
    let mut inputs = BTreeMap::new();
    let mut request =
        CompileRequest::new(entry).binary_file("cv.json", MANIFEST.as_bytes().to_vec());
    // The generated leaves are not files in the repository: they come with the request.
    for (path, text) in generated {
        request = if Path::new(path).extension().is_some_and(|e| e == "typ") {
            request.source_file(format!("/{path}"), text.clone())
        } else {
            request.binary_file(format!("/{path}"), text.clone().into_bytes())
        };
    }
    if let Some(pages) = target.pages {
        inputs.insert("pages".to_owned(), pages.to_string());
        request = request.pages(PageConstraint::Exactly(pages));
    }
    let document = typesetter.compile(request.inputs(inputs))?.document;
    let pdf = typesetter.pdf_normalized(&document, 0)?;

    let pdf_dir = leaf.dir.join("pdf");
    let preview_dir = leaf.dir.join("preview");
    fs::create_dir_all(&pdf_dir)?;
    fs::create_dir_all(&preview_dir)?;
    fs::write(pdf_dir.join(format!("{}.pdf", target.stem)), pdf)?;

    let prefix = format!("{}-", target.stem);
    for stale in fs::read_dir(&preview_dir)? {
        let name = stale?.file_name().to_string_lossy().into_owned();
        let page = name
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix(".png"));
        if page.is_some_and(|p| p.parse::<usize>().is_ok()) {
            fs::remove_file(preview_dir.join(&name))?;
        }
    }
    let count = document.pages().len();
    for page in 0..count {
        let raster = typesetter.rasterize(&document, page)?;
        let file = fs::File::create(preview_dir.join(format!("{prefix}{}.png", page + 1)))?;
        let mut encoder =
            png::Encoder::new(std::io::BufWriter::new(file), raster.width, raster.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        encoder
            .write_header()?
            .write_image_data(&on_white(&raster.pixels))?;
    }
    Ok(count)
}

/// RGBA pixels (premultiplied, as Typst renders them) composed on a white page, as RGB.
fn on_white(rgba: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|px| {
            let clear = 255 - px[3];
            [
                px[0].saturating_add(clear),
                px[1].saturating_add(clear),
                px[2].saturating_add(clear),
            ]
        })
        .collect()
}
