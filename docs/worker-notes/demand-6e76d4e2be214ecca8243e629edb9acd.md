Continue the existing number-form implementation and resolve retained review findings.
Inspect documentation and binding readers that accidentally include generated forms.
Preserve plain APIs and generated code; run focused checks and lint steps.
Leave the full gate to factory validation as required by this session.
Reproduced PHP README generator failure; existing page and number-form checks pass. Added a Rust regression for generated-only inventory filtering; running it before fixing the reader.
