I will check the repository rules and existing plain words pages before changing files.
I will add the required plain words texts and the exact supplied checker, with a gate part if missing.
Facts will come only from local source comments, specs and documentation.
I will run focused checks only; the factory owns the full gate run.
Read local function comments and gate parts; the exact supplied checker fails on the expected missing descriptions, establishing the failing check before the page is added.
Added 28 distinct descriptions and the gate part. The supplied checker, existing page checks, Python lint and gate part execution pass; the broader basics check reports a README link to a missing bibliography page, which I am checking without changing unrelated content.
The bibliography check generated the ignored bibliography page as the gate normally does; the basics check now passes without an unrelated source change.
Final verification passed: 28 exact names, distinct texts, verb openings, use cases, at most 45 words, no formulas or symbols; checker self-tests and 71-page scan; page self-tests and scan; Ruff; shell syntax and execution of the new gate part; diff whitespace check.
Finished all requested files. The full gate was not run under the session rule and remains for factory verification; no source, fixture, main function page or task plan was changed.
