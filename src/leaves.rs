//! The generated leaves of a style: `typst/cv.typ` or `typst/cl.typ`, `strings.toml` and `layout.toml`.
//!
//! A substyle is its `substyle.toml` plus its per-locale `content.toml`. Everything else a leaf
//! directory used to carry as boilerplate is a pure function of the substyle's path and of the
//! style's shared parts, and is made here:
//!
//! * `typst/<document>.typ`: the engine entry point, in the shape of the style (see [`Shape`]);
//! * `strings.toml`: the style's `shared/<language>/<country>/strings.toml`, one copy per style and locale;
//! * `layout.toml`: the four-line text settings of the locale.
//!
//! A file that exists in the sources is never replaced: a substyle that really differs (for example
//! the two Cluster substyles with an entry spacing in `layout.toml`) keeps its own file and it wins.
//!
//! [`generate`] does no I/O. Its input is the repository-relative path and text of every source
//! file under `outputs/`; its output is the repository-relative path and text of every leaf file
//! that is missing from the sources. `build.rs` runs it over the files on disk and embeds the
//! result next to them; the same function can run at render time over any other file list. This
//! file is also compiled into `build.rs` (`#[path]`), so it uses only `std`.

// The entry points are written line by line from format strings; one allocation per line is the point.
#![allow(clippy::format_push_string)]

use std::collections::BTreeSet;

/// The line width above which `sys.inputs.at(..)` is broken over several lines, as the Typst
/// formatter the files were first written with does.
const WIDTH: usize = 120;

/// The shape of a style's entry point. Each is the exact text the style has always had.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// Harvard CV: the style's own renderer, then its entries.
    HarvardCv,
    /// Cluster CV: the clustered first page, then the Harvard D+ pages.
    ClusterCv,
    /// Modern CV.
    ModernCv,
    /// Onepager CV.
    OnepagerCv,
    /// Harvard cover letter.
    HarvardCl,
}

impl Shape {
    /// The shape of `outputs/cvl/<document>/<style>`, if the style has one.
    fn of(document: &str, style: &str) -> Option<Self> {
        match (document, style) {
            ("cv", "harvard") => Some(Self::HarvardCv),
            ("cv", "cluster") => Some(Self::ClusterCv),
            ("cv", "modern") => Some(Self::ModernCv),
            ("cv", "onepager") => Some(Self::OnepagerCv),
            ("cl", "harvard") => Some(Self::HarvardCl),
            _ => None,
        }
    }
}

/// One leaf: where it is and what it is called.
struct Leaf<'a> {
    document: &'a str,
    style: &'a str,
    substyle: &'a str,
    language: &'a str,
    country: &'a str,
}

impl Leaf<'_> {
    /// `outputs/cvl/<document>/<style>/<substyle>`
    fn substyle_dir(&self) -> String {
        format!(
            "outputs/cvl/{}/{}/{}",
            self.document, self.style, self.substyle
        )
    }

    /// `outputs/cvl/<document>/<style>/<substyle>/<language>/<country>`
    fn dir(&self) -> String {
        format!("{}/{}/{}", self.substyle_dir(), self.language, self.country)
    }

    /// `en-ch`
    fn locale(&self) -> String {
        format!("{}-{}", self.language, self.country)
    }
}

/// `sys.inputs.at("key", default: "value")` after `prefix`, broken over lines when the line is
/// longer than [`WIDTH`].
fn input_at(indent: usize, prefix: &str, key: &str, default: &str, suffix: &str) -> String {
    let pad = " ".repeat(indent);
    let line = format!("{pad}{prefix}sys.inputs.at(\"{key}\", default: \"{default}\"){suffix}");
    if line.chars().count() <= WIDTH {
        return format!("{line}\n");
    }
    format!(
        "{pad}{prefix}sys.inputs.at(\n{pad}  \"{key}\",\n{pad}  default: \"{default}\",\n{pad}){suffix}\n"
    )
}

