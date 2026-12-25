"""Write the source inventory and 50-digit seam calculations; no external source text."""

import pathlib
import re
import runpy
from collections.abc import Iterator

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]

# Limits and seams come from the named local modules, not an upstream implementation.
GROUPS = {
    "brewster_angle": ("positive finite incident, transmitted", "S0"),
    "critical_angle": ("positive indices; transmitted < incident", "S1"),
    "refraction_angle": (
        "positive indices; 0 <= angle < pi/2; incident sin(angle) <= transmitted",
        "S2",
    ),
    "tir_phase_shifts": ("positive indices; transmitted < incident; critical < angle < pi/2", "S3"),
    "tir_phase_difference": ("same as tir_phase_shifts", "S3"),
    "penetration_depth": ("TIR domain as S3; positive finite wavelength", "S3"),
    "normal_index": ("index n > 0, k >= 0; tangential_index >= 0; all finite", "S4"),
    "ellipsometric_angles": ("finite nonzero complex r_p and r_s", "S7"),
    "pseudo_dielectric": (
        "finite coefficients; r_s != 0; r_p/r_s != -1; ambient > 0; 0 < angle < pi/2",
        "S8",
    ),
    "rho_from_angles": ("finite 0 <= psi < pi/2; finite delta", "S0"),
    "ellipsometric_nsc": ("finite 0 <= psi < pi/2; finite delta", "S0"),
    "pseudo_dielectric_from_angles": (
        "rho_from_angles domain; ambient > 0; 0 < angle < pi/2; rho != -1",
        "S8",
    ),
    "film_phase_thickness": (
        "ambient > 0; film n > 0, k >= 0, thickness >= 0; wavelength > 0; 0 <= angle < pi/2",
        "S4",
    ),
    "film_extremum_wavelength": (
        "ambient, film_index, thickness > 0; 0 <= angle < pi/2; q > 0; exact whole order >= 1",
        "S9",
    ),
    "film_thickness_from_fringes": (
        "ambient, film_index, wavelengths > 0; wavelengths unequal; 0 <= angle < pi/2; q > 0",
        "S9",
    ),
    "internal_transmittance": (
        "layer n > 0, k >= 0, thickness >= 0; xi >= 0; wavelength > 0",
        "S4",
    ),
    "cascade_reflectance": (
        "all inputs finite in [0,1]; 1 - front_reflectance_back back_reflectance internal^2 > 0",
        "S10",
    ),
    "cascade_transmittance": (
        "all inputs finite in [0,1]; same positive denominator as cascade_reflectance",
        "S10",
    ),
    "quarter_wave_thickness": ("index, wavelength > 0; 0 <= tangential_index < index", "S9"),
    "bragg_reflectance": ("high, low, ambient, substrate > 0; pairs exact u32", "S11"),
    "ideal_ar_index": ("ambient, substrate > 0; all finite", "S0"),
    "quarter_wave_ar_reflectance": ("ambient, film, substrate > 0; all finite", "S0"),
    "v_coat_thicknesses": (
        "all inputs finite positive; equal indices or bc > 0, ae >= 0, a != 0 (S13)",
        "S13",
    ),
    "bragg_bandwidth": ("high, low finite positive", "S12"),
}
for _name in (
    "fresnel_reflection",
    "fresnel_transmission",
    "interface_reflectance",
    "interface_transmittance",
):
    GROUPS[_name] = (
        (
            "incident/transmitted n > 0, k >= 0; xi >= 0; finite; nonzero Fresnel denominator; "
            "transmittance requires incident flux > 0"
        ),
        "S5",
    )
for _name in (
    "rough_reflection",
    "debye_waller_reflection",
    "rough_transmission",
    "rough_interface_reflectance",
):
    GROUPS[_name] = ("Fresnel domain S5; wavelength > 0; roughness >= 0; all finite", "S6")
