I will document the existing pure Go API and add five checked examples.
The document tests will keep marked examples, output, and API coverage synchronized.
Changes stay within the assigned documentation and example files, plus this required record.
I will run focused Go tests, exercise the output mismatch check, and run tools/gate.sh.
Verified the Go API map and gate steps; CodeGraph has no indexed symbols. Adding document tests before the document.
Document tests failed as expected before docs/go.md existed. Added all five examples, the API table, usage and validation documentation, and the exact README paragraph.
Focused race tests and lint are running; reviewed fixture references and corrected the document to name the actual replay tables.
The first focused compile found goimports removed an unaliased import for the module ending in /go. Added the explicit thinfilm alias; rerunning race checks and lint with a writable temporary cache.
