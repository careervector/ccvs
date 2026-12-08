# Onepager

One A4 page in Archivo with D+ typography. The header has two columns: name,
headline, two contact rows and the summary on the left; an optional
application photo on the right in the classic 3:4 ratio, spanning exactly from
the top of the name to the baseline of the last summary line. Below follow
optional sections, each between two fine red rules: core competencies (rows
with a bold label), experience (groups with a title, an
"organisations | period" line and stations with an "organisation, place |
role" heading and one bullet), education and independent projects.

Every field is optional; content a leaf leaves empty is not rendered. The
public showcase shows the owner's CV (`content/<language>/ch/wording.toml`). The
fields are listed in [`scaffold.toml`](scaffold.toml); the design settings live
in [`../../shared/onepager/defaults.toml`](../../shared/onepager/defaults.toml)
under `[one_pager]`, and the line-count bounds in [`contract.toml`](contract.toml).
The summary uses exactly `summary_lines` lines; `allow_thin` admits lines
below 95 % fill. The page never shrinks type: content that does not fit fails
the one-page check.

Substyles: `standard` keeps the red accent of the shared defaults; `blue`
([`blue/substyle.toml`](blue/substyle.toml)) changes only the four accent
colours to the blue of the user's Word CV (#3768B0). Geometry, type sizes and
line contracts are identical, so a record renders on the same lines in both.

Taken over from Modern (2026-12-06): the summary has at most five lines
(`summary_lines`), is justified with its own leading (`summary_leading_em`) and
has the same room above and below it (`summary_before_pt`, `summary_after_pt`);
the portrait grows in height only (`portrait_basis_gap_pt`). The competencies
stand centred (`center_skills`) and `fill_pages` shares the page's remaining
height out, so the page ends at the bottom margin. With
`uniform_station_bullets` every headed station carries the same number of
bullets; a group's leading headingless entries are group bullets.
