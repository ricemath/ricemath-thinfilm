Plan: one helper in capi/tests/ builds capi into <repo>/target/capi-tests with cargo offline, locates the static lib there; integration.rs and page_examples.rs use it; CHANGELOG entry.
- helper + both tests + changelog written; running focused tests with and without CARGO_TARGET_DIR