/// The entry point of one leaf: the literal text of each shape, so it is long and flat on purpose.
#[allow(clippy::too_many_lines)]
fn entry_point(shape: Shape, leaf: &Leaf) -> String {
    let dir = leaf.dir();
    let locale = leaf.locale();
    let substyle = leaf.substyle;
    let language = leaf.language;
    let content = format!("{dir}/content.toml");
    let strings = format!("{dir}/strings.toml");
    let layout = format!("{dir}/layout.toml");
    let substyle_file = format!("{}/substyle.toml", leaf.substyle_dir());
    let mut out = String::new();
    match shape {
        Shape::HarvardCv => {
            // The comment of d-plus and timeline has always named `aligned` (a copy error of the first
            // files). It is kept so that every leaf stays byte for byte what it was; the next blessed
            // change of the generator can drop it.
            let named = match substyle {
                "d-plus" | "timeline" => "aligned",
                other => other,
            };
            out.push_str(&format!("// Harvard CV: {named}, {locale}. Defaults also make this leaf directly compilable.\n"));
            out.push_str("#import \"/outputs/cvl/cv/harvard/src/cv.typ\": cv-renderer\n");
            out.push_str(&format!(
                "#import \"/outputs/cvl/cv/harvard/src/entries-{language}.typ\": render-entries\n"
            ));
            out.push_str("#let cv-pages = int(sys.inputs.at(\"pages\", default: \"4\"))\n");
            out.push_str(&input_at(
                0,
                "#let application-path = ",
                "application",
                &format!("/{content}"),
                "",
            ));
            out.push_str(&input_at(
                0,
                "#let profile-path = ",
                "profile",
                "/inputs/profile.toml",
                "",
            ));
            out.push_str(&input_at(
                0,
                "#let strings-path = ",
                "strings",
                &format!("/{strings}"),
                "",
            ));
            out.push_str(&input_at(
                0,
                "#let substyle-path = ",
                "substyle",
                &format!("/{substyle_file}"),
                "",
            ));
            out.push_str(&input_at(0, "#let paper-input = ", "paper", "", ""));
            out.push_str(&input_at(
                0,
                "#let layout-path = ",
                "layout",
                &format!("/{layout}"),
                "",
            ));
            out.push_str(&input_at(
                0,
                "#let shared-defaults-path = ",
                "shared-defaults",
                "/outputs/cvl/shared/harvard/defaults.toml",
                "",
            ));
            out.push_str(
                "#let cv = cv-renderer(\n  application-path: application-path,\n  profile-path: profile-path,\n  cv-pages: cv-pages,\n  strings-path: strings-path,\n  substyle-path: substyle-path,\n  shared-defaults-path: shared-defaults-path,\n  layout-path: layout-path,\n  paper-input: paper-input,\n)\n#let (apply-style, render-cv-start, assert-page-count) = cv\n#show: apply-style\n#render-cv-start()\n#render-entries(cv)\n#assert-page-count(cv-pages)\n",
            );
        }
        Shape::HarvardCl => {
            out.push_str(&format!("// Harvard cover letter: {substyle}, {locale}. Defaults also support direct compilation.\n"));
            out.push_str("#import \"/outputs/cvl/cl/harvard/src/cl.typ\": render-cl\n");
            out.push_str(&input_at(
                0,
                "#let application-path = ",
                "application",
                &format!("/{content}"),
                "",
            ));
            out.push_str(&input_at(
                0,
                "#let profile-path = ",
                "profile",
                "/inputs/profile.toml",
                "",
            ));
            out.push_str(&input_at(
                0,
                "#let strings-path = ",
                "strings",
                &format!("/{strings}"),
                "",
            ));
            out.push_str(&input_at(
                0,
                "#let substyle-path = ",
                "substyle",
                &format!("/{substyle_file}"),
                "",
            ));
            out.push_str(&input_at(0, "#let paper-input = ", "paper", "", ""));
            out.push_str(&input_at(
                0,
                "#let layout-path = ",
                "layout",
                &format!("/{layout}"),
                "",
            ));
            out.push_str(&input_at(
                0,
                "#let shared-defaults-path = ",
                "shared-defaults",
                "/outputs/cvl/shared/harvard/defaults.toml",
                "",
            ));
            out.push_str(
                "#render-cl(\n  application-path: application-path,\n  profile-path: profile-path,\n  strings-path: strings-path,\n  substyle-path: substyle-path,\n  shared-defaults-path: shared-defaults-path,\n  layout-path: layout-path,\n  paper-input: paper-input,\n)\n",
            );
        }
        Shape::ClusterCv => {
            out.push_str(&format!("// Cluster CV, {substyle}, {locale}: the clustered opening page, then the unchanged\n"));
            out.push_str(
                "// Harvard D+ pages 2–4. Defaults also make this leaf directly compilable.\n",
            );
            out.push_str("#import \"/outputs/cvl/cv/cluster/layout.typ\": render\n");
            out.push_str("#import \"/outputs/cvl/cv/harvard/src/cv.typ\": cv-renderer\n");
            out.push_str(&format!("#import \"/outputs/cvl/cv/harvard/src/entries-{language}.typ\": render-continuation\n"));
            out.push_str("#let pages = int(sys.inputs.at(\"pages\", default: \"4\"))\n");
            out.push_str(&input_at(
                0,
                "#let application-path = ",
                "application",
                &format!("/{content}"),
                "",
            ));
            out.push_str(&input_at(
                0,
                "#let profile-path = ",
                "profile",
                "/inputs/profile.toml",
                "",
            ));
            out.push_str(&input_at(0, "#let paper-input = ", "paper", "", ""));
            out.push_str(&format!(
                "#let harvard = cv-renderer(\n  application-path: application-path,\n  profile-path: profile-path,\n  cv-pages: pages,\n  strings-path: \"/outputs/cvl/cv/harvard/d-plus/{language}/{country}/strings.toml\",\n  substyle-path: \"/outputs/cvl/cv/harvard/d-plus/substyle.toml\",\n  shared-defaults-path: \"/outputs/cvl/shared/harvard/defaults.toml\",\n  layout-path: \"/outputs/cvl/cv/harvard/d-plus/{language}/{country}/layout.toml\",\n  paper-input: paper-input,\n)\n#render(\n",
                country = leaf.country,
            ));
            out.push_str("  application-path: application-path,\n  profile-path: profile-path,\n");
            out.push_str(&input_at(
                2,
                "strings-path: ",
                "strings",
                &format!("/{strings}"),
                ",",
            ));
            out.push_str(&input_at(
                2,
                "substyle-path: ",
                "substyle",
                &format!("/{substyle_file}"),
                ",",
            ));
            out.push_str(&input_at(
                2,
                "defaults-path: ",
                "shared-defaults",
                "/outputs/cvl/shared/cluster/defaults.toml",
                ",",
            ));
            out.push_str(&input_at(
                2,
                "layout-path: ",
                "layout",
                &format!("/{layout}"),
                ",",
            ));
            out.push_str(
                "  paper-input: paper-input,\n  pages: pages,\n  continuation: () => {\n    (harvard.begin-continuation)()\n    render-continuation(harvard)\n  },\n)\n",
            );
        }
        Shape::ModernCv | Shape::OnepagerCv => {
            let (style, pages) = if shape == Shape::ModernCv {
                ("modern", "2")
            } else {
                ("onepager", "1")
            };
            out.push_str(&format!(
                "#import \"/outputs/cvl/cv/{style}/layout.typ\": render\n#render(\n"
            ));
            out.push_str(&input_at(
                2,
                "application-path: ",
                "application",
                &format!("/{content}"),
                ",",
            ));
            out.push_str(&input_at(
                2,
                "profile-path: ",
                "profile",
                "/inputs/profile.toml",
                ",",
            ));
            out.push_str(&input_at(
                2,
                "strings-path: ",
                "strings",
                &format!("/{strings}"),
                ",",
            ));
            out.push_str(&input_at(
                2,
                "substyle-path: ",
                "substyle",
                &format!("/{substyle_file}"),
                ",",
            ));
            out.push_str(&input_at(
                2,
                "defaults-path: ",
                "shared-defaults",
                &format!("/outputs/cvl/shared/{style}/defaults.toml"),
                ",",
            ));
            out.push_str(&input_at(
                2,
                "layout-path: ",
                "layout",
                &format!("/{layout}"),
                ",",
            ));
            out.push_str(&input_at(2, "paper-input: ", "paper", "", ","));
            out.push_str(&format!(
                "  pages: int(sys.inputs.at(\"pages\", default: \"{pages}\")),\n)\n"
            ));
        }
    }
    out
}