for _name in ("film_reflection", "film_transmission", "film_reflectance", "film_transmittance"):
    GROUPS[_name] = (
        (
            "ambient > 0; film n > 0, k >= 0, thickness >= 0; substrate n > 0, k >= 0; "
            "wavelength > 0; 0 <= angle < pi/2; nonzero Airy denominator"
        ),
        "S5",
    )
for _name in ("slab_reflectance", "slab_transmittance"):
    GROUPS[_name] = (
        (
            "ambient, exit > 0; slab n > 0, k >= 0, thickness >= 0; wavelength > 0; "
            "0 <= angle < pi/2; positive incident flux and cascade denominator"
        ),
        "S5, S10",
    )


def inventory() -> Iterator[str]:
    """Enumerate public declarations, including associated and Float trait methods."""
    for path in sorted((ROOT / "src").rglob("*.rs")):
        relative = path.relative_to(ROOT).as_posix()
        code = "\n".join(
            line for line in path.read_text().splitlines() if not line.lstrip().startswith("//")
        )
        for match in re.finditer(r"pub (?:const )?fn (\w+)([^{]*)", code):
            name, signature = match.groups()
            if relative == "src/uncertain.rs" or relative.startswith("src/uncertain/"):
                reason = "Not in scope: uncertainty API (already propagates uncertainty)"
                limits, seams = "—", "—"
            elif relative in ("src/complex.rs", "src/types.rs"):
                reason = "Not in scope: numeric helper or constructor"
                limits, seams = "—", "—"
            elif "&[" in signature or "&mut [" in signature:
                reason = "Not in scope: arrays, slices, batch or output buffer"
                limits, seams = "—", "—"
            elif "[T;" in signature.split("->")[0]:
                reason = "Not in scope: takes arrays"
                limits, seams = "—", "—"
            elif name in ("batch_kernel", "force_scalar_kernel"):
                reason = "Not in scope: kernel selection helper"
                limits, seams = "—", "—"
            else:
                reason = "In scope"
                limits, seams = GROUPS[name]
            yield f"| `{relative}::{name}` | {reason} | {limits} | {seams} |"
        if relative == "src/float.rs":
            for name in re.findall(r"^\s*fn (\w+)\([^;\n]*;", code, re.MULTILINE):
                yield (
                    f"| `{relative}::Float::{name}` | Not in scope: sealed numeric helper | — | — |"
                )


def seam_numbers() -> str:
    """Compute representative value steps and one-sided slopes at 50 digits."""
    n = mp.mpf("1.5")
    zero = mp.mpf(0)
    bandwidth_slope = 2 / (mp.pi * n)
    sigma = mp.mpf("0.001")
    rows = [
        ("S12: high crosses low=1.5", zero, -bandwidth_slope, bandwidth_slope, sigma),
        ("S7: arg(-1+i y), y crosses 0", 2 * mp.pi, -mp.mpf(1), -mp.mpf(1), sigma),
        ("S6: roughness=0 (analytic extension)", zero, zero, zero, sigma),
        ("S11: ambient crosses substrate=1.5, pairs=0", zero, zero, zero, sigma),
        ("S11: high crosses low=1.5, pairs=4, ambient=substrate=1", zero, zero, zero, sigma),
    ]
    # An actual normal-index critical seam, with xi as the independent variable.
    h = mp.mpf("1e-30")
    qleft = mp.sqrt(n * n - (n - h) ** 2)
    qright = mp.sqrt((n + h) ** 2 - n * n)
    rows += [
        ("S4: Re q at xi=n=1.5", zero, -n / qleft, zero, sigma),
        ("S4: Im q at xi=n=1.5", zero, zero, n / qright, sigma),
    ]
    lines = [
        (
            "| Seam and representative slice | Absolute value step | Left slope | Right slope | "
            "Typical output std_dev | Result |"
        ),
        "|---|---:|---:|---:|---:|---|",
    ]
    for name, step, left, right, std_dev in rows:
        result = "corner" if abs(step) <= std_dev / 100 else "jump"
        values = [str(mp.nstr(v, 18)) for v in (step, left, right, std_dev)]
        lines.append(f"| {name} | " + " | ".join(values) + f" | {result} |")
    lines += [
        "",
        "The following probes approach excluded domain edges at distance 1e-20.",
        "There is no numeric step to an error outcome. N/A denotes the invalid side.",
        "",
        "| Edge and crossing variable | Value at valid probe | Left slope | Right slope | Result |",
        "|---|---:|---:|---:|---|",
    ]
    for name, fn, at, valid_side in edge_functions():
        value = mp.nstr(fn(at), 18)
        slope = mp.nstr(mp.diff(fn, at), 18)
        left, right = (slope, "N/A") if valid_side == "left" else ("N/A", slope)
        lines.append(f"| {name} | {value} | {left} | {right} | domain edge |")
    return "\n".join(lines)


