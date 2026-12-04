I will make the gate require its tools and Rust targets before any build.
I will add Node regression coverage for missing prerequisites and workflow action pins.
I will preserve repository-file guards, keep the change within the assigned files, and run the project gate.
Added regression tests first; the current gate fails them because prerequisites and action-pin checks are absent. Next I will require prerequisites and remove tool skips while preserving file guards.
All 46 focused Node tests now pass. The real gate correctly fails immediately because thumbv7em-none-eabihf is absent; I will check the remaining environment prerequisites and review the gate diff without weakening requirements.
Reviewed the required steps and restored the existing Go environment controls and Perl file discovery after removing their surrounding guards. Shell syntax and whitespace checks pass; adding explicit empty-workflow-folder coverage before final verification.
Retained file guards: no C/JavaScript source files, wasm/js sources for tsc, excel/tools/addin.mjs, excel/manifest.xml, and generated target/wasm artifacts. These are the guards to name in the launcher commit message; no tool-based SKIPPED paths remain.
