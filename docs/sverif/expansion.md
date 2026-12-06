# Expansion after release 0.1

This is a proposal inventory, not a change to PLAN.md or an implementation commitment.
Inputs: PLAN.md (scope, Adjustments, Later, C1–C10 and O1–O3), PROVENANCE.md,
all 17 spec inventories, src/lib.rs root exports, and docs/sverif/dod.md (D1–D7).
The specs and D1 already include 28 functions beyond the original 30 root exports.
Do not schedule those functions again: layer_abs/profile cover scalar layer absorption,
flux and density; rough covers single rough interfaces; inc_stack covers bare incoherent
slabs, not coherent coatings separated by incoherent layers. ellips2, color2, fringes,
ar_design and tir also already have implemented specs. This document does not verify them.

SKIPPED: upstream module and adjacent-module names/docstrings, source comparison and
fresh licence verification. No authorized local upstream text was supplied; the session
forbids network access, so no download was attempted. tmm has no pinned installed version
and may not be read before owner authorization under PROVENANCE.md. Its MIT label is the
plan's recorded licence check, not a new inspection. No upstream API completeness is claimed.
Named books/standards below were not read: all external citations have read: none and
locator: missing. Reasons are repository use cases or named textbook topics, not usage statistics.

Signature notation: every sketch is `pub fn name<T: Float>(...) -> Result<output, Error>`;
`C` means `Complex<T>`, `L` means `Layer<T>`, `Pol` means `Polarization` (sketch aliases only).
`S` expands to `polarization: Pol, ambient: T, layers: &[L], substrate: C, wavelength: T, angle: T`.
`U` is S without polarization. Array power order is [R, T, A]. All lengths share a caller
unit; angles are radians; no allocation, new dependency, bundled table or automatic dispersion.

Source/licence keys, each part of the candidate's source cell:
B = Born and Wolf, Principles of Optics, as published, book citation only; no text/code copied.
M = Macleod, Thin-Film Optical Filters, as published, book citation only.
CIE = CIE 15, as published, standard citation, equations only; table/data terms need owner check.
Repo = cited local spec/PLAN relations; new derivation, project MIT OR Apache-2.0.
All numerical routes use mpmath 1.4.1 (BSD-3-Clause) for O/S and numpy 2.5.5
(BSD-3-Clause) for X; their documentation was not read in this session.

Sizes count separate medium rows, not function counts or promises of runtime performance.
`K=2` means one Rust/spec/test row and one authorized independent oracle/fixture row;
`K=3+` requires a split into bounded stages. Existing row rules prohibit a function row
from editing tools, fixtures or shared exports; plan separate generator and export work.
`B=6` adds one row each for C, wasm, Go pure, Go cgo, ctypes and pyo3; absent pyo3
first needs a separately approved foundation. Every candidate includes that binding allowance,
not an assumption that existing binding coverage is complete. Large research items are not
startable medium rows: split into sessions of at most 40 minutes of writing plus test work.
No new lint checker is needed for the five drafts; existing gate and generator checks suffice.