/// The text settings of a locale, as every leaf's `layout.toml` has them.
fn layout(leaf: &Leaf) -> String {
    format!(
        "[text]\nlang = \"{}\"\nregion = \"{}\"\ndirection = \"ltr\"\n",
        leaf.language,
        leaf.country.to_ascii_uppercase()
    )
}

/// Every leaf file that the sources leave out.
///
/// `sources` is the repository-relative path (`/` separated) and the text of every source file
/// under `outputs/`. A style takes part when its shape is known and it has
/// `shared/<language>/<country>/strings.toml`; a substyle is a directory of the style that has a
/// `substyle.toml`; it gets a leaf for each shared locale in which it has a `content.toml`.
/// The result is sorted by path.
#[must_use]
pub fn generate(sources: &[(&str, &str)]) -> Vec<(String, String)> {
    let paths: BTreeSet<&str> = sources.iter().map(|(path, _)| *path).collect();
    let mut out: Vec<(String, String)> = Vec::new();
    for (path, strings) in sources {
        // outputs/cvl/<document>/<style>/shared/<language>/<country>/strings.toml
        let parts: Vec<&str> = path.split('/').collect();
        let [
            "outputs",
            "cvl",
            document,
            style,
            "shared",
            language,
            country,
            "strings.toml",
        ] = parts[..]
        else {
            continue;
        };
        let Some(shape) = Shape::of(document, style) else {
            continue;
        };
        let style_dir = format!("outputs/cvl/{document}/{style}");
        let substyles: BTreeSet<&str> = paths
            .iter()
            .filter_map(|p| {
                let rest = p.strip_prefix(&style_dir)?.strip_prefix('/')?;
                rest.strip_suffix("/substyle.toml")
                    .filter(|name| !name.contains('/'))
            })
            .collect();
        for substyle in substyles {
            let leaf = Leaf {
                document,
                style,
                substyle,
                language,
                country,
            };
            let dir = leaf.dir();
            if !paths.contains(format!("{dir}/content.toml").as_str()) {
                continue;
            }
            let mut add = |name: String, text: String| {
                let full = format!("{dir}/{name}");
                if !paths.contains(full.as_str()) {
                    out.push((full, text));
                }
            };
            add(format!("typst/{document}.typ"), entry_point(shape, &leaf));
            add("strings.toml".to_owned(), (*strings).to_owned());
            add("layout.toml".to_owned(), layout(&leaf));
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::generate;

    fn sources<'a>(extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        let mut files = vec![
            (
                "outputs/cvl/cv/modern/shared/en/ch/strings.toml",
                "locale = \"en-ch\"\n",
            ),
            ("outputs/cvl/cv/modern/blue/substyle.toml", "[modern]\n"),
            ("outputs/cvl/cv/modern/blue/en/ch/content.toml", ""),
        ];
        files.extend_from_slice(extra);
        files
    }

    #[test]
    fn a_substyle_gets_its_entry_point_strings_and_layout() {
        let made = generate(&sources(&[]));
        let paths: Vec<&str> = made.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(
            paths,
            [
                "outputs/cvl/cv/modern/blue/en/ch/layout.toml",
                "outputs/cvl/cv/modern/blue/en/ch/strings.toml",
                "outputs/cvl/cv/modern/blue/en/ch/typst/cv.typ",
            ]
        );
        assert_eq!(made[1].1, "locale = \"en-ch\"\n");
        assert_eq!(
            made[0].1,
            "[text]\nlang = \"en\"\nregion = \"CH\"\ndirection = \"ltr\"\n"
        );
        assert!(made[2].1.contains("modern/blue/en/ch/content.toml"));
    }

    #[test]
    fn a_file_in_the_sources_wins() {
        let made = generate(&sources(&[(
            "outputs/cvl/cv/modern/blue/en/ch/layout.toml",
            "own\n",
        )]));
        assert!(made.iter().all(|(p, _)| !p.ends_with("layout.toml")));
    }

    #[test]
    fn no_content_or_no_substyle_file_means_no_leaf() {
        let mut files = sources(&[("outputs/cvl/cv/modern/src/en/ch/content.toml", "")]);
        files.retain(|(p, _)| !p.ends_with("blue/en/ch/content.toml"));
        assert_eq!(generate(&files), []);
    }

    #[test]
    fn a_style_without_a_shape_is_left_alone() {
        let files = [
            ("outputs/cvl/cv/new/shared/en/ch/strings.toml", ""),
            ("outputs/cvl/cv/new/a/substyle.toml", ""),
            ("outputs/cvl/cv/new/a/en/ch/content.toml", ""),
        ];
        assert_eq!(generate(&files), []);
    }

    #[test]
    fn long_inputs_break_over_lines_at_120_columns() {
        let short = super::input_at(0, "#let a = ", "k", "/x", "");
        assert_eq!(short, "#let a = sys.inputs.at(\"k\", default: \"/x\")\n");
        let long = super::input_at(2, "a: ", "k", &"x".repeat(120), ",");
        assert_eq!(long.lines().count(), 4);
        assert!(long.ends_with("  ),\n"));
    }
}
