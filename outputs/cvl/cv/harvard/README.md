# Harvard

The chronological Harvard CV, the library's default CV style. It ships in two,
three and four pages, in German and English. Its substyles are D+ (the
default), standard, compact, aligned and timeline.

The entries on every page are data, not Typst code: `content/<language>/ch/wording.toml` lists
the `[[cv.pages]]` (blocks of headings, compact lines and entries with their bullets) and
`src/entries.typ` renders them; `src/entries-<language>.typ` binds the renderer to one locale.
Entry text is Typst markup without code: `{{Name}}` marks an employer or product name and `*text*`
is bold.
