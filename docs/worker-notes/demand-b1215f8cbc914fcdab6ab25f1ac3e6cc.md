I will make the gate require its tools and Rust targets before any build.
I will add Node regression coverage for missing prerequisites and workflow action pins.
I will preserve repository-file guards, keep the change within the assigned files, and run the project gate.
Added regression tests first; the current gate fails them because prerequisites and action-pin checks are absent. Next I will require prerequisites and remove tool skips while preserving file guards.
All 46 focused Node tests now pass. The real gate correctly fails immediately because thumbv7em-none-eabihf is absent; I will check the remaining environment prerequisites and review the gate diff without weakening requirements.
