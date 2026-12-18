// Harvard CV entries renderer. The entries are data: every locale keeps its pages in
// `content/<language>/ch/wording.toml` (`[[cv.pages]]`), and `entries-<language>.typ` binds
// this renderer to them. Page 1 is the chronological opening; pages 2-4 are the
// continuation, which the cluster style reuses after its own first page.
//
// Entry text is Typst markup without code: `{{Name}}` marks an employer or product name
// (the `brand` box) and `*text*` is bold. A `#` is rejected so that wording never runs code.

#let inline(raw, brand) = {
  assert("#" not in raw, message: "wording is Typst markup without code; found # in: " + raw)
  let parts = ()
  let last = 0
  for hit in raw.matches(regex("\{\{(.*?)\}\}")) {
    parts.push(eval(raw.slice(last, hit.start), mode: "markup"))
    parts.push(brand(eval(hit.captures.at(0), mode: "markup")))
    last = hit.end
  }
  parts.push(eval(raw.slice(last), mode: "markup"))
  parts.join()
}

// One full entry: heading, optional subheading, bullets, each followed by its gap.
#let render-entry(cv, entry) = {
  let (brand, cv-b, cv-gap, cv-h, cv-s) = cv
  let text-of(raw) = inline(raw, brand)
  cv-h(text-of(entry.heading))
  cv-gap(if entry.type == "competency" { "competency_heading_after_pt" } else { "heading_after_pt" })
  if "subheading" in entry {
    let fill = entry.at("subheading_fill", default: none)
    if fill == none {
      cv-s(text-of(entry.subheading))
    } else {
      cv-s(min-fill: fill.at(0), target-fill: fill.at(1), text-of(entry.subheading))
    }
    cv-gap("subheading_after_pt")
  }
  for (index, bullet) in entry.bullets.enumerate() {
    if index > 0 { cv-gap("bullet_after_pt") }
    cv-b(text-of(bullet))
  }
}

// One block of a page: headings, compact lines and entries, with the entry gap between
// two consecutive entries or lines.
#let render-block(cv, group) = {
  let (brand, cv-compact-heading, cv-entry-gap, cv-hu, cv-spacious-heading, cv-strings) = cv
  block(breakable: false)[
    #let previous = none
    #for item in group.items {
      if item.kind in ("entry", "line") and previous in ("entry", "line") { cv-entry-gap() }
      if item.kind == "heading" {
        let title = [#cv-strings.at(item.key)]
        if item.style == "compact" { cv-compact-heading(title) } else { cv-spacious-heading(title) }
      } else if item.kind == "line" {
        cv-hu(inline(item.text, brand))
      } else {
        render-entry(cv, item)
      }
      previous = item.kind
    }
  ]
}

#let render-page(cv, page) = {
  let (cv-pagebreak, cv-strings, cv-superheading) = cv
  if page.number > 1 { cv-pagebreak() }
  if "superheading" in page { cv-superheading([#cv-strings.at(page.superheading)]) }
  for group in page.blocks { render-block(cv, group) }
}

// The three entry points of a locale, bound to its `cv` wording table.
#let make-entries(wording) = {
  let render-opening(cv) = render-page(cv, wording.pages.first())
  let render-continuation(cv) = {
    for page in wording.pages.slice(1) {
      if cv.cv-pages >= page.number { render-page(cv, page) }
    }
  }
  let render-entries(cv) = [
    #render-opening(cv)

    #render-continuation(cv)
  ]
  (render-opening: render-opening, render-continuation: render-continuation, render-entries: render-entries)
}
