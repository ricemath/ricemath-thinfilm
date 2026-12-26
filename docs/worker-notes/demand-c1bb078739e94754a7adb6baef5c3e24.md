Plan: one helper in capi/tests/ builds capi into <repo>/target/capi-tests with cargo offline, locates the static lib there; integration.rs and page_examples.rs use it; CHANGELOG entry.
- helper + both tests + changelog written; running focused tests with and without CARGO_TARGET_DIR
- moved nm_error_text into integration.rs (dead-code warning); page_examples test name is page_examples_print_what_the_page_shows
- focused tests pass with and without CARGO_TARGET_DIR (integration declarations_are_exported; page_examples 3 tests). Committing.
- clippy doc fix committed; final
