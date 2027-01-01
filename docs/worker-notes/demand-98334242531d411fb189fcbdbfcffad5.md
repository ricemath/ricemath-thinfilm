Continue the existing C number forms implementation and resolve the retained PHP page coverage failure.
Read repository rules and inspect the current PHP checks before changing code.
Keep the published C names and existing behavior; update coverage handling only where needed.
Run focused tests and relevant lint/generator checks; the full gate is reserved for the factory.
Reproduced the PHP inventory failure without loading the library: ratio and i64 forms are mistaken for separate PHP methods. Updated page inventory normalization only when the plain C export exists; release library build is running for the full PHP tests.
PHP page, coverage, replay, errors and loader tests now pass against the release library. Coverage accounts for all 310 C names with 38 deferred forms. Rust C number-form tests and generator consistency checks are in progress; format, PHP syntax, lint standard and focused Ruff checks passed.
