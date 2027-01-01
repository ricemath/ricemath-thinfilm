I will implement the exact decimal checker and its in-memory regression cases.
I will derive the scope from tracked hand-written Rust sources without modifying them.
I will add the gate part, the two repository rule lines, and the change log part.
I will run focused self-tests, the scope check, and the configured lint checks; the factory runs the full gate.
The first regression failed against the stub; the implemented self-test now passes. The initial scope scan is complete; I am checking its exclusions and lint results.
The scope is exactly 23 passing files with only src/color.rs excluded (7 literals). Self-tests and ruff pass; isolated command-line tests verify rounded fraction rejection, integer ratio acceptance, and missing-path rejection. The new gate part runs successfully.
The direct base-text audit was disrupted by truncated command output; a focused diff audit confirms AGENTS.md has exactly two additions and no deletions. Scope membership and protected paths also pass; I am finishing the final focused verification.
