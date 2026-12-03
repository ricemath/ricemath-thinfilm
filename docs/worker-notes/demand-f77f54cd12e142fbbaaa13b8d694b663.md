Plan: run tools/gate.sh, find the failing step (review shows a rustfmt-like diff in capi/src/lib.rs macros), fix format only, rerun.
- Fixed cargo fmt diff in capi/src/lib.rs (incoherent_export! lines wrapped). The fmt step now passes.
- Gate then stops with exit 1 in "C lint v1" with no message. gcc -Werror and header checks pass on both C files; the asan smoke binary, g++, cppcheck and clang-tidy need approval here, so I could not run them. Not diagnosed.
