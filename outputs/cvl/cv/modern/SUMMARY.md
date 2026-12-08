# Modern: substyles, spacing and hard rules

As of 7 December 2026. Summary by Carmen, for Julian's information.

## Modern substyles (two A4 pages each)

- **standard** (red): the base form. Name on the left, 3:4 photo on the right, core competencies as a section of their own.
- **blau**: like standard, only in blue (#3768B0).
- **zentriert** (blue): a small oval photo (20 mm) above the centred name, the summary in a narrower column (78 %).
- **oval-rechts** (blue): name centred, summary justified from the left margin, a 42 mm oval photo at the top right.
- **oval-kompetenzen** (blue, new): header as in oval-rechts. Up to 7 competencies stand as one line separated by «·» below the summary; the core competencies section is dropped. Each application picks at most 3 projects and 3 engagement entries that fit the position.
- Also **onepager/blau**: the Onepager in blue, with the summary, justification and page filling taken over from modern.

## Fixed spacing

For all modern substyles:

- Header → summary 24 pt. Summary → first rule 23 pt, so there is as much room above as below.
- Core competencies centred in their section, about 15 pt above and below.
- Section: 16 pt before the rule, 11 pt after the heading.
- Group title → first station 16 pt (plus some stretch).
- Between stations 20 pt visible (22 pt set), without stretch.
- Between bullets 10 pt.
- Education 13 pt, all other entries 16 pt.
- Page 2: header → first title 24 pt visible.
- Remaining space is shared out: sections and entries stretch, groups only a little; room may stay at the bottom of the page.

Per substyle:

- zentriert: about 10 pt above and below the summary.
- oval-rechts: contact → summary and summary → rule 20 pt visible each.
- oval-kompetenzen: summary → competencies line 18 pt.
- Julian's content in oval-kompetenzen: stations 16 pt instead of 22 pt, so the whole work experience fits on page 1. This is a setting for his content, not for the style.

## Common ground

- Onepager design: Archivo typeface, every section between two fine rules.
- Work experience in groups: a coloured title, below it «organisations | period», below that the stations.
- Both pages are filled to the bottom.
- Every further page starts with a compact header: name, headline, contact line.
- Summary justified, with slightly larger leading.
- Colours: red (standard) or blue (#3768B0).

## Hard rules (otherwise the build fails)

- Exactly 2 pages. The type is never made smaller; the content is shortened instead.
- Page 2 starts explicitly, with `new_page` on a group or with `page_break_before`.
- Summary at most 5 lines, each line filled to 95–100 % (except with `allow_thin`).
- 1–4 bullets per entry, and every station has the same number.
- In oval-kompetenzen: at most 7 competencies on at most 2 lines, at most 3 projects and 3 engagement entries.
- Adjustable per position: each application picks competencies, projects and engagement entries in its `application.toml` (`competencies`, `project_ids`, `engagement_ids`).
- Evidenced content only: everything comes from the checked Harvard CV or from `stations.toml`. Nothing is invented.
