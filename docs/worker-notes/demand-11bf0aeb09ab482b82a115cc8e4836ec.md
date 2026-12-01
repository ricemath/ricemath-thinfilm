I will document the 13 public functions in interface, quarterwave, and stack.
I will keep existing summaries and behavior, and derive inputs and errors from local code and specs.
I will add runnable examples and related-function links, then run doctests, cargo doc, and the gate.
Only the three requested source files and this required worker note will change.
- 2026-12-01T17:59:40Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-11bf0aeb09ab482b82a115cc8e4836ec.md.
Read the plan, provenance, three specs, implementations, and gate; the specs impose no extra f32 limits. I will document only the 13 listed functions and leave the additional stack function unchanged.
Added all four sections for the 13 functions, root-import doctests, explicit error conditions, and related links; focused doctests are running. The diff is documentation only in the requested source files.
All 34 doctests and the full gate passed, including no_std host tests, warning-free cargo doc, and the microcontroller build; final line was GATE GREEN. An extra diff check initially encountered truncated git-show output; rechecked using raw git blobs. Work is complete with no API, behavior, test-file, or fixture changes.
Final verification: raw blob output was also truncated, so checked zero-context diffs directly; every changed source line is rustdoc. All 13 section orders, Usage limits, and crate-root imports pass the structural check. Ready for handoff; GATE GREEN.
