Plan: 14 functions of this row have no C export yet (incoherent_stack_*, ideal_ar_index, quarter_wave_ar_reflectance, v_coat_thicknesses, stack_layer_absorptance(s), stack_flux_at, stack_absorption_density, stack_ellipsometric_angles, rho_from_angles, ellipsometric_nsc, pseudo_dielectric_from_angles).
Owner rule (1) allows adding them in capi/ (appended), with header (tools/gen_capi.py), docs/c-api.md and smoke.c checks.
Then bind all 29 in python/ricemath_thinfilm and write python/tests/test_part2.py.
- 00:05 read python package, capi lib.rs macros, gen_capi.py. Next: add exports.
- 2026-12-03T14:05:49Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-206d1698bda647f98bc809c1edaa3dea.md.
- 2026-12-03T14:08:49Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: capi/include/ricemath_thinfilm.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-206d1698bda647f98bc809c1edaa3dea.md, python/ricemath_thinfilm/_native.py, tools/gen_capi.py.
