I will implement the exact decimal checker and its in-memory regression cases.
I will derive the scope from tracked hand-written Rust sources without modifying them.
I will add the gate part, the two repository rule lines, and the change log part.
I will run focused self-tests, the scope check, and the configured lint checks; the factory runs the full gate.
The first regression failed against the stub; the implemented self-test now passes. The initial scope scan is complete; I am checking its exclusions and lint results.
