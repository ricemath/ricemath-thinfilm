Mutants not caught before this row: 7; killed by this row: 7; listed as equivalent: 0 (1 timeout is explained below).

| Location | Mutation | Killed by (`capi/tests/mutants_1_with_layers.rs`) |
| --- | --- | --- |
| line 369 (stack_call) | `>` to `>=` | `stack_accepts_exactly_64_layers` (64 layers must succeed) |
| line 556 (with_layers) | `>` to `<`, `==`, `>=` | `incoherent_bounds_of_layer_count` (lengths 0, 1, 2, 63, 64 succeed; 65, 66, 1000 fail with code 1025, expected 64, found = length and both detail bits set) |
| line 590 (incoherent_call) | body to `Ok(())` | `incoherent_bounds_of_layer_count` (output bits equal the core result, not the marker) |
| line 726 (layer_absorptances_call) | body to `Ok(())` | `layer_absorptances_write_each_layer` |
| line 823 (ellipsometric_stack_call) | body to `Ok(())` | `ellipsometric_stack_writes_psi_and_delta` |

Timeout: line 120 (copy_text), `-=` to `/=`. The loop `while !source.is_char_boundary(end) { end -= 1; }` has a limit: `end` falls to 0, and index 0 is always a boundary. With `/= 1` the value never changes, so the loop does not stop if `end` is inside a multibyte character. Every text given to `copy_text` is a `&'static str` of ASCII in this crate, so the loop body never runs and no input from a C caller can reach it. The code is not changed in this row. No test can tell the changed code from the real code with these strings; the run stops only by the timeout.

No mutant showed a fault in the real code.
The `cargo mutants` command of the row was not run on this machine (the tool call was not allowed); the kills are argued from the code, and the new tests were run against the real code only.
