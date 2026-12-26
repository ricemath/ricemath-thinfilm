# Worker notes
- Plan: replace the 'on: [push, pull_request]' line in .github/workflows/ci.yml with the owner text; update any test/tool reading the old line; add one CHANGELOG line under Unreleased.
- Why: gate runs for every task/ branch push; restrict to shared branches.
- Edited ci.yml, gate-prerequisites.mjs assert line, CHANGELOG. Next: run the node test.
- Node test: 105 pass. Full gate not run (session limit); factory runs it. Stopping.
