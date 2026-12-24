Start: run cargo test --test cobol_uncertain to see failure; fix.
- 2026-12-24T22:31:02Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-3a85a6abc9544ad9a8328c85c39dcff1.md.
- 2026-12-24T22:32:33Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: cobol/tools/gen_replay.py, docs/worker-notes/demand-3a85a6abc9544ad9a8328c85c39dcff1.md, tools/cobol_uncertain.sh.
Fixed gen_replay out buffer overflow (segfault) + cobol script for old cobc. Gate now stops at Java: javac lacks release 22 (env).