def edge_functions() -> list:
    """Independent local relations on the valid side of each kind of domain edge."""
    n = mp.mpf("1.5")
    critical = mp.asin(1 / n)
    h = mp.mpf("1e-20")

    # mpmath builds its scalar operators dynamically; convert at arithmetic boundaries.
    def q(x: object) -> object:
        value = mp.mpf(x)
        return mp.sqrt(n * n - value * value)

    def w(angle: object) -> object:
        return mp.sqrt(mp.sin(angle) ** 2 - (1 / n) ** 2)

    def phase_s(angle: object) -> object:
        return -2 * mp.atan2(w(angle), mp.cos(angle))

    def phase_p(angle: object) -> object:
        return -2 * mp.atan2(w(angle), mp.cos(angle) / (n * n))

    return [
        ("S1: transmitted -> incident=1.5", lambda x: mp.asin(x / n), n - h, "left"),
        (
            "S2: angle -> critical, ni=1.5 nt=1",
            lambda x: mp.asin(n * mp.sin(x)),
            critical - h,
            "left",
        ),
        ("S3: s phase, angle -> critical", phase_s, critical + h, "right"),
        ("S3: p phase, angle -> critical", phase_p, critical + h, "right"),
        (
            "S3: phase difference, angle -> critical",
            lambda x: mp.mpf(phase_p(x)) - mp.mpf(phase_s(x)),
            critical + h,
            "right",
        ),
        (
            "S3: penetration depth, wavelength=550",
            lambda x: 550 / (2 * mp.pi * n * mp.mpf(w(x))),
            critical + h,
            "right",
        ),
        (
            "S9: quarter-wave thickness, xi -> 1.5",
            lambda x: 550 / (4 * mp.mpf(q(x))),
            n - h,
            "left",
        ),
        ("S9: extremum wavelength, d=100 order=2", lambda x: 200 * mp.mpf(q(x)), n - h, "left"),
        (
            "S9: fringe wavelength_1 -> wavelength_2=550, q=1",
            lambda x: x * 550 / (2 * abs(x - 550)),
            550 - h,
            "left",
        ),
        (
            "S9: fringe wavelength_1 -> wavelength_2=550, q=1",
            lambda x: x * 550 / (2 * abs(x - 550)),
            550 + h,
            "right",
        ),
        (
            "S10: cascade denominator, internal -> 1, other inputs=1",
            lambda x: x / (1 - x * x),
            1 - h,
            "left",
        ),
        (
            "S13: outer thickness, inner -> 3; ambient=1 outer=1.5 substrate=4",
            lambda x: (
                550
                * mp.atan2(n * mp.sqrt(3 * (x * x - 4)), mp.sqrt((9 - x * x) * (4 - n * n)))
                / (2 * mp.pi * n)
            ),
            3 - h,
            "left",
        ),
        (
            "S13: inner thickness on the same boundary",
            lambda x: (
                550
                * mp.atan2(x * mp.sqrt(3 * (4 - n * n)), mp.sqrt((9 - x * x) * (x * x - 4)))
                / (2 * mp.pi * x)
            ),
            3 - h,
            "left",
        ),
    ]


