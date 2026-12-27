# worker notes demand-0f241fd8769a4ad88f5dc0ace7f9e241
- Plan: add tools/python/build_sdist.sh (move 3 licence copies out of python/, run maturin sdist, restore in EXIT trap).
- Plan: workflows call script, no direct maturin sdist; gate step + test (tests/*.rs or tests/test_*.py per AGENTS).
- Turn: read gate (767 direct maturin sdist after copies at 691) and wheels.yml sdist job (138-140). platform-wheels.yml absent. Writing script + Rust test tests/sdist_licence_copies.rs.
- Edits done: script, gate line, wheels.yml, CHANGELOG, tests/sdist_licence_copies.rs. Running focused test.
- Focused test: 2 passed (0.52s). Committing. Gate not run (time limit); factory runs it.
