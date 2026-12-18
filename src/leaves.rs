//! The generated leaves of a style: `typst/cv.typ` or `typst/cl.typ`, `strings.toml` and `layout.toml`.
//!
//! A substyle is its `substyle.toml` plus its per-locale `content.toml`. Everything else a leaf
//! directory used to carry as boilerplate is made from the style's own template files, which are
//! data in the style's directory and travel with the style:
//!
//! * `<style>/leaf.typ.tmpl`: the engine entry point, `typst/<document>.typ` of every leaf;
//! * `<style>/shared/<language>/<country>/strings.toml`: the `strings.toml` of every leaf in that locale;
//! * `<style>/layout.toml.tmpl`, else `outputs/cvl/layout.toml.tmpl`: the `layout.toml` of every leaf,
//!   with the substyle's `layout.add.toml`, if it has one, appended after a blank line.
//!
//! A template holds the text as it reads in the finished file, with named placeholders
//! (`{{dir}}`, `{{substyle_dir}}`, `{{substyle}}`, `{{style}}`, `{{document}}`, `{{locale}}`,
//! `{{language}}`, `{{country}}`, `{{region}}`). An unknown placeholder is an error.
//! A `sys.inputs.at("key", default: "value")` that makes a line longer than [`WIDTH`] is broken
//! over lines by [`wrap_line`], as the Typst formatter did for the files this replaces.
//!
//! A file that exists in the sources is never replaced: a substyle that really differs may keep
//! its own file and it wins. `tests/leaves.rs` lists those.
//!
//! [`generate`] does no I/O. Its input is the repository-relative path and text of every source
//! file under `outputs/`; its output is the repository-relative path and text of every leaf file
//! that is missing from the sources. `build.rs` runs it over the files on disk and embeds the
//! result next to them; the same function can run at render time over any other file list. This
//! file is also compiled into `build.rs` (`#[path]`), so it uses only `std`.

use std::collections::{BTreeMap, BTreeSet};

/// The line width above which `sys.inputs.at(..)` is broken over several lines.
const WIDTH: usize = 120;

/// The default `layout.toml` template, for a style that has none of its own.
const DEFAULT_LAYOUT: &str = "outputs/cvl/layout.toml.tmpl";

