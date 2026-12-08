# Worker notes: THINFILM-PYPI-PUBLISH-JOB

- Plan: trigger wheels.yml on `py-v*` (drop `v*`), add a `publish` job with PyPI trusted publishing, pinned actions.
- Add a gate step in tools/gate.sh that parses wheels.yml as text (triggers, publish job, id-token, environment url, version check).
- Write docs/python-release.md with the release steps and trusted publisher fields.
- Run tools/gate.sh and check the last line is GATE GREEN.
