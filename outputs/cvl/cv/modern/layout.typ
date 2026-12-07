// Modern CV renderer: the Onepager design set across two A4 pages. A two-column
// header (name, headline, contact rows and summary beside an optional
// application photo) is followed by optional skills, experience, education,
// project and engagement sections. Experience keeps the Onepager groups (title,
// "organisations | period" line, stations below); each station and each
// project or engagement entry carries one to `max_bullets` bullets. The core
// competencies appear either as a section (`skills`) or, with
// `competencies_placement = "summary"`, as one plain line of at most
// `max_competencies` items directly below the summary (`competencies`). Content
// flows across the pages; the selected page count is an exact contract. An
// empty scaffold prints the header and the compact header on each further page.
#import "@local/ccvl:1.0.0": (
  apply-document-settings, asset, load-application, load-profile, measured-content-line, measured-paragraph,
  paper-settings, resolve-paper, wrap-exact,
)

// Engine helpers run inside the package; this reader resolves workspace paths here.
#let read-project(path) = read(path, encoding: none)

#let render(
  application-path: none,
  profile-path: none,
  strings-path: none,
  substyle-path: none,
  defaults-path: none,
  layout-path: none,
  paper-input: "",
  pages: 2,
) = {
  let style = toml("style.toml")
  assert(
    pages in style.pages,
    message: "Modern supports " + style.pages.map(str).join(", ") + " pages; requested " + str(pages),
  )
  let application = load-application(application-path, read: read-project)
  let cv = application.cv
  let strings = toml(strings-path)
  let (profile, localized-profile) = load-profile(profile-path, read: read-project)
  let localized = localized-profile.at(strings.locale)
  let paper = resolve-paper(
    style,
    strings.locale,
    requested: paper-input,
    recorded: application.options.at("cv_paper", default: none),
  )
  let settings = paper-settings((toml(defaults-path), toml(substyle-path), toml(layout-path)), paper)
  let design = settings.modern
  assert(application.options.language == strings.locale, message: "Modern locale mismatch")
  assert(application.options.pages == pages, message: "The Modern record must select the rendered page count")
  let headline = cv.at("headline", default: "").trim()
  let summary-text = cv.at("summary", default: "").trim()
  let portrait-path = cv.at("portrait_path", default: "").trim()
  let skills = cv.at("skills", default: ())
  // Competencies below the summary: chosen per application, at most
  // max_competencies (7) short items, joined by a middle dot.
  assert(
    design.competencies_placement in ("section", "summary"),
    message: "competencies_placement is section or summary",
  )
  let competencies = cv.at("competencies", default: ()).map(item => item.trim())
  let summary-competencies = design.competencies_placement == "summary"
  if summary-competencies {
    assert(
      design.header_align in ("center", "center-right"),
      message: "Competencies below the summary need header_align center or center-right",
    )
    assert(
      competencies.len() <= design.max_competencies,
      message: "At most "
        + str(design.max_competencies)
        + " competencies below the summary; found "
        + str(competencies.len()),
    )
    for item in competencies {
      assert(item != "", message: "A competency cannot be empty")
      assert(
        design.competencies_separator not in item,
        message: "A competency cannot contain the separator " + design.competencies_separator + ": " + item,
      )
    }
  }
  // The section shows `skills` only where the competencies are not in the header.
  let skills = if summary-competencies { () } else { skills }
  let competencies = if summary-competencies { competencies } else { () }
  let experience = cv.at("experience", default: ())
  let education = cv.at("education", default: ())
  let projects = cv.at("projects", default: ())
  let engagement = cv.at("engagement", default: ())
  let ids = ()
  for entry in experience + education + projects + engagement {
    assert(entry.id not in ids, message: "Each entry must have a unique ID")
    ids.push(entry.id)
  }
  // Experience, project and engagement entries carry one to max_bullets bullets;
  // education entries may omit them.
  for entry in experience + projects + engagement {
    let bullets = entry.at("bullets", default: ())
    assert(bullets.len() >= 1, message: "An entry needs at least one bullet: " + entry.id)
    assert(
      bullets.len() <= design.max_bullets,
      message: "At most " + str(design.max_bullets) + " bullets per entry: " + entry.id,
    )
  }
  // Stations show the same number of bullets, so the experience reads evenly.
  if design.uniform_station_bullets and experience.len() > 1 {
    let counts = experience.map(entry => entry.bullets.len())
    assert(
      counts.all(count => count == counts.first()),
      message: "Every experience station needs the same number of bullets; found " + counts.map(str).join(", "),
    )
  }
  for entry in education {
    assert(
      entry.at("bullets", default: ()).len() <= design.max_bullets,
      message: "At most " + str(design.max_bullets) + " bullets per entry: " + entry.id,
    )
  }
  // Projects and engagement may hold a pool of entries; `project_ids` and
  // `engagement_ids` pick the ones that fit the application, in their order.
  // Without a selection every entry prints. `max_projects` and
  // `max_engagement` (0: no limit) cap what a substyle prints.
  let select(pool, key, label, maximum) = {
    let chosen = if key in cv {
      let picked = ()
      for id in cv.at(key) {
        let entry = pool.find(entry => entry.id == id)
        assert(entry != none, message: key + " names an unknown " + label + ": " + id)
        assert(id not in picked.map(entry => entry.id), message: key + " names " + id + " twice")
        picked.push(entry)
      }
      picked
    } else { pool }
    assert(
      maximum == 0 or chosen.len() <= maximum,
      message: "At most "
        + str(maximum)
        + " "
        + label
        + " entries in this substyle; found "
        + str(chosen.len())
        + ": choose the fitting ones with "
        + key,
    )
    chosen
  }
  let projects = select(projects, "project_ids", "project", design.max_projects)
  let engagement = select(engagement, "engagement_ids", "engagement", design.max_engagement)
  let experience-ids = experience.map(entry => entry.id)
  let grouped-ids = ()
  let groups = cv.at("experience_groups", default: ())
  for group in groups {
    assert(group.title.trim() != "", message: "An experience group needs a visible title")
    assert(group.organisations.trim() != "", message: "An experience group needs its organisations")
    assert(group.period.trim() != "", message: "An experience group needs a visible period")
    assert(group.entry_ids.len() >= 1, message: "An experience period needs at least one station")
    assert(
      type(group.at("new_page", default: false)) == bool,
      message: "An experience group's new_page is true or false",
    )
    let positions = ()
    for id in group.entry_ids {
      assert(id in experience-ids, message: "An experience group references an unknown station")
      assert(id not in grouped-ids, message: "A station cannot occur in two experience groups")
      grouped-ids.push(id)
      positions.push(experience-ids.position(value => value == id))
    }
    assert(
      positions == range(positions.first(), positions.first() + positions.len()),
      message: "Grouped experience stations must retain their existing consecutive order",
    )
  }
  assert(grouped-ids == experience-ids, message: "Every experience station must appear once under its group, in order")
  // An optional page break before one section lets a record decide where page 2 starts.
  let page-break-before = cv.at("page_break_before", default: "")
  assert(
    page-break-before in ("", "experience", "education", "projects", "engagement"),
    message: "page_break_before names experience, education, projects, engagement or nothing",
  )
  // Every further page opens with the compact header, so it starts where the
  // record says: one `new_page` group or `page_break_before` per further page.
  let explicit-breaks = (
    groups.filter(group => group.at("new_page", default: false)).len() + if page-break-before != "" { 1 } else { 0 }
  )
  let has-content = (
    cv.at("headline", default: "").trim() != ""
      or cv.at("summary", default: "").trim() != ""
      or (skills + competencies + groups + education + projects + engagement).len() > 0
  )
  assert(
    not has-content or explicit-breaks == pages - 1,
    message: "Modern starts each further page explicitly: set new_page on one group or page_break_before ("
      + str(pages - 1)
      + " needed, "
      + str(explicit-breaks)
      + " set)",
  )
  set document(title: strings.document_title + " | " + profile.name, author: (profile.name,))
  show: apply-document-settings.with(settings)
  set text(hyphenate: false)
  show link: it => text(fill: rgb(settings.accents.link), it)

  let row(id, kind, body) = measured-content-line(
    id,
    kind,
    body,
    (
      "modern-headline": 40,
      "modern-section": 8,
      "modern-heading": 8,
      "modern-role": 35,
      "modern-bullet": 65,
      "modern-skill": 75,
      "modern-competencies": 5,
      "modern-period": 8,
      "modern-group": 8,
    ).at(kind),
    90,
    100,
  )
  let rule() = block(
    width: 100%,
    height: design.rule_width_pt * 1pt,
    fill: rgb(design.rule_color),
    above: 0pt,
    below: 0pt,
  )
  // Flexible spacing: each page shares its remaining height out between these
  // points in proportion to their weights, so both pages end at the bottom
  // margin. Weak spacing is dropped at the top of a page.
  let stretch(weight) = if design.fill_pages and weight > 0 { v(weight * 1fr, weak: true) }
  // Every section heading sits between two rules: rule, heading, rule.
  let primary-contacts = (
    link("mailto:" + profile.email)[#profile.email],
    if profile.phone-label != none and profile.phone-href != none { link(profile.phone-href)[#profile.phone-label] },
    if cv.at("location", default: "") == "" { profile.location } else { cv.location },
    link(profile.linkedin)[LinkedIn],
    link(profile.website)[Web],
  ).filter(item => item != none)
  let secondary-contacts = (
    if cv.at("languages", default: "") == "" { profile.languages } else { cv.languages },
    localized.nationality-and-permit,
    localized.availability,
  ).filter(item => item != none)
  let contact-row(items, fill: black) = text(
    size: design.contact_size_pt * 1pt,
    fill: fill,
    box(items.join(
      h(design.contact_separator_gap_pt * 1pt)
        + text(fill: rgb(design.secondary_color), "|")
        + h(design.contact_separator_gap_pt * 1pt),
    )),
  )
  // Compact header at the top of every further page: name and headline on one
  // line, the primary contact row below. A marker before the break proves the
  // previous page did not overflow, so the header really opens the page.
  let continuation-header() = block(width: 100%, breakable: false)[
    #set align(if design.header_align == "left" { left } else { center })
    #text(
      size: design.continuation_name_size_pt * 1pt,
      weight: "bold",
      fill: rgb(design.name_color),
      top-edge: "bounds",
      profile.name,
    )
    #if headline != "" {
      h(design.continuation_headline_gap_pt * 1pt)
      text(size: design.headline_size_pt * 1pt, weight: "medium", fill: rgb(design.secondary_color), headline)
    }
    #v(design.contact_gap_pt * 1pt)
    #contact-row(primary-contacts)
    #v(design.continuation_after_pt * 1pt)
  ]
  let next-page() = {
    context {
      let current = here().page()
      assert(
        current < pages,
        message: "Modern overflows before page " + str(current + 1) + " starts: shorten that page; keep the type sizes",
      )
    }
    // Part of the page's remaining height may stay free at its foot, so the
    // stations need not spread apart to fill it.
    // Not weak: weak spacing would be dropped before the break.
    if design.fill_pages and design.page_end_stretch > 0 { v(design.page_end_stretch * 1fr) }
    pagebreak()
    continuation-header()
  }
  // The first section follows the header at the fixed summary_after_pt, so
  // the summary has the same room above and below; later sections take the
  // section gap plus their share of the page's remaining height.
  let section(title, id, first: false) = {
    let opens-page = id == page-break-before
    if opens-page { next-page() }
    // The section after the competencies takes their own (smaller) share, so
    // the centred competencies keep compact, equal room above and below.
    if not first and not opens-page {
      stretch(if id == "experience" and skills.len() > 0 { design.skills_stretch } else { design.section_stretch })
    }
    block(width: 100%, breakable: false, sticky: true)[
      #v(
        if first {
          if design.header_align == "center-right" { design.side_summary_before_pt - 1 } else if (
            design.header_align == "center"
          ) { design.centered_summary_gap_pt - 1 } else { design.summary_after_pt }
        } else if opens-page { 0 } else { design.section_before_pt }
          * 1pt,
      )
      #move(dy: design.heading_shift_pt * 1pt)[
        #rule()
        #v(design.rule_gap_pt * 1pt)
        #row(id, "modern-section", text(
          size: design.section_size_pt * 1pt,
          weight: "bold",
          fill: rgb(design.section_color),
          title,
        ))
        #v(design.rule_gap_pt * 1pt)
        #rule()
      ]
      #v(design.section_after_pt * 1pt)
    ]
  }
  let bullet-mark = box(width: 10.5pt, height: 7.35pt, align(horizon, align(center, polygon(
    fill: black,
    (0pt, 0pt),
    (4.41pt, 2.75625pt),
    (0pt, 5.5125pt),
  ))))
  // A bullet list: one measured line per bullet.
  let bullet-list(entry) = {
    for (index, bullet) in entry.at("bullets", default: ()).enumerate() {
      if index > 0 { v(design.bullet_list_gap_pt * 1pt) }
      grid(
        columns: (design.bullet_indent_pt * 1pt, 1fr),
        gutter: 0pt,
        bullet-mark, row(entry.id + ".bullet." + str(index + 1), "modern-bullet", bullet),
      )
    }
  }
  // Eraneos-style line: the organisation part through the separator in the
  // label weight, followed by the role or period in regular weight.
  let labelled(label, rest) = text(
    size: design.station_size_pt * 1pt,
    text(weight: design.station_label_weight, label + " |") + " " + rest,
  )
  // Experience stations: an optional "organisation, place | role" heading and
  // its bullets. Stations without a heading continue the group's bullet list.
  let stations(values) = {
    for (index, entry) in values.enumerate() {
      let heading = entry.at("heading", default: "")
      if index > 0 {
        v((if heading == "" { design.bullet_list_gap_pt } else { design.subentry_gap_pt }) * 1pt)
        if heading != "" { stretch(design.station_stretch) }
      }
      // Each station is its own block at page level, so a group can continue on
      // the next page between stations and the flexible spacing reaches the page.
      block(
        width: 100%,
        breakable: false,
        inset: (left: design.subentry_inset_mm * 1mm),
        above: if index == 0 { 0pt } else { auto },
      )[
        #if heading != "" {
          let parts = heading.split(" | ")
          assert(parts.len() == 2, message: "A station heading needs one ' | ' separator: " + entry.id)
          row(entry.id + ".heading", "modern-heading", labelled(parts.first(), parts.last()))
          v(design.station_bullet_gap_pt * 1pt)
        }
        #bullet-list(entry)
      ]
    }
  }
  // Education, project and engagement entries: heading (with an optional link),
  // a secondary role line and optional bullets.
  let entries(values, gap: design.entry_gap_pt) = {
    for (index, entry) in values.enumerate() {
      if index > 0 {
        v(gap * 1pt)
        stretch(design.entry_stretch)
      }
      block(width: 100%, breakable: false)[
        #let heading = text(
          size: design.heading_size_pt * 1pt,
          weight: design.heading_weight,
          entry.heading,
        )
        #if entry.at("url", default: "") != "" {
          heading += text(size: design.project_link_size_pt * 1pt)[
            #h(6pt)#link(entry.url, entry.link_label)
          ]
        }
        #row(entry.id + ".heading", "modern-heading", heading)
        #v(design.role_gap_pt * 1pt)
        #row(entry.id + ".role", "modern-role", text(
          size: design.role_size_pt * 1pt,
          fill: rgb(design.secondary_color),
          entry.role,
        ))
        #if entry.at("bullets", default: ()).len() > 0 {
          v(design.bullet_gap_pt * 1pt)
          bullet-list(entry)
        }
      ]
    }
  }
  // Two-column header without a profile heading: name, headline, contact rows
  // and the summary on the left; the portrait on the right keeps the classic
  // application-photo ratio and spans exactly from the top of the name to the
  // baseline of the last summary line.
  let gap = design.portrait_gap_mm * 1mm
  let count = design.summary_lines
  let text-column(width, summary, before: design.summary_before_pt) = block(width: width, breakable: false)[
    #text(
      size: design.name_size_pt * 1pt,
      weight: "bold",
      fill: rgb(design.name_color),
      top-edge: "bounds",
      profile.name,
    )
    #if headline != "" {
      v(design.headline_gap_pt * 1pt)
      row("headline", "modern-headline", text(
        size: design.headline_size_pt * 1pt,
        weight: "medium",
        fill: rgb(design.secondary_color),
        headline,
      ))
    }
    #v(settings.header.after_pt * 1pt)
    #contact-row(primary-contacts)
    #v(design.contact_gap_pt * 1pt)
    #contact-row(
      secondary-contacts,
      fill: rgb(design.secondary_color),
    )
    #if summary != none {
      v(before * 1pt)
      // The summary sets its own, slightly wider leading; the placeholder
      // measurement for the portrait height runs through here too.
      set par(leading: design.summary_leading_em * 1em)
      summary
    }
  ]
  let summary-paragraph(width) = {
    if summary-text == "" { return none }
    let lines = wrap-exact(summary-text, width, count, "modern.summary", last-max: 100)
    measured-paragraph(
      "modern.summary",
      "cv-summary",
      lines
        .enumerate()
        .map(((i, value)) => (
          text: value,
          min_fill: if cv.at("allow_thin", default: false) { 1 } else { 95 },
          target_fill: 97,
          max_fill: 100,
        )),
      justify: design.summary_justify,
    )
  }
  // The competencies below the summary: plain text, items joined by the
  // separator, wrapped between items only (never inside one) onto at most
  // competencies_max_lines lines, each line measured.
  let competency-block(width) = {
    if competencies.len() == 0 { return none }
    let sep = (
      h(design.competencies_separator_gap_pt * 1pt)
        + text(fill: rgb(design.secondary_color), design.competencies_separator)
        + h(design.competencies_separator_gap_pt * 1pt)
    )
    let styled(items) = text(
      size: design.competencies_size_pt * 1pt,
      fill: rgb(design.competencies_color),
      items.map(item => box(item)).join(sep),
    )
    let lines = ((),)
    for item in competencies {
      let candidate = lines.last() + (item,)
      if lines.last().len() > 0 and measure(styled(candidate)).width > width {
        lines.push((item,))
      } else {
        lines.last() = candidate
      }
    }
    assert(
      lines.len() <= design.competencies_max_lines,
      message: "The competencies below the summary need "
        + str(lines.len())
        + " lines, at most "
        + str(design.competencies_max_lines)
        + ": shorten or drop one",
    )
    v(design.competencies_gap_pt * 1pt)
    block(width: width)[
      #set align(left)
      #for (index, items) in lines.enumerate() {
        if index > 0 { linebreak() }
        row("competencies." + str(index + 1), "modern-competencies", styled(items))
      }
    ]
  }
  assert(
    design.header_align in ("left", "center", "center-right"),
    message: "header_align is left, center or center-right",
  )
  layout(size => {
    if design.header_align == "center-right" {
      // Two columns: centred name, headline and contact rows above the
      // flush-left summary on the left; the portrait (e.g. an oval cut-out) at the top
      // right with its own height (side_portrait_height_mm).
      let portrait-height = design.side_portrait_height_mm * 1mm
      let portrait-width = if portrait-path == "" { 0pt } else {
        measure(image(asset(portrait-path), height: portrait-height)).width
      }
      let column = size.width - portrait-width - (if portrait-path == "" { 0pt } else { gap })
      grid(
        columns: (column, portrait-width),
        column-gutter: if portrait-path == "" { 0pt } else { gap },
        align: (center + top, right + top),
        block(width: column, breakable: false)[
          #text-column(column, none)
          #if summary-text != "" {
            v(design.side_summary_before_pt * 1pt)
            // The summary runs flush left across the whole column.
            align(left, block(width: column)[
              #set align(left)
              #set par(leading: design.summary_leading_em * 1em)
              #summary-paragraph(column)
            ])
          }
          #competency-block(column)
        ],
        if portrait-path != "" { image(asset(portrait-path), height: portrait-height, alt: profile.name) },
      )
    } else if design.header_align == "center" {
      // Centred header: a small portrait (e.g. an oval cut-out with a
      // transparent edge) above name, headline and contact rows, then the
      // justified summary in a centred column of the classic text width.
      let summary-width = size.width * design.centered_summary_width_percent / 100
      block(width: 100%, breakable: false)[
        #set align(center)
        #if portrait-path != "" {
          image(asset(portrait-path), height: design.centered_portrait_height_mm * 1mm, alt: profile.name)
          v(design.centered_portrait_gap_pt * 1pt, weak: true)
        }
        #text-column(size.width, none)
        #if summary-text != "" {
          v(design.centered_summary_gap_pt * 1pt)
          block(width: summary-width)[
            #set align(left)
            #set par(leading: design.summary_leading_em * 1em)
            #summary-paragraph(summary-width)
          ]
        }
        #competency-block(summary-width)
      ]
    } else if portrait-path == "" {
      text-column(size.width, summary-paragraph(size.width))
    } else {
      // The height depends only on the fixed line count, so measure it with
      // placeholder lines first, then derive the portrait width from its ratio.
      let placeholder = if summary-text == "" { none } else { range(count).map(_ => "Hg").join(linebreak()) }
      let height = measure(text-column(size.width, placeholder)).height
      // The width follows the header at the basis gap, so a wider gap above
      // the summary makes the portrait taller, not wider, and the text column
      // keeps its width.
      let basis = measure(text-column(size.width, placeholder, before: design.portrait_basis_gap_pt)).height
      let portrait-width = basis * design.portrait_ratio
      let column = size.width - portrait-width - gap
      grid(
        columns: (column, portrait-width),
        column-gutter: gap,
        align: (left + top, left + top),
        text-column(column, summary-paragraph(column)),
        image(asset(portrait-path), width: portrait-width, height: height, fit: "cover", alt: profile.name),
      )
    }
  })
  if skills.len() > 0 {
    section(strings.skills, "skills", first: true)
    // Centred competencies: the same fixed gap and stretch share above the
    // first line as below the last one, before the next section.
    if design.center_skills and groups.len() > 0 {
      v(design.skills_center_pt * 1pt)
      stretch(design.skills_stretch)
    }
  }
  for (index, skill) in skills.enumerate() {
    if index > 0 { v(design.skill_gap_pt * 1pt) }
    let parts = skill.split(":")
    let body = if parts.len() > 1 {
      text(weight: "bold", parts.first() + ":") + parts.slice(1).join(":")
    } else { skill }
    row("skill." + str(index + 1), "modern-skill", body)
  }
  if groups.len() > 0 { section(strings.experience, "experience", first: skills.len() == 0) }
  for (index, group) in groups.enumerate() {
    // `new_page = true` starts a group on the next page, so it is not split
    // between its first station and the rest.
    if group.at("new_page", default: false) {
      next-page()
    } else if index > 0 {
      v(design.entry_gap_pt * 1pt)
      stretch(design.group_gap_stretch)
    }
    // Group title and "organisations | period" stay with the first station;
    // a group may continue on the next page between its stations.
    let members = group.entry_ids.map(id => experience.find(entry => entry.id == id))
    block(width: 100%, breakable: false, sticky: true)[
      #row("experience.group." + str(index) + ".title", "modern-period", text(
        size: design.heading_size_pt * 1pt,
        weight: "bold",
        fill: rgb(design.group_title_color),
        group.title,
      ))
      #v(design.role_gap_pt * 1pt)
      #row("experience.group." + str(index) + ".line", "modern-group", labelled(group.organisations, group.period))
      #v(design.group_after_pt * 1pt)
    ]
    stretch(design.group_stretch)
    stations(members)
  }
  if education.len() > 0 {
    section(strings.education, "education")
    entries(education, gap: design.education_gap_pt)
  }
  if projects.len() > 0 {
    section(strings.projects, "projects")
    entries(projects)
  }
  if engagement.len() > 0 {
    section(strings.engagement, "engagement")
    entries(engagement)
  }
  if not has-content {
    // Empty scaffold: the compact header gives each further page its content.
    for _ in range(1, pages) { next-page() }
  }
  context assert(
    counter(page).final().first() == pages,
    message: "Modern must fill exactly " + str(pages) + " pages: edit the selection; keep the type sizes",
  )
}