/// The values a template can name.
struct Vars {
    pairs: Vec<(&'static str, String)>,
}

impl Vars {
    fn get(&self, name: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Whether `name` is made only of the characters a directory name of ours has: it ends up inside a Typst
/// string, so nothing that could end the string or climb out of the directory is allowed.
fn is_plain(name: &str, hyphen_and_digits: bool) -> bool {
    !name.is_empty()
        && name.bytes().all(|byte| {
            byte.is_ascii_lowercase()
                || (hyphen_and_digits && (byte.is_ascii_digit() || byte == b'-'))
        })
}

/// The text of `template` with every `{{name}}` replaced.
fn fill(template: &str, vars: &Vars, path: &str) -> Result<String, String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let end = after
            .find("}}")
            .ok_or_else(|| format!("{path}: `{{{{` is not closed"))?;
        let name = &after[..end];
        let value = vars
            .get(name)
            .ok_or_else(|| format!("{path}: unknown placeholder `{{{{{name}}}}}`"))?;
        out.push_str(value);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// A line with `sys.inputs.at("key", default: "value")` that is longer than [`WIDTH`], broken so that
/// the key and the default each have a line; any other line as it is.
fn wrap_line(line: &str) -> String {
    let (text, newline) = line
        .strip_suffix('\n')
        .map_or((line, ""), |text| (text, "\n"));
    if text.chars().count() <= WIDTH {
        return line.to_owned();
    }
    let call = "sys.inputs.at(";
    let Some(start) = text.find(call) else {
        return line.to_owned();
    };
    let head = &text[..start + call.len()];
    let Some((key, after)) = text[start + call.len()..].split_once(", default: ") else {
        return line.to_owned();
    };
    let Some(close) = after.find("\")") else {
        return line.to_owned();
    };
    let default = &after[..=close];
    let suffix = &after[close + 2..];
    let pad = " ".repeat(text.len() - text.trim_start().len());
    format!("{head}\n{pad}  {key},\n{pad}  default: {default},\n{pad}){suffix}{newline}")
}

/// Every leaf file that the sources leave out.
///
/// `sources` is the repository-relative path (`/` separated) and the text of every source file
/// under `outputs/`. A style takes part when it has `outputs/cvl/<document>/<style>/leaf.typ.tmpl`;
/// a substyle is a directory of the style that has a `substyle.toml`; it gets a leaf for each
/// locale the style has a `shared/<language>/<country>/strings.toml` for and in which it has a
/// `content.toml`. The result is sorted by path.
///
/// # Errors
///
/// A template that names a placeholder this module does not know, or leaves one open; a document, style,
/// substyle, language or country name with a character outside `[a-z0-9-]` (`[a-z]` for the locale).
pub fn generate(sources: &[(&str, &str)]) -> Result<Vec<(String, String)>, String> {
    let texts: BTreeMap<&str, &str> = sources.iter().copied().collect();
    let mut out: Vec<(String, String)> = Vec::new();
    for (path, template) in sources {
        // outputs/cvl/<document>/<style>/leaf.typ.tmpl
        let parts: Vec<&str> = path.split('/').collect();
        let ["outputs", "cvl", document, style, "leaf.typ.tmpl"] = parts[..] else {
            continue;
        };
        for (what, name) in [("document", document), ("style", style)] {
            if !is_plain(name, true) {
                return Err(format!("{path}: the {what} name {name:?} is not [a-z0-9-]"));
            }
        }
        let style_dir = format!("outputs/cvl/{document}/{style}");
        let layout_template = texts
            .get(format!("{style_dir}/layout.toml.tmpl").as_str())
            .or_else(|| texts.get(DEFAULT_LAYOUT));
        let substyles: BTreeSet<&str> = texts
            .keys()
            .filter_map(|p| {
                let rest = p.strip_prefix(&style_dir)?.strip_prefix('/')?;
                rest.strip_suffix("/substyle.toml")
                    .filter(|name| !name.contains('/'))
            })
            .collect();
        for (shared, strings) in &texts {
            // <style>/shared/<language>/<country>/strings.toml
            let Some(locale) = shared
                .strip_prefix(&style_dir)
                .and_then(|rest| rest.strip_prefix("/shared/"))
                .and_then(|rest| rest.strip_suffix("/strings.toml"))
            else {
                continue;
            };
            let Some((language, country)) = locale.split_once('/') else {
                continue;
            };
            for (what, name) in [("language", language), ("country", country)] {
                if !is_plain(name, false) {
                    return Err(format!("{shared}: the {what} {name:?} is not [a-z]"));
                }
            }
            for substyle in &substyles {
                if !is_plain(substyle, true) {
                    return Err(format!(
                        "{style_dir}/{substyle}: the substyle name is not [a-z0-9-]"
                    ));
                }
                let substyle_dir = format!("{style_dir}/{substyle}");
                let dir = format!("{substyle_dir}/{language}/{country}");
                if !texts.contains_key(format!("{dir}/content.toml").as_str()) {
                    continue;
                }
                let vars = Vars {
                    pairs: vec![
                        ("dir", dir.clone()),
                        ("substyle_dir", substyle_dir.clone()),
                        ("substyle", (*substyle).to_owned()),
                        ("style", style.to_owned()),
                        ("document", document.to_owned()),
                        ("locale", format!("{language}-{country}")),
                        ("language", language.to_owned()),
                        ("country", country.to_owned()),
                        ("region", country.to_ascii_uppercase()),
                    ],
                };
                let mut add = |name: String, text: String| {
                    let full = format!("{dir}/{name}");
                    if !texts.contains_key(full.as_str()) {
                        out.push((full, text));
                    }
                };
                let entry: String = fill(template, &vars, path)?
                    .split_inclusive('\n')
                    .map(wrap_line)
                    .collect();
                add(format!("typst/{document}.typ"), entry);
                add("strings.toml".to_owned(), (*strings).to_owned());
                if let Some(layout) = layout_template {
                    let mut text = fill(layout, &vars, path)?;
                    if let Some(extra) =
                        texts.get(format!("{substyle_dir}/layout.add.toml").as_str())
                    {
                        text.push('\n');
                        text.push_str(extra);
                    }
                    add("layout.toml".to_owned(), text);
                }
            }
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{Vars, fill, generate, wrap_line};

    const TEMPLATE: &str = "// {{substyle}}, {{locale}}\n#let a = sys.inputs.at(\"application\", default: \"/{{dir}}/content.toml\")\n";

    fn sources<'a>(extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        let mut files = vec![
            ("outputs/cvl/cv/modern/leaf.typ.tmpl", TEMPLATE),
            (
                "outputs/cvl/layout.toml.tmpl",
                "[text]\nlang = \"{{language}}\"\nregion = \"{{region}}\"\n",
            ),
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
        let made = generate(&sources(&[])).unwrap();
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
        assert_eq!(made[0].1, "[text]\nlang = \"en\"\nregion = \"CH\"\n");
        assert!(made[2].1.starts_with("// blue, en-ch\n"));
        assert!(
            made[2]
                .1
                .contains("/outputs/cvl/cv/modern/blue/en/ch/content.toml")
        );
    }

    #[test]
    fn a_layout_overlay_is_appended_after_a_blank_line() {
        let made = generate(&sources(&[(
            "outputs/cvl/cv/modern/blue/layout.add.toml",
            "[cv]\nx = 1\n",
        )]))
        .unwrap();
        assert_eq!(
            made[0].1,
            "[text]\nlang = \"en\"\nregion = \"CH\"\n\n[cv]\nx = 1\n"
        );
    }

    #[test]
    fn a_file_in_the_sources_wins() {
        let made = generate(&sources(&[(
            "outputs/cvl/cv/modern/blue/en/ch/layout.toml",
            "own\n",
        )]))
        .unwrap();
        assert!(made.iter().all(|(p, _)| !p.ends_with("layout.toml")));
    }

    #[test]
    fn no_content_or_no_substyle_file_means_no_leaf() {
        let mut files = sources(&[("outputs/cvl/cv/modern/src/en/ch/content.toml", "")]);
        files.retain(|(p, _)| !p.ends_with("blue/en/ch/content.toml"));
        assert_eq!(generate(&files).unwrap(), []);
    }

    #[test]
    fn a_style_without_a_template_makes_nothing_here() {
        let mut files = sources(&[]);
        files.retain(|(p, _)| !p.ends_with("leaf.typ.tmpl"));
        assert_eq!(generate(&files).unwrap(), []);
    }

    #[test]
    fn names_that_could_leave_a_typst_string_are_refused() {
        for bad in [
            "outputs/cvl/cv/modern/a\"b/substyle.toml",
            "outputs/cvl/cv/modern/A/substyle.toml",
            "outputs/cvl/cv/modern/a_b/substyle.toml",
        ] {
            let files = sources(&[(bad, "")]);
            let error = generate(&files).unwrap_err();
            assert!(error.contains("substyle name"), "{bad}: {error}");
        }
        let mut files = sources(&[]);
        files.push(("outputs/cvl/cv/modern/shared/e\"n/ch/strings.toml", ""));
        assert!(generate(&files).unwrap_err().contains("language"));
        let mut files = sources(&[]);
        files.push(("outputs/cvl/cv/mod\"ern/leaf.typ.tmpl", TEMPLATE));
        assert!(generate(&files).unwrap_err().contains("style name"));
        // The names in use are fine.
        assert!(generate(&sources(&[])).is_ok());
    }

    #[test]
    fn an_unknown_placeholder_is_an_error() {
        let vars = Vars { pairs: vec![] };
        let error = fill("a {{nope}} b", &vars, "t.tmpl").unwrap_err();
        assert!(error.contains("nope"), "{error}");
        assert!(fill("a {{ b", &vars, "t.tmpl").is_err());
    }

    #[test]
    fn long_inputs_break_over_lines_at_120_columns() {
        let short = "#let a = sys.inputs.at(\"k\", default: \"/x\")\n";
        assert_eq!(wrap_line(short), short);
        let long = format!(
            "  a: sys.inputs.at(\"k\", default: \"{}\"),\n",
            "x".repeat(120)
        );
        let wrapped = wrap_line(&long);
        assert_eq!(wrapped.lines().count(), 4);
        assert!(wrapped.starts_with("  a: sys.inputs.at(\n    \"k\",\n    default: \"x"));
        assert!(wrapped.ends_with("  ),\n"));
    }
}
