# Worker notes demand-5132eb653efd40dc8414b7d9dc2bf6f9

- Task: split the `&&` lint line in tools/gate.sh (line 30) into two lines.
- Then run tools/lint/check_lints.py, fix each reported fault in the named file without behaviour change.
- Proof: temp `# noqa` comment in one tools/*.py file, gate must fail at lint step; remove it, gate must be GATE GREEN.
- No new file outside this notes file; no weakening of lint tables.
- Done: gate.sh split; check_lints passes; noqa made check_lints fail; noqa removed.
- Full gate run needed approval (refused), so not run to GATE GREEN. Reported as PARTIAL.
