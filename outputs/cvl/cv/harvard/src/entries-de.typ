// Approved personal showcase entries, shared by this locale's CV substyles.
// Never reuse these claims or wording for another person.
// The entries are data in ../content/de/ch/wording.toml; ./entries.typ renders them.
// Page 1 (the chronological experience opening) and pages 2–4 are separate so
// another opening, such as the cluster page, can reuse the continuation.
#import "entries.typ": make-entries
#let (render-opening, render-continuation, render-entries) = make-entries(toml("../content/de/ch/wording.toml").cv)
