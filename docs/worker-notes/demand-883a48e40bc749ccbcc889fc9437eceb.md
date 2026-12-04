Implement the authorized MATLAB/Octave gateway and header-driven wrappers.
Read the plan and C API first; write Octave regression tests before implementation.
Keep changes within the packet paths and run the repository gate.
Tests written first: Octave returned 3 failures with no binding implementation. Implementing header-generated adapters and broadcast helper next.
Gateway builds; shape, precision and C error checks pass. Correcting Octave package discovery check and adapting MISS_HIT flags to installed tool support.
Added native Rust bit replay for angles, incoherent and quarterwave modules in both precisions. Header matches the pinned base exactly. Running full gate after C lint corrections.
Native replay exposed a test dispatch name mismatch (cascade_reflectance ID 13); corrected it. Full gate is compiling the Rust workspace; focused Octave regression rerun next.
Focused native-bit replay passes in both precisions. Removed redundant C casts for clang-tidy; all MATLAB lints pass. Full gate has reached no_std checks.