| ID / kind | Name and Rust signature sketch | User reason, with source | Source / licence | Oracle routes | Size | Needs / owner |
|---|---|---|---|---|---|---|
| E1 Convenience | `interface_reflectance_at_angle(polarization: Pol, ambient: T, transmitted: C, angle: T) -> T` | Callers with an incidence angle avoid deriving xi themselves (PLAN Adjustments 2; spec/interface.yaml). | Repo + B; no data | O: Snell/Fresnel at 60 digits; S: complex-angle form; X: cosine form; P: angle/xi equivalence | K=2 + B=6 + shared exports | None; lossless ambient only; draft interface_angle.yaml |
| E2 Convenience | `stack_unpolarized_reflectance(U) -> T` | Unpolarized illumination needs the equal incident-power s/p average (PLAN s/p scope; spec/stack.yaml). | Repo + B; no data | O: independent s/p matrices and mean; S: Airy; X: numpy matrices; P: normal incidence equality | K=2 + B=6 + shared exports | Define incoherent equal-power mixture explicitly; draft unpolarized.yaml |
| E3 Convenience | `stack_power(S) -> [T; 3]` | Users building an energy budget obtain R/T/A in one call (spec/stack.yaml; D4.1–2). | Repo + B; no data | O: matrix amplitudes/flux; S: Airy; X: numpy matrix; P: empty/one-layer reductions | K=2 + B=6 + shared exports | Reuse one recursion; no clipping of A; draft stack_power.yaml |
| E4 Convenience | `stack_reflectance_wavelengths(polarization: Pol, ambient: T, layers: &[L], substrate: C, wavelengths: &[T], angle: T, out: &mut [T]) -> ()` | Spectrum callers avoid repetitive validation and output plumbing (PLAN Adjustments 2 and Later sweeps). | Repo + B; no data | O: independent per-wavelength matrices; S: Airy; X: numpy matrix grid; P: scalar agreement and empty grid | K=2 + B=6 + shared exports | Fixed indices only; caller buffers; specify partial writes; draft wavelength_sweep.yaml |
| E5 Convenience | `film_thickness_from_phase(ambient: T, film_index: T, wavelength: T, angle: T, phase: T) -> T` | A designer choosing an interference phase needs physical thickness (spec/fringes.yaml and quarterwave.yaml). | Repo + M; no data | O: solve phase relation; S: root solve; X: numpy real q; P: phase and quarter-wave identities | K=2 + B=6 + shared exports | Real propagating film; unwrapped phase; draft phase_thickness.yaml |
| E6 Sibling | `mixed_stack_power(polarization: Pol, ambient: T, layers: &[L], coherent: &[bool], exit: T, wavelength: T, angle: T) -> [T; 3]` | Coated thick substrates combine coherent coatings and incoherent bulk (PLAN Adjustment 1, O2). | Repo + B; tmm MIT recorded only, no version/read | O: intensity coupling of coherent blocks; S: convergent path sum; X: independent block matrices; P: all-coherent/all-incoherent reductions | K=5+ + B=6 + shared types/exports | O2 still holds; select inside-absorber flux convention before mathematics, then split block solver/cascade/tests |
| E7 Sibling | `stack_electric_field(S, layer: usize, depth: T) -> [C; 3]` | Local vector fields support emitter placement beyond scalar absorbed power (PLAN Adjustment 4; spec/profile.yaml). | Repo + B; no data | O: boundary-matched vector fields; S: Maxwell boundary solve; X: numpy fields; P: tangential continuity and flux reconstruction | K=3+ + B=6 + shared exports | Original profile deferral partly superseded; vector normalization and p components remain undecided |
| E8 Sibling | `rough_stack_reflectance(S, roughness: &[T]) -> T` | Coating users need a roughness value per boundary (PLAN Later; spec/rough.yaml). | Repo + B; no upstream model licence claim | O: independently specified rough-boundary recursion; S: boundary solve; X: numpy recurrence; P: zero-roughness stack | K=4+ + B=6 + shared exports | Single-interface exclusion superseded, stack model unresolved; specify Nevot-Croce versus Debye-Waller and lost diffuse power; no automatic A=1-R-T claim |
| E9 Sibling | `anisotropic_stack_power(polarization: Pol, ambient: T, tensors: &[[C; 9]], thicknesses: &[T], substrate: C, wavelength: T, angle: T) -> [T; 3]` | Birefringent coatings mix s/p responses (PLAN Later 4x4 matrices). | B topic named by PLAN; exact source/licence must be selected before reading | O: high-precision 4x4 boundary solve; S: scattering form; X: numpy linear algebra; P: isotropic reduction | K=8+ + B=6 + new types/exports | Deferral still holds: vector modes, passivity, degeneracy and stable solver research; no implementation row yet |
| E10 Sibling | `magneto_optic_stack_power(polarization: Pol, ambient: T, tensors: &[[C; 9]], thicknesses: &[T], substrate: C, wavelength: T, angle: T) -> [T; 3]` | Magneto-optic coatings require nonreciprocal coupled modes (PLAN Later). | B topic context only; exact magneto-optic source/licence unresolved | O: full tensor boundary solve; S: independent mode matching; X: numpy solver; P: zero-gyrotropy anisotropic limit | K=8+ + B=6 + new types/exports | Deferral still holds; depends on E9 and a source authorized in PROVENANCE; loss of reciprocity changes properties |
| E11 Adjacent | `sellmeier_index(wavelength: T, strengths: &[T], resonances_squared: &[T]) -> T` | Wavelength scans need dispersive caller indices (PLAN Adjustment 2; WAVE-6). | Repo topic + B; supplied coefficients have their own source terms, owner check | O: high-precision dispersion relation; S: independent rational evaluation; X: numpy; P: zero-strength vacuum limit | K=2 + B=6 in owning crate | Owner: ricemath-materials-optical (WAVE-6), not WAVE-3; coefficient units/poles/range and data terms; no new dependency here |
| E12 Adjacent | `xyz_to_linear_rgb(xyz: [T; 3], xyz_to_rgb: [[T; 3]; 3]) -> [T; 3]` | Film colour users need display coordinates (PLAN Adjustment 3 and Later sRGB). | Repo + CIE context; caller matrix has separate standard/data terms, owner check | O: high-precision matrix product; S: independent row sums; X: numpy dot; P: identity and linearity | K=2 + B=6 in owning crate | Owner: proposed colour-space crate, catalog ID unavailable, owner mapping required; sRGB encoding/white adaptation deferred; no claim CIE 15 defines sRGB |

