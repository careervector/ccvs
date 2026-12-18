# Document styles and rendered gallery

`outputs/cvl/` owns the approved general documents and their showcase outputs. Private
source evidence stays in `inputs/interviews/`; concrete applications stay in
`opportunities/`. Harvard and Cluster both show the approved showcase: they share
the Harvard pages 2–4 and differ only in the first page, chronological in
Harvard and grouped under a finance-and-AI summary in Cluster. The displayed
name/contact come from the approved public profile.

## Full structure

The hierarchy is **document → style → substyle → language → country**.

```text
outputs/cvl/
├── ../../inputs/profile.toml            # approved render identity
├── ../../inputs/assets/                 # approved shared profile assets
├── shared/                              # each family's chosen sharing
│   ├── harvard/{defaults.toml,style.typ,application.typ,style.toml}
│   ├── cluster/defaults.toml
│   ├── modern/defaults.toml
│   └── onepager/defaults.toml
├── cv/
│   ├── harvard/
│   │   ├── style.toml, contract.toml, scaffold.toml
│   │   ├── content/{de,en}/ch/wording.toml
│   │   ├── src/                         # Harvard's renderers (entries.typ renders the wording's pages)
│   │   ├── d-plus/{de,en}/ch/<leaf>     # default
│   │   ├── standard/{de,en}/ch/<leaf>
│   │   ├── compact/{de,en}/ch/<leaf>
│   │   ├── aligned/{de,en}/ch/<leaf>
│   │   └── timeline/{de,en}/ch/<leaf>   # copy of D+ until designed
│   ├── cluster/
│   │   ├── style.toml, contract.toml, scaffold.toml, layout.typ
│   │   ├── content/{de,en}/ch/wording.toml
│   │   └── {d-plus,standard,middle-three,middle-three-spaced,timeline}/{de,en}/ch/<leaf>
│   ├── modern/
│   │   ├── style.toml, contract.toml, scaffold.toml, layout.typ
│   │   ├── content/{de,en}/ch/wording.toml
│   │   └── {standard,oval-competencies,blue,centred,oval-right}/{de,en}/ch/<leaf>
│   └── onepager/
│       ├── style.toml, contract.toml, scaffold.toml, layout.typ
│       ├── content/{de,en}/ch/wording.toml
│       └── {standard,blue}/{de,en}/ch/<leaf>
└── cl/
    ├── harvard/
    │   ├── style.toml, contract.toml, scaffold.toml, src/
    │   ├── content/{de,en}/ch/wording.toml
    │   ├── left-rule/{de,en}/ch/<leaf>
    │   └── frame/{de,en}/ch/<leaf>
    └── {slot-2,slot-3,slot-4}/style.toml # empty style slots

Each substyle directory also has substyle.toml. Empty substyle slots appear
only in their style.toml and have no directory.
Each <leaf> is what git keeps of it plus what the crate generates:
```text
├── content.toml                         # wording reference, metadata, exceptions (in git)
├── strings.toml                         # generated: the style's shared/<language>/<country>/strings.toml
├── layout.toml                          # generated: the locale's text settings
├── typst/{cv|cl}.typ                     # generated: engine entry point with input defaults
├── pdf/{cv-N|cl}.pdf                     # checked-in outputs
└── preview/*.png                        # actual rendered pages
```

The generated files are not committed. `src/leaves.rs` fills the style's own template files:

| File | Makes |
| --- | --- |
| `<style>/leaf.typ.tmpl` | `typst/<document>.typ` of every leaf (named placeholders such as `{{dir}}`, `{{substyle}}`, `{{language}}`) |
| `<style>/shared/<language>/<country>/strings.toml` | `strings.toml` of every leaf in that locale |
| `<style>/layout.toml.tmpl`, else `layout.toml.tmpl` in this directory | `layout.toml` of every leaf |
| `<style>/<substyle>/layout.add.toml` | optional: appended to that substyle's `layout.toml` (Cluster D+ and timeline: the entry spacing) |

`build.rs` embeds the result next to the other text files, so `ccvs::file` returns it, and
`ccvs::generate_leaves` makes it for any file list (the showcase renderer uses it). A style that has
substyles must have its `leaf.typ.tmpl` (a test fails otherwise). A committed file in a leaf
directory wins over the generated one; the allowlist `OVERRIDES` in `tests/leaves.rs` names those
(none today). `tests/leaves.sha256` holds the sha256 of every generated file; a change to a template or
the generator that alters a leaf fails `cargo test` until the manifest is blessed
(`CCVS_BLESS_LEAVES=1 cargo test --test leaves`) and committed with it.

There is no universal `src/`, column layout, font, shape or paragraph model.
Each style owns these choices. A substyle varies a design within its parent;
`frame` and `left-rule` belong to Harvard. The optional `.agent/typst/document.typ` adapter only applies
explicit settings; a style can use its own Typst setup instead.

## Where to edit wording

| Change | File |
| --- | --- |
| Text shared by a style's substyles | `<style>/content/<language>/<country>/wording.toml` |
| A wording exception for one substyle | Its leaf's `content.toml` |
| A tailored private application | Its opportunity's `application.toml` |

Every leaf names its shared source under `[wording].source`. Sharing stays
inside the same document/style/language/country. Harvard, Cluster, Modern and Onepager each own
independent wording; CV and letter sources are separate.
Nested fields merge, while arrays replace whole arrays. Private opportunity
records remain self-contained. See [the interface](../../.agent/docs/styles.md)
for the exact source and override rules.

## What ships

| Style | CV substyles | CL substyles | Font | Locale / paper | CV pages | CL pages |
| --- | --- | --- | --- | --- | --- | --- |
| Harvard | d-plus, standard, compact, aligned, timeline | frame, left-rule | Archivo | de-ch / en-ch, portrait A4 | 2, 3, 4 | 1 |
| Cluster | d-plus, standard, middle-three, middle-three-spaced, timeline | — | Archivo | de-ch / en-ch, portrait A4 | 2, 3, 4 | — |
| Modern | standard, oval-competencies, blue, centred, oval-right | — | Archivo | de-ch / en-ch, portrait A4 | 2 | — |
| Onepager | standard, blue | — | Archivo | de-ch / en-ch, portrait A4 | 1 | — |

Substyles are listed in order; the first is each style's default.
This produces **78 registered PDFs / 208 pages**. The
[cluster CV](cv/cluster/README.md) pairs a grouped first page with the
unchanged Harvard D+ pages 2–4. [Onepager](cv/onepager/README.md) sets a
selection on one page; [Modern](cv/modern/README.md) sets the same design
across two pages with up to four bullets per entry and an engagement section.
Both ship a red `standard` and a blue `blue` substyle, Modern also a blue
`centred` (centred header, oval portrait above the name) and `oval-right`
(centred header, summary from the left margin, larger oval portrait on the right)
and `oval-competencies` (oval-right with up to seven competencies, chosen per
application, as one dotted line below the summary, and three projects and
three engagement entries picked per application on page 2); their showcase
shows the owner's CV like Harvard and Cluster. Harvard and Cluster
`timeline` are copies of their default substyle until designed. The defaults are Harvard D+ for
CV and Harvard frame for CL. All styles declare their page presets;
Harvard's station and five-line-summary contracts apply only to Harvard.

Each document offers four styles with five substyles each. Like save slots
in a game, positions without a design yet are kept as named slots
(`slot-<n>`): they hold the grid's order and render nothing until a new
design fills them. `bash ./cv list-styles` shows the grid with its designed
styles, its slots and the defaults.

## Compare the designs

These thumbnails are actual first pages of the English Swiss PDFs. Open a PDF
for full-resolution pages. All shipped styles use portrait A4.

| Family / substyle | CV | Cover letter |
| --- | --- | --- |
| harvard / d-plus + frame (defaults) | [![D+ preview](cv/harvard/d-plus/en/ch/preview/cv-4-1.png)](cv/harvard/d-plus/en/ch/pdf/cv-4.pdf) | [![Letter preview](cl/harvard/frame/en/ch/preview/cl-1.png)](cl/harvard/frame/en/ch/pdf/cl.pdf) |
| harvard / standard + left-rule | [![CV preview](cv/harvard/standard/en/ch/preview/cv-4-1.png)](cv/harvard/standard/en/ch/pdf/cv-4.pdf) | [![Letter preview](cl/harvard/left-rule/en/ch/preview/cl-1.png)](cl/harvard/left-rule/en/ch/pdf/cl.pdf) |
| harvard / compact | [![CV preview](cv/harvard/compact/en/ch/preview/cv-4-1.png)](cv/harvard/compact/en/ch/pdf/cv-4.pdf) | — |
| cluster / d-plus | [![Cluster preview](cv/cluster/d-plus/en/ch/preview/cv-4-1.png)](cv/cluster/d-plus/en/ch/pdf/cv-4.pdf) | — |

## Selection and defaults

The engine discovers `style.toml`, selects substyle/locale/pages, supplies
application/profile/configuration inputs, compiles the entry point, and verifies
the selected contract. That interface is the common denominator.

Records use `options.cv_style`, `options.cl_style`, `options.cv_substyle`,
`options.cl_substyle`, `options.language`, `options.pages` and optional
`options.cl_pages`, `options.cv_paper` and `options.cl_paper`. A missing
selection, or the reserved name `default`, uses the manifest's default style
and that style's first substyle. The shipped renderers merge
**family defaults → substyle → locale layout → selected paper preset**.
Language and paper are separate decisions; the engine imposes no
country-to-paper mapping.

Harvard, Cluster, Modern and Onepager currently support A4. `--paper` selects a supported paper
without changing folders;
nondefault papers add their name to the PDF filename, preserving the default
showcase. Unsupported choices fail instead of shrinking text or adding pages.

```sh
bash ./cv build-cv en-ch 4 --style harvard --substyle d-plus
bash ./cv build-cv en-ch 4 --style cluster --substyle d-plus
bash ./cv build-cl en-ch --style harvard --substyle frame
bash ./cv build-cv de-ch 4 --style harvard --substyle standard --paper a4
bash ./cv list-documents
bash ./cv list-styles
bash ./cv compare harvard/d-plus cluster/d-plus
```

Use [the style-creation skill](../../.agent/skills/ccvl-style/SKILL.md),
[the interface](../../.agent/docs/styles.md), and
[the Typst defaults audit](../../.agent/docs/typst-defaults.md) for new designs.
Reusable changes originate in ccvl and merge into applications; private
research, evidence and tailored wording remain downstream.

## Reproduce the gallery

On a development/CI host with the published ccvl runtime, Poppler and jq:

```sh
bash ./cv build
bash .agent/scripts/render-previews.sh
bash ./cv public-check
```

The script enumerates registered outputs and renders changed PDFs at 96 dpi
into their adjacent `preview/` directory. Unchanged PDFs reuse previews when
the rasterizer and rendering settings match and every image is intact; local
cache records live in `.agent/cache/previews/`. It consumes the actual PDFs; it does not
invent mockups. Inspect every changed page at full resolution as well as in
this comparison; `bash ./cv compare` renders any variants side by side into
one review PDF ([guide](../../.agent/docs/compare.md)). A shorter PDF's surplus page previews are removed after a
successful refresh. Remove obsolete previews if entire page presets are removed.
