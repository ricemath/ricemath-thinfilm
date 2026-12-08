# Worker notes: THINFILM-PYPI-PUBLISH-JOB

- Plan: trigger wheels.yml on `py-v*` (drop `v*`), add a `publish` job with PyPI trusted publishing, pinned actions.
- Add a gate step in tools/gate.sh that parses wheels.yml as text (triggers, publish job, id-token, environment url, version check).
- Write docs/python-release.md with the release steps and trusted publisher fields.
- Run tools/gate.sh and check the last line is GATE GREEN.
- 2026-12-08T18:25:20Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-c17e27c30dbe4c4ba66ef01fb85ffe96.md, tools/gate.sh.
- 2026-12-08T18:26:20Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-c17e27c30dbe4c4ba66ef01fb85ffe96.md, tools/gate.sh.