def other_languages() -> str:
    """Release notes of the Excel, Python and R forms."""
    excel = (
        "The Excel add-in and the XLL have a function with the suffix `_U` for each "
        + "in-scope method (38 functions). The same name cannot work, because a cell holds "
        + "one number. Plain formulas do not change."
    )
    python_r = (
        "Python and R: each in-scope function accepts uncertain numbers under its plain "
        + "name; plain calls do not change. The user pages are `python/README.md`, "
        + "`docs/python.md` and `r/README.md`."
    )
    return excel + "\n" + python_r


def go_section() -> str:
    """Go forms: the reasoned list is read from the coverage test, so the two agree."""
    src = (ROOT / "tests/go_uncertain_coverage.rs").read_text()
    reasons = dict(re.findall(r'const (REASON_\w+): &str =\s*"([^"]*)";', src))
    block = src.split("const NO_GO_FORM", 1)[1].split("];", 1)[0]
    skipped = re.findall(r'\("(\w+)", (REASON_\w+)\)', block)
    intro = (
        "Go: each in-scope function has a `U` form (`Measured` inputs, a `Result` with "
        + "value, standard deviation and gradient) and a `Propagate` form (slices and a "
        + "correlation matrix). Plain calls do not change. The user page is `docs/go.md`. "
        + "`tests/go_uncertain_coverage.rs` runs in the gate and fails when one form is "
        + "removed. These functions have no Go form, each for the reason given:"
    )
    lines = [intro, ""]
    for name, key in skipped:
        lines.append(f"- `{name}`: {reasons[key]}")
    return "\n".join(lines)


