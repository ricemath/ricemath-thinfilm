# WebAssembly module and JavaScript wrapper
## Status
| Part | Content | Status |
|---|---|---|
| 1 | Crate, ABI, angles, color, interface, film (29 calls) | Implemented |
| 2 | Remaining 29 calls | Pending |
| 3 | JavaScript wrapper | Pending |
| 4 | Gate, types check, fixture replay | Pending |
| 5 | Documentation and example | Pending |
## Module ABI
Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-thinfilm-wasm`.
The module has no imports. It exports linear `memory`; all addresses below are unsigned wasm32 byte offsets.
Call `rm_thinfilm_wasm_args(count)` to allocate f64 slots, reacquire `memory.buffer`, fill them,
then call `rm_thinfilm_wasm_call(function)` or `rm_thinfilm_wasm_call_f32(function)`.
Read results only on status zero, using `rm_thinfilm_wasm_result_ptr()` and `rm_thinfilm_wasm_result_len()`.
Both forms accept and return f64 slots; f32 rounds each floating input before calling the f32 core.
Polarization is 0 (s) or 1 (p). Complex and layer records expand in field order as shown below.
Slices consume the remaining slots; when slices meet, each preceding slice has its own numeric length prefix.
Fixed arrays have no prefix. Counts are integers; argument lists are limited to 16777216 slots.
Lengths and angles retain the core units: caller length unit and radians.
`rm_thinfilm_wasm_args` returns zero on failure and sets detail status 100; it clears old results.
Results and details belong to one thread-local state. Allocation and calls invalidate previous result views;
reacquire all views after memory growth. Do not retain a view across another call on the same instance.
`rm_thinfilm_wasm_error_ptr()` addresses the C error record: i32 code at byte 0, u32 set at 4,
u64 expected/found/index at 8/16/24, f64 expected_value/found_value at 32/40,
nul-terminated UTF-8 field[32] at 48 and reason[128] at 80 (208 bytes total).
Success clears the record. Failure clears results. Core codes use the C library's kind and one-based
argument position (`kind + 256 * position`); malformed calls return 100 (`bad_call`), panic capture returns 4.
`rm_thinfilm_wasm_function_count()` returns 58; `rm_thinfilm_wasm_function_name(function)` returns a static
nul-terminated name address, or zero for an unknown number. `rm_thinfilm_wasm_status_name(status)` returns
a static kind-name address; `rm_thinfilm_wasm_version()` returns the static core version string address.
Numbers 0–29 preserve C export order. Missing C functions are appended in root re-export module order,
then source order within each module. Reserved calls return 100 until part 2; their signatures below describe the core.
Integers wider than 53 bits use `f64::from_bits` slot transport; the future wrapper will expose them as BigInt.
| Number | Function | Argument slots (in order) | Result slots | Part |
|---|---|---|---|---|
| 0 | `normal_index` | index(re, im), tangential_index | re, im | 1 |
| 1 | `fresnel_reflection` | polarization, incident(re, im), transmitted(re, im), tangential_index | re, im | 1 |
| 2 | `fresnel_transmission` | polarization, incident(re, im), transmitted(re, im), tangential_index | re, im | 1 |
| 3 | `interface_reflectance` | polarization, incident(re, im), transmitted(re, im), tangential_index | value | 1 |
| 4 | `interface_transmittance` | polarization, incident(re, im), transmitted(re, im), tangential_index | value | 1 |
| 5 | `brewster_angle` | incident, transmitted | value | 1 |
| 6 | `critical_angle` | incident, transmitted | value | 1 |
| 7 | `refraction_angle` | incident, transmitted, angle | value | 1 |
| 8 | `film_reflection` | polarization, ambient, film(re, im, thickness), substrate(re, im), wavelength, angle | re, im | 1 |
| 9 | `film_transmission` | polarization, ambient, film(re, im, thickness), substrate(re, im), wavelength, angle | re, im | 1 |
| 10 | `film_reflectance` | polarization, ambient, film(re, im, thickness), substrate(re, im), wavelength, angle | value | 1 |
| 11 | `film_transmittance` | polarization, ambient, film(re, im, thickness), substrate(re, im), wavelength, angle | value | 1 |
| 12 | `internal_transmittance` | layer(re, im, thickness), tangential_index, wavelength | value | 2 |
| 13 | `cascade_reflectance` | front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal | value | 2 |
| 14 | `cascade_transmittance` | front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal | value | 2 |
| 15 | `slab_reflectance` | polarization, ambient, slab(re, im, thickness), exit, wavelength, angle | value | 2 |
| 16 | `slab_transmittance` | polarization, ambient, slab(re, im, thickness), exit, wavelength, angle | value | 2 |
| 17 | `pseudo_dielectric` | r_p(re, im), r_s(re, im), ambient, angle | re, im | 2 |
| 18 | `quarter_wave_thickness` | index, wavelength, tangential_index | value | 2 |
| 19 | `bragg_reflectance` | high, low, pairs, ambient, substrate | value | 2 |
| 20 | `bragg_bandwidth` | high, low | value | 2 |
| 21 | `ellipsometric_angles` | r_p(re, im), r_s(re, im) | [2] | 2 |
| 22 | `chromaticity` | xyz[3] | x, y | 1 |
| 23 | `cielab` | xyz[3], white[3] | L, a, b | 1 |
| 24 | `stack_reflection` | polarization, ambient, layers[], substrate(re, im), wavelength, angle | re, im | 2 |
| 25 | `stack_transmission` | polarization, ambient, layers[], substrate(re, im), wavelength, angle | re, im | 2 |
| 26 | `stack_reflectance` | polarization, ambient, layers[], substrate(re, im), wavelength, angle | value | 2 |
| 27 | `stack_transmittance` | polarization, ambient, layers[], substrate(re, im), wavelength, angle | value | 2 |
| 28 | `stack_absorptance` | polarization, ambient, layers[], substrate(re, im), wavelength, angle | value | 2 |
| 29 | `tristimulus` | spectrum_len, spectrum[], x_len, x_weights[], y_len, y_weights[], z_weights[] | X, Y, Z | 1 |
| 30 | `tir_phase_shifts` | incident, transmitted, angle | s, p | 1 |
| 31 | `tir_phase_difference` | incident, transmitted, angle | value | 1 |
| 32 | `penetration_depth` | incident, transmitted, angle, wavelength | value | 1 |
| 33 | `xyz_from_cielab` | lab[3], white[3] | X, Y, Z | 1 |
| 34 | `cielch` | lab[3] | L, C, h | 1 |
| 35 | `delta_e76` | lab1[3], lab2[3] | value | 1 |
| 36 | `delta_e2000` | lab1[3], lab2[3] | value | 1 |
| 37 | `stack_ellipsometric_angles` | ambient, layers[], substrate(re, im), wavelength, angle | [2] | 2 |
| 38 | `rho_from_angles` | psi, delta | re, im | 2 |
| 39 | `ellipsometric_nsc` | psi, delta | [3] | 2 |
| 40 | `pseudo_dielectric_from_angles` | psi, delta, ambient, angle | re, im | 2 |
| 41 | `film_phase_thickness` | ambient, film(re, im, thickness), wavelength, angle | re, im | 1 |
| 42 | `film_extremum_wavelength` | ambient, film_index, thickness, angle, order | value | 1 |
| 43 | `film_thickness_from_fringes` | ambient, film_index, angle, wavelength_1, wavelength_2 | value | 1 |
| 44 | `incoherent_stack_reflectance` | polarization, ambient, layers[], exit, wavelength, angle | value | 2 |
| 45 | `incoherent_stack_transmittance` | polarization, ambient, layers[], exit, wavelength, angle | value | 2 |
| 46 | `incoherent_stack_absorptance` | polarization, ambient, layers[], exit, wavelength, angle | value | 2 |
| 47 | `ideal_ar_index` | ambient, substrate | value | 2 |
| 48 | `quarter_wave_ar_reflectance` | ambient, film, substrate | value | 2 |
| 49 | `v_coat_thicknesses` | ambient, outer, inner, substrate, wavelength | [2] | 2 |
| 50 | `stack_layer_absorptance` | polarization, ambient, layers[], substrate(re, im), wavelength, angle, layer | value | 2 |
| 51 | `stack_layer_absorptances` | polarization, ambient, layers[], substrate(re, im), wavelength, angle, out | caller output slice | 2 |
| 52 | `stack_flux_at` | polarization, ambient, layers[], substrate(re, im), wavelength, angle, layer, depth | value | 2 |
| 53 | `stack_absorption_density` | polarization, ambient, layers[], substrate(re, im), wavelength, angle, layer, depth | value | 2 |
| 54 | `rough_reflection` | polarization, incident(re, im), transmitted(re, im), tangential_index, wavelength, roughness | re, im | 1 |
| 55 | `debye_waller_reflection` | polarization, incident(re, im), transmitted(re, im), tangential_index, wavelength, roughness | re, im | 1 |
| 56 | `rough_transmission` | polarization, incident(re, im), transmitted(re, im), tangential_index, wavelength, roughness | re, im | 1 |
| 57 | `rough_interface_reflectance` | polarization, incident(re, im), transmitted(re, im), tangential_index, wavelength, roughness | value | 1 |
