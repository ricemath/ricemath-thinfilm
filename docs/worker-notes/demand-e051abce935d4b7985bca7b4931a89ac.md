Plan: find why the 19 gate-fact tests fail (Basics, Fixture reader, Angles, Plane, Incoherent, Stack, Ellipsometry); fix the source/test that breaks them; run only those tests.
- 2026-12-27T20:59:48Z launcher: no commit for 57 s; 88 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/build.rs, capi/tests/soname.rs, docs/c-api.md, docs/worker-notes/demand-e051abce935d4b7985bca7b4931a89ac.md.
Turn ~7: Ada test_runner passes here (54/54, RICEMATH_REPO_TESTS=1). No ada/ or tools/ change in head vs base; only .github changed. Checking gate-prerequisites.mjs next.
Turn ~8: gate-prerequisites.mjs 80/80 pass. Ada 54/54 pass locally. Could not reproduce the 19 failures; no source change made. Last line: the factory gate log for head is needed to find the cause.
