I will inspect the exact task base and current gate/check layout.
I will write the provided generator verbatim and verify its pinned SHA-256.
I will add only the number-form gate step and required task-scoped changelog entry.
I will run focused generator and lint checks; full gate exceeds session budget.
- 2026-12-31T08:15:32Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-b872b2bbb5ed444387faae92a4ea545f.md.
The listed modules have no number-form lists, and `--check` passes on this state.
Lint and Ruff checks pass after formatting the existing generator.
The gate part runs when loaded with the gate's `step` helper; direct standalone invocation lacks that helper.
The existing generator is still 134 lines and hashes to b47dd60b, not the supplied required hash.
I did not reconstruct the supplied generator, so criteria for its exact content and complete generator behavior remain open.
