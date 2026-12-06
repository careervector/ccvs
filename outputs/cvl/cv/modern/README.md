# Modern CV style

The [Onepager](../onepager/README.md) design set across **two A4 pages** in
Archivo with D+ typography. The header is the Onepager header: name,
headline, two contact rows and the summary on the left; an optional
application photo on the right in the classic 3:4 ratio. Below follow
optional sections, each between two fine rules: core competencies (rows with
a bold label), experience, education, independent projects and engagement.

Experience keeps the Onepager groups: a coloured group title, an
"organisations | period" line (for example the July 2023 – June 2026 period
above its stations) and the stations below, each with an optional
"organisation, place | role" heading. Every station, project and engagement
entry carries one to `max_bullets` (4) bullets; education entries may add up
to four. With `uniform_station_bullets` every station of a record has the same
number of bullets. Content flows across the pages: a group may continue on page 2
between its stations, `new_page = true` on a group starts it on page 2, and
`page_break_before` (`experience`, `education`, `projects` or `engagement`)
starts page 2 at a section.

Two pages leave more room than one, so the fixed gaps are wider than the
Onepager's, and `fill_pages` shares each page's remaining height out between
sections (`section_stretch`), groups and entries (`entry_stretch`), a group
title and its first station (`group_stretch`) and stations (`station_stretch`,
half weight): both pages end at the bottom margin. The first section follows
the header at a fixed `summary_after_pt`, so the summary has the same room above
and below, and `center_skills` gives the competencies the same room above their
first line as below their last.

| Path | State |
| --- | --- |
| `style.toml` | `de-ch` / `en-ch`, portrait A4, exactly two pages; substyles `standard` (default, red), `timeline` (copy of standard until designed) and `blau` (blue); `slot-4` and `slot-5` are empty slots |
| `contract.toml` | Content fields, PDF policy and upper bounds per measured line kind (`modern-*`) |
| `scaffold.toml` | Blank document fields |
| `content/<language>/ch/wording.toml` | Empty `[cv]` table in the public showcase |
| `blau/substyle.toml` | The four accent colours in #3768B0; nothing else changes |
| `layout.typ` | Renderer; an empty record prints the header and a continuation header on page 2 |
| `../../shared/modern/defaults.toml` | The Onepager defaults under `[modern]` with wider gaps, plus `max_bullets = 4` and the page-filling weights |

Every field is optional; content a leaf leaves empty is not rendered. The page
never shrinks type: content must fill exactly two pages, otherwise the build
fails with "Modern must fill exactly 2 pages". The summary uses exactly
`summary_lines` lines, as in the Onepager.

Every further page opens with a compact header: name and headline on one line,
the primary contact row below (`continuation_*` settings). A record therefore
starts each further page explicitly, with `new_page` on one group or
`page_break_before`; a page that overflows before that point fails the build.
The summary has at most five lines. Stations keep their fixed gap
(`subentry_gap_pt`, `station_stretch = 0`), groups take a smaller share
(`group_gap_stretch`), the competencies their fixed room (`skills_stretch = 0`);
part of a page's remaining height may stay free at its foot (`page_end_stretch`).

Substyle `zentriert` (blue) sets `header_align = "center"`: a small portrait
(`centered_portrait_height_mm`, e.g. an oval cut-out with a transparent edge)
above centred name, headline and contact rows, then the justified summary in a
centred column (`centered_summary_width_percent`) with the same room above and
below (`centered_summary_gap_pt`). The compact header on further pages is
centred as well.

Substyle `oval-rechts` (blue) sets `header_align = "center-right"`: centred
name, headline and contact rows above the justified summary, which starts at
the left margin and fills the left column; the portrait sits at the top right
(`side_portrait_height_mm`, an oval cut-out of 42 mm). `summary_justify = false`
would set the summary flush left instead.
