# Worker notes demand-8cfb3fdf
- Task THINFILM-PYPI-PUBLISH-JOB: add py-v* publish job to wheels.yml, pin uses, add release doc, gate check.
- Plan: read AGENTS.md, wheels.yml, gate.sh; edit workflow; add gate check; write docs/python-release.md; run gate.
- Found wheels.yml, docs and gate PyPI step already in place; added PyPI check tests to gate-prerequisites.mjs (70/70 pass). Next: commit, run gate.
