I inspected the retained number-form tests and review findings.
The two failures point to a duplicated test with a missing packaged helper and an invalid changelog task name.
I will inspect current parts and package include rules, then make scoped fixes.
Removed the duplicate test file that failed packaged builds; the retained index test includes its own Python availability check and skips when tools/ is absent.
Removed the task-specific phrase from CHANGELOG.d/number-forms-index.md to satisfy the public-text checker.
Next I will run the generator completeness step and focused Rust test/lint checks.
