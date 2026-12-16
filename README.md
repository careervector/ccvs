# ccvs

<!-- ccid:security:begin (rendered by ccid render; do not edit by hand) -->
**Security and dependencies:** watched by Renovate (with OSV vulnerability alerts); an update is merged only when its tests pass. See the [security policy](SECURITY.md).
<!-- ccid:security:end -->

The CareerVector style library: style catalogue, contracts, Typst templates and
style assets, split out of `ccvl` with their git history. It is published on
crates.io as [`ccvs`](https://crates.io/crates/ccvs). Until 0.1.6 it was published as `cvst`; the name follows
the CareerVector family (`ccv` plus `s` for styles).

## Layout

- `outputs/<document>/<style>/` — style trees with `contract.toml`, `scaffold.toml`,
  `style.toml`, substyles, Typst sources, content records and the checked-in showcase.
  Four styles carry a contract: `cvl/cv/{cluster,harvard,modern,onepager}`,
  `cvl/cl/harvard`, and a header-only `scaffold` for audio, chatbot, flyers,
  portfolios, presentations, videos and web.
- `.agent/typst/` — shared Typst templates (fonts come from ctyp's `document-fonts`).
- `src/` — the Rust crate: `catalogue()`, `Style::contract()`, `load_contract()`,
  `validate_contract()`, `normalize_locale()`, plus `file()`/`files()` for the embedded
  text files.

Packaging: the crate embeds the text files (TOML, Typst, Markdown, JSON, TXT), about
100 KB. Binary assets (showcase PDF and PNG renders) stay in the repository
and are not published; fonts come from ctyp's `document-fonts`. `STYLES_ROOT` is
the crate's source directory, so the binary files are only there in a repository
checkout. The directory layout is also what an npm or JSR package would ship; that
package is not published.

## Showcase

The styles are shown with the owner's real CV and cover letter. That content
(the `content.toml` and `wording.toml` records, the Harvard entries, the cluster
drafts and the rendered previews) is part of the library on purpose and ships
in the crate. It is not test data to be replaced. See `AGENTS.md`.

## Users

`ccvl` depends on ccvs (feature `core`, also pulled in by `render` and `doc`) and hands the
styles to every product through its `styles` module. CareerVector (CLI, TUI, web) depends only on
ccvl and carries no copy: `cv init` and `cv update` write these trees, the owner's showcase CV
included, into the user's workspace.

## Canonical home

ccvs is the canonical home of style contract validation (`validate_contract`) and of
the styles. Dependencies use caret ranges; nothing is vendored or pinned.

## Tests

`cargo test` loads and validates every style contract in the catalogue and checks that the
engine package files are embedded.

## Licence

FSL-1.1-ALv2, see `LICENSE.md`.

## Rendering the showcase

`cargo run --release --example render -- [filter ...]` renders the leaves through ctyp (the
products' engine: document fonts, correspondence packages, `@local/ccvl` from `.agent/typst`) and
writes each leaf's `pdf/` and `preview/` (PNG, 144 dpi). A filter is part of a leaf path below
`outputs/cvl/` (`modern`, `modern/blue`, `cv/harvard/d-plus/en`); none renders every leaf. The
leaves read the owner's profile and signature from `inputs/` (`profile.toml`,
`assets/images/signatures/signature.png`), which is git-ignored: copy it from the owner's
CareerVector workspace.

## Showcase site

`node .agent/site/build.mjs` builds the public showcase at <https://ccvs.corbet.ch> from the
rendered PDFs and previews under `outputs/cvl` into `target/site`; `wrangler deploy` in that
directory publishes it as the Worker `ccvs`. Pages: the catalogue at <https://ccvs.corbet.ch>, a
style at `<style>.ccvs.corbet.ch`, a substyle at `<substyle>.<style>.ccvs.corbet.ch` (also as paths:
`/<style>/`, `/<style>/<substyle>/`). The Worker's only route is `ccvs.corbet.ch`; the nested names
reach it through the Frankfurt edge (workloads `brh-fra-k8s/edge`, DNS in infra `cloud/tofu/cf-fra`).
A new style needs a pair of names there (certificate `ccvs-edge` and `edge_names`); a new substyle
needs nothing. The Worker and its custom domain are declared by the `wrangler.toml` that
`build.mjs` generates.

<https://ccvs.corbet.ch/compare/> shows any substyles side by side, page by page, in either
language; the query string holds the comparison (`?v=modern/blue,harvard/d-plus:cv-3&l=en`), so a
comparison is a link. Asset URLs carry a content hash, so a new render shows on reload.

`.agent/site/publish.sh [filter ...]` is one round of the style loop: it refuses uncommitted
changes, renders the selected leaves, commits and pushes the renders, builds the site and deploys
it.