PLAN reconciliation: sweeps were deferred because scalar calls suffice and allocation is forbidden;
E4 retains the latter restriction and requires an explicit decision that a fixed-index batch merits API space.
Mixed stacks still need O2. Per-layer absorption and scalar profiles are already specified; only the
vector field E7 is new. Rough single interfaces are specified; E8 is a separate stack-model decision.
No reason beyond the named 4x4 scope was recorded for anisotropy/magneto-optics; the solver needs
above explain continued deferral without attributing an invented reason to PLAN.md.
WAVE-6 ownership still excludes dispersion/data from this crate. Display spaces still require
standard/data review. Unit types require an API-wide owner decision and are not a function row.
Python packaging, other languages, calculator pages and platform qualification are delivery work,
not extra numerical functions; existing bindings do not establish their future done-bar coverage.

The five drafts copy the local spec field structure with status: proposed; paths in fixture/test
fields are future artifacts, not present files or authorization to edit protected paths now.
For every draft, generate both precisions from rounded inputs, compare O/S independently, derive
k and derivative scales from an independent mirror per C8, and test O/X/P via common helpers.
No reference values are handwritten. InvalidInput precedes computation in signature order;
representational failure gives NoValue. Do not widen tolerances, clamp energy budgets or use Rust
output as an oracle. Future tests must each finish under one minute. No Petri change or board read.

The session also requires docs/worker-notes/demand-e11477806865448a9cc24a4150516c87.md.
That progress record is the sole exception to the task's docs/sverif-only diff criterion;
no code, fixture, generator, settings, task plan or service state changes.

Ranked start order (use relative to scope; all candidates included):
1. E1 interface_reflectance_at_angle — draft proposed/interface_angle.yaml; decide wrapper naming and lossless-ambient restriction.
2. E2 stack_unpolarized_reflectance — draft proposed/unpolarized.yaml; approve equal incident-power mixture, not an amplitude average.
3. E3 stack_power — draft proposed/stack_power.yaml; approve [R,T,A] order and one-recursion implementation/exposure row.
4. E5 film_thickness_from_phase — draft proposed/phase_thickness.yaml; approve real propagating/unwrapped-phase domain and zero phase.
5. E4 stack_reflectance_wavelengths — draft proposed/wavelength_sweep.yaml; approve fixed indices and partial-write contract instead of a caller loop.
6. E12 xyz_to_linear_rgb — decide catalog owner, white normalization, matrix terms and boundary to encoded sRGB.
7. E11 sellmeier_index — confirm WAVE-6 scheduling, coefficient units/data terms and resonance errors there.
8. E7 stack_electric_field — choose field basis, normalization and evanescent/absorbing conventions before a draft.
9. E6 mixed_stack_power — resolve O2, approve coherent-block representation and split into dependent medium rows.
10. E8 rough_stack_reflectance — select physical rough-boundary model and diffuse-power semantics, then authorize sources.
11. E9 anisotropic_stack_power — authorize sources, tensor passivity rules and stable 4x4 solver design before sizing rows.
12. E10 magneto_optic_stack_power — complete E9 and authorize nonreciprocal tensor conventions and validation sources.