def main() -> None:
    """Write a reproducible inventory and the calculated seam table."""
    page = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    functions_page = (ROOT / "docs/pages/functions.md").read_text()
    plain = page["plain_words"](functions_page)
    descriptions = "\n\n".join(
        f"### {name}\n\n{page['PLAIN']} {text}" for name, text in plain.items()
    )
    text = f"""# Numbers with uncertainty: scope

{page["LANGUAGES"]}

A plain call continues to return the same result. This page records the proposed scope
for numbers with uncertainty; it does not add that API. Inputs and results use the caller's
length unit, dimensionless indices and radians. Array inputs remain outside this scope,
including fixed-size color triples. Small records returned from scalar inputs are in scope.
An integer parameter such as an interference order or pair count stays exact.

## Release notes

The current plain API is pinned for both floating-point types. The scope includes scalar
optical calculations and excludes arrays, batch calls and numeric helpers.

Java has a same-name `Measured` overload for each in-scope method; plain calls do not change.

{other_languages()}

{go_section()}

## What each calculation gives you

{descriptions}

## Technical notes

Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py`; do not edit by hand.
Local sources only: the declarations and checks in `src/`, including the shared checks
in `src/error.rs`. No outside text was read. Run the generator with mpmath installed.
All accepted numeric inputs must be finite; every optical result must be finite, otherwise
`NoValue` is returned. Overflow, underflow, signed zero and rounding are floating-point
limits rather than additional physical regimes. f32 has the same mathematical domain as
f64, but a smaller representable range. A zero denominator or a nonfinite result is an error,
not a numeric jump to be propagated as a finite uncertainty.

## Complete public function inventory

The path disambiguates methods with the same name. Re-exports denote the same function.
The sealed Float methods are listed for completeness; private implementation methods are excluded.

| Public function | Decision | Input limits | Seam notes |
|---|---|---|---|
{chr(10).join(inventory())}

## Seam definitions and domain edges

A seam is a formula branch, a phase wrap, an absolute value, or a change between propagating
and evanescent waves. There are no internal optical data tables or clamps in the in-scope
functions. Source locators below name the local functions, not a publication.

- S0: `angles::brewster_angle`, `ellipsometry::rho_from_angles`, `ellipsometric_nsc`,
  `quarterwave::ideal_ar_index`, `quarter_wave_ar_reflectance`: smooth on the stated open
  domains. Zero psi is a one-sided boundary, with a smooth analytic extension. No internal seam.
- S1: `angles::critical_angle`: the factored-gap versus scaled-gap branch has identical
  mathematical values and derivatives (step 0, slopes equal). It selects a representable
  algebraic form at overflow/underflow. At transmitted=incident, the valid-side angle tends
  to pi/2 with slope +infinity with respect to transmitted. The other side is `NoValue`.
- S2: `angles::refraction_angle`: at incident sin(angle)=transmitted, angle tends to pi/2
  with slope +infinity with respect to angle from below; above is `NoValue`.
- S3: `angles::tir_phase_shifts`, `tir_phase_difference`, `penetration_depth`: the critical
  angle is an excluded domain edge. Both phases approach 0 with slope -infinity from above;
  the p-minus-s difference also has slope -infinity. Penetration depth approaches +infinity,
  slope -infinity. Below is `NoValue`. At grazing incidence the phases tend to -pi; the
  difference tends to 0 and depth remains finite, but the endpoint is excluded.
- S4: `interface::normal_index` and its callers: lossless k=0, xi=n is a square-root branch
  point. q is continuous, with unbounded one-sided derivatives of Re q below and Im q above.
  Positive absorption k>0 smooths this seam. Uncertainty calls treat the multidimensional
  critical point as no-slope when its two-standard-deviation neighborhood is reached;
  exact measured calls still return the plain value with zero standard deviation.
  `internal_transmittance` changes from 1 below
  to exp(-4 pi d sqrt(xi^2-n^2)/wavelength) above: step 0, slopes 0 and -infinity for d>0.
  `film_phase_thickness` multiplies q by 2 pi d/wavelength, preserving its seam.
- S5: Fresnel, film and slab functions inherit S4 at each lossless medium's critical xi.
  Individual interface amplitudes have zero step but generally unbounded slopes.
  In a finite film, the internal q branch can cancel in the complete solution: its
  mathematical limit can be smooth even though the Airy expression at exactly q=0
  gives a zero denominator and the current call returns `NoValue`. A distribution
  crossing that point must retain this possible error outcome. For a single interface
  ni=1.5, nt=1, s polarization and xi=1, reflected power has step 0, slopes +infinity and 0;
  transmitted power has step 0, slopes -infinity and 0. Multilayer resonances are smooth
  unless their denominator vanishes (then `NoValue`). Reflection zeros are smooth for
  power, but phase at a zero has no defined angle. No additional Airy formula branch.
- S6: rough functions inherit S5. The exact roughness=0 branch joins the exponential
  formula with step 0 and slopes 0 on both sides of its analytic extension. Only nonnegative
  roughness is accepted. Underflow of an exponential is a representability limit.
- S7: `ellipsometry::ellipsometric_angles`: Delta wraps at the negative real axis of
  r_p conj(r_s). Its signed step is -2 pi for increasing relative argument, +2 pi for
  increasing imaginary component across the negative axis. Psi is smooth there. At either
  coefficient zero, the call is `NoValue`; phase has no unique limit. Use circular statistics
  across the phase wrap, not a linear uncertainty interval.
- S8: pseudo dielectric functions have poles at r_s=0 or rho=-1; these have no finite step
  or two-sided finite slopes. Angle=0 and pi/2 are excluded edges. At psi=0 the angle form
  is smooth. These poles are domain exclusions rather than finite corners or jumps.
- S9: thickness and fringe functions have a square-root edge q=0: quarter-wave thickness
  diverges (+infinity slope with respect to xi), extremum wavelength tends to zero
  (-infinity slope), fringe thickness diverges. The other side is `NoValue`. Fringe
  wavelength_1=wavelength_2 is an excluded pole, with +infinity/-infinity slopes from
  below/above when wavelength_1 varies. Interference order is discrete, not a seam in a
  real uncertainty variable.
- S10: cascade denominator=0 is an excluded pole; approaching it can diverge, with no
  two-sided finite slopes or step. Endpoints 0 and 1 of power inputs are domain edges,
  not clamping branches. Slabs also inherit S4 and S5.
- S11: `quarterwave::bragg_reflectance`: pairs=0 uses the bare-interface formula; pairs is
  exact, so there is no derivative across this discrete branch. Its ambient.max(substrate)
  scaling has step 0 and equal slopes, both 0 at equality. For pairs>0 the tanh form is
  smooth, including high=low; with ambient=substrate its slopes are both 0 there.
- S12: `quarterwave::bragg_bandwidth`: abs(high-low) has a corner at equal indices,
  step 0, slopes -2/(pi low) and +2/(pi low) as high crosses low.
- S13: `quarterwave::v_coat_thicknesses`: let m=sqrt(ambient substrate),
  a=substrate-ambient, b=inner-m, c=m-outer, e=outer sqrt(substrate)-inner sqrt(ambient).
  bc>0, ae>=0, a!=0 selects a valid solution. bc=0 or a=0 is excluded except the all-equal
  branch. At e=0 with bc>0, both phases approach pi/2, thicknesses wavelength/(4 outer)
  and wavelength/(4 inner), generally with unbounded valid-side slopes. The other side
  is `NoValue`. The all-equal point returns those quarter-wave thicknesses, but nearby
  unequal indices may have no solution or path-dependent limits. Thus no universal
  two-sided slope or step exists there. Treat a distribution crossing a solution boundary
  as a possible error outcome, not a finite propagated standard deviation.

## Algebraic representation branches

The complex square-root implementation selects x>=0 versus x<0 and rescales when
max(abs(x),abs(y)) exceeds MAX/4. Smith division selects abs(real denominator)>=
abs(imaginary denominator). Away from a zero or the complex negative-real branch cut,
these are equal algebraic representations: their mathematical value step is 0 and
their one-sided slopes agree, so the rule classifies them as corners (smooth joins).
The forward optical root for passive indices never crosses the negative-real cut
through negative absorption; at k=0 the propagating/evanescent branch is S4.
These internal helper branches introduce rounding differences, not new physical regimes.
The rescaled critical-angle formula in S1 has the same interpretation. The discrete
polarization and roughness-formula selector choose different public functions; no
uncertainty slope is taken across a discrete choice.

## Calculated seam values

mpmath {mp.__version__}, 50 decimal digits. The generator uses the equations above, not
calls into the Rust library. Values are printed to 18 significant digits. For the singular
q derivatives the finite probes are xi=n +/- 1e-30; they grow without bound as the probe
shrinks. The exact limiting value step is zero. Other rows are exact analytic limits.
A step at most 1% of the chosen typical output std_dev is classified as **corner**;
this rule also calls a smooth join a corner. A larger step is a **jump**. These typical
std_dev values (0.001 dimensionless or radians; 1 length unit for thickness) are explicit
illustrative caller assumptions, not promises about an instrument. Every continuous
in-scope seam listed above has step 0, hence corner for either typical std_dev. A domain
error has no numeric step and cannot be assigned either numeric classification.

{seam_numbers()}

The critical-edge phase, power and thickness limits in S1-S5 and S9 use the same square-root
as the q probes, so their infinite slopes denote mathematical limits rather than fabricated
finite estimates. Slopes are with respect to the crossing variable stated in the seam note;
all other inputs and discrete polarization are held fixed. There is no claim of a single
slope at a multidimensional singularity.

{page["FOOTER"]}
"""
    (ROOT / "docs/uncertainty-scope.md").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(50):
        main()
