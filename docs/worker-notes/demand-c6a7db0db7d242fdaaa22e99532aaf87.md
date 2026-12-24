Plan: integrate optional uncertainty header into C release archive, update decl/export checks, add docs section to docs/c-api.md, add tests. Starting with inspection.
Edited c-release.yml (ship uncertain header), docs/c-api.md section; next: feature file + capi/tests/integration.rs, then run tests
Tests pass (integration, page_examples, release workflow). Running gate next.
