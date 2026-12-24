Plan: read AGENTS.md, inspect java/, add ambiguity test, README, docs, gate.
Plan: generator java/tools/gen_ambiguity_test.py -> AmbiguityTest.java; ReplayTest.java (reflection over TSV); README/docs/CHANGELOG; gate lines.
AmbiguityTest generated and green (38 methods). Next ReplayTest.java via reflection, then docs, gate.
Replay test, docs, README, CHANGELOG, gate.sh lines done; running gate.
- 2026-12-24T10:52:37Z launcher: no commit for 60 s; 384 s elapsed. Files changed so far: CHANGELOG.md, docs/pages/functions.md, docs/uncertainty-scope.md, docs/worker-notes/demand-aec72b5422aa4420bc36abca5b2b839b.md, java/README.md, java/src/test/java/com/ricemath/thinfilm/AmbiguityTest.java, java/src/test/java/com/ricemath/thinfilm/ReplayTest.java, java/tools/gen_ambiguity_test.py, tools/gate.sh, tools/oracle/gen_uncertainty_scope.py.
