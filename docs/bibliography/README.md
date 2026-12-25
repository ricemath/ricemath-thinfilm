# Register of sources and methods

Every public function shows its sources and its method. The statement must be true, so a gap
stays visible until it is closed. Owner decision of 2026-12-25: use only public academic papers,
government publications and open source works whose licence fits MIT OR Apache-2.0; a paid
standard is not read. A function whose only named source is a paid standard stays in the gap
list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25".

Files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and
  when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`;
  `checked` = where the data were checked and the date, or "no". `year = "missing"` when it is
  not known from a source that was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`;
  `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` =
  "docs/methods/<module>.md#<heading>", `refs` = list of `{work, locator, read, via, role}`, `note`.
  `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`. `role` is
  formula, algorithm, constants, range or see-also. `kind` is published, textbook, derived,
  definition, algorithm, constants or same-as (`of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not
  complete. `first-gaps.txt`: the names at the start; it only gets shorter.
- Written by `python3 -I tools/bibliography.py --write`: `works.bib`, `docs/pages/bibliography.md`,
  the `# References` part of each rustdoc and a `**Sources:**` line in `docs/pages/functions.md`.

A function is complete when it is: definition or derived, with the definition or a full derivation
from stated starting equations in its section; or another kind with one ref that has a locator and
`read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.
A work that nobody read has `read: none` and `locator: "missing"`; its function stays in the gap
list unless a full derivation makes it `derived` (then the work is see-also).

Part 1 covers angles, batch kernel, color, complex, ellipsometry, film, incoherent and interface.
Part 2 covers quarterwave, stack, the uncertain module (with `src/uncertain/`), `Layer::new` and the
batch functions. Every function has an entry; no gap has the reason "next part".
