# WebAssembly module and JavaScript wrapper
## Status
| Part | Content | Status |
|---|---|---|
| 1 | Crate, ABI, angles, color, interface, film: 29 calls | Implemented |
| 2 | Remaining 29 calls | Pending |
| 3 | JavaScript wrapper | Pending |
| 4 | Gate, types check, fixture replay | Pending |
| 5 | Documentation and example | Pending |
## Module ABI
Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-thinfilm-wasm`. Imports: `[]`. Exported `memory` holds all buffers; addresses are unsigned wasm32 byte offsets. Exports below have prefix `rm_thinfilm_wasm_`.
Call `args(count: u32) -> u32`, reacquire `memory.buffer`, fill its f64 slots, then `call(function: u32) -> i32` or `call_f32(function: u32) -> i32`. On status zero, read f64 slots at `result_ptr() -> u32`, with count `result_len() -> u32`. Both precisions transport f64 slots; f32 rounds each float argument before calling the core. Polarization is 0 (s, including negative zero) or 1 (p); fixed arrays have no prefix; records expand in field order. Each slice preceding another slice has a numeric length prefix; the final slice consumes the remainder. Counts must be integers, at most 16777216 slots. Lengths use caller units; angles use radians. Integers wider than 53 bits travel via `f64::from_bits`; the future wrapper will expose BigInt.
`args` returns zero and sets status 100 on failure. Allocation and calls clear old results. Reacquire views after memory growth; do not retain result or detail views across calls. One thread-local state owns arguments, results, and details.
`error_ptr() -> u32` addresses the 208-byte C detail record: i32 code at 0, u32 set at 4, u64 expected/found/index at 8/16/24, f64 expected_value/found_value at 32/40, nul-terminated UTF-8 field[32] at 48 and reason[128] at 80. Success clears the record; failure clears results. Core status is `kind + 256 * argument_position` (one based for invalid inputs, zero otherwise). Kinds are 0 (success), 1 (invalid input), 2 (no value), 3 (null pointer), 4 (panic), and 5 (unknown error); malformed calls use 100 (`bad_call`); captured panics use 4.
`function_count() -> u32` returns 58. `function_name(function: u32) -> u32` returns a static nul-terminated name address, or zero for an unknown number. `status_name(status: i32) -> u32` returns a static kind-name address, and `version() -> u32` returns the core version string. C helper exports may also be present.
Numbers 0–29 retain C export order; appended functions follow root re-export module order and source order within each module. Part-2 numbers return 100 until implemented. Their full ordered names are in `FUNCTION_NAMES`; reserved numbers are 12–21, 24–28, 37–40, and 44–53.
| Number | Function | Argument slots (in order) | Result slots | Part |
|---|---|---|---|---|
| 0 | `normal_index` | index(re, im), tangential_index | re, im | 1 |
| 1, 2 | `fresnel_reflection`, `fresnel_transmission` | polarization, incident(re, im), transmitted(re, im), tangential_index | re, im | 1 |
| 3, 4 | `interface_reflectance`, `interface_transmittance` | polarization, incident(re, im), transmitted(re, im), tangential_index | value | 1 |
| 5, 6 | `brewster_angle`, `critical_angle` | incident, transmitted | value | 1 |
| 7 | `refraction_angle` | incident, transmitted, angle | value | 1 |
| 8, 9 | `film_reflection`, `film_transmission` | polarization, ambient, film(re, im, thickness), substrate(re, im), wavelength, angle | re, im | 1 |
| 10, 11 | `film_reflectance`, `film_transmittance` | polarization, ambient, film(re, im, thickness), substrate(re, im), wavelength, angle | value | 1 |
| 22 | `chromaticity` | xyz[3] | x, y | 1 |
| 23 | `cielab` | xyz[3], white[3] | L, a, b | 1 |
| 29 | `tristimulus` | spectrum_len, spectrum[], x_len, x_weights[], y_len, y_weights[], z_weights[] | X, Y, Z | 1 |
| 30 | `tir_phase_shifts` | incident, transmitted, angle | s, p | 1 |
| 31 | `tir_phase_difference` | incident, transmitted, angle | value | 1 |
| 32 | `penetration_depth` | incident, transmitted, angle, wavelength | value | 1 |
| 33 | `xyz_from_cielab` | lab[3], white[3] | X, Y, Z | 1 |
| 34 | `cielch` | lab[3] | L, C, h | 1 |
| 35, 36 | `delta_e76`, `delta_e2000` | lab1[3], lab2[3] | value | 1 |
| 41 | `film_phase_thickness` | ambient, film(re, im, thickness), wavelength, angle | re, im | 1 |
| 42 | `film_extremum_wavelength` | ambient, film_index, thickness, angle, order | value | 1 |
| 43 | `film_thickness_from_fringes` | ambient, film_index, angle, wavelength_1, wavelength_2 | value | 1 |
| 54, 55, 56 | `rough_reflection`, `debye_waller_reflection`, `rough_transmission` | polarization, incident(re, im), transmitted(re, im), tangential_index, wavelength, roughness | re, im | 1 |
| 57 | `rough_interface_reflectance` | polarization, incident(re, im), transmitted(re, im), tangential_index, wavelength, roughness | value | 1 |
