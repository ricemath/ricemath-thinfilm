import enum
from collections.abc import Iterator, Sequence
from typing import Final, TypeAlias, overload

__version__: Final[str]
__all__ = [
    "XYZ",
    "Chromaticity",
    "Complex",
    "InvalidInputError",
    "LCh",
    "Lab",
    "Layer",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "PhaseShifts",
    "Polarization",
    "ThinfilmError",
    "UnknownError",
    "bragg_bandwidth",
    "bragg_bandwidth_f32",
    "bragg_reflectance",
    "bragg_reflectance_f32",
    "brewster_angle",
    "brewster_angle_f32",
    "cascade_reflectance",
    "cascade_reflectance_f32",
    "cascade_transmittance",
    "cascade_transmittance_f32",
    "chromaticity",
    "chromaticity_f32",
    "cielab",
    "cielab_f32",
    "cielch",
    "cielch_f32",
    "critical_angle",
    "critical_angle_f32",
    "debye_waller_reflection",
    "debye_waller_reflection_f32",
    "delta_e76",
    "delta_e76_f32",
    "delta_e2000",
    "delta_e2000_f32",
    "ellipsometric_angles",
    "ellipsometric_angles_f32",
    "ellipsometric_nsc",
    "ellipsometric_nsc_f32",
    "film_extremum_wavelength",
    "film_extremum_wavelength_f32",
    "film_phase_thickness",
    "film_phase_thickness_f32",
    "film_reflectance",
    "film_reflectance_f32",
    "film_reflection",
    "film_reflection_f32",
    "film_thickness_from_fringes",
    "film_thickness_from_fringes_f32",
    "film_transmission",
    "film_transmission_f32",
    "film_transmittance",
    "film_transmittance_f32",
    "fresnel_reflection",
    "fresnel_reflection_f32",
    "fresnel_transmission",
    "fresnel_transmission_f32",
    "ideal_ar_index",
    "ideal_ar_index_f32",
    "incoherent_stack_absorptance",
    "incoherent_stack_absorptance_f32",
    "incoherent_stack_reflectance",
    "incoherent_stack_reflectance_f32",
    "incoherent_stack_transmittance",
    "incoherent_stack_transmittance_f32",
    "interface_reflectance",
    "interface_reflectance_f32",
    "interface_transmittance",
    "interface_transmittance_f32",
    "internal_transmittance",
    "internal_transmittance_f32",
    "normal_index",
    "normal_index_f32",
    "penetration_depth",
    "penetration_depth_f32",
    "pseudo_dielectric",
    "pseudo_dielectric_f32",
    "pseudo_dielectric_from_angles",
    "pseudo_dielectric_from_angles_f32",
    "quarter_wave_ar_reflectance",
    "quarter_wave_ar_reflectance_f32",
    "quarter_wave_thickness",
    "quarter_wave_thickness_f32",
    "refraction_angle",
    "refraction_angle_f32",
    "rho_from_angles",
    "rho_from_angles_f32",
    "rough_interface_reflectance",
    "rough_interface_reflectance_f32",
    "rough_reflection",
    "rough_reflection_f32",
    "rough_transmission",
    "rough_transmission_f32",
    "slab_reflectance",
    "slab_reflectance_f32",
    "slab_transmittance",
    "slab_transmittance_f32",
    "stack_absorptance",
    "stack_absorptance_f32",
    "stack_absorption_density",
    "stack_absorption_density_f32",
    "stack_ellipsometric_angles",
    "stack_ellipsometric_angles_f32",
    "stack_flux_at",
    "stack_flux_at_f32",
    "stack_layer_absorptance",
    "stack_layer_absorptance_f32",
    "stack_layer_absorptances",
    "stack_layer_absorptances_f32",
    "stack_reflectance",
    "stack_reflectance_f32",
    "stack_reflection",
    "stack_reflection_f32",
    "stack_transmission",
    "stack_transmission_f32",
    "stack_transmittance",
    "stack_transmittance_f32",
    "tir_phase_difference",
    "tir_phase_difference_f32",
    "tir_phase_shifts",
    "tir_phase_shifts_f32",
    "tristimulus",
    "tristimulus_f32",
    "v_coat_thicknesses",
    "v_coat_thicknesses_f32",
    "xyz_from_cielab",
    "xyz_from_cielab_f32",
]
_Z: TypeAlias = complex | Complex
_V: TypeAlias = Sequence[float]
_Pol: TypeAlias = Polarization | int
_L: TypeAlias = Layer | tuple[complex, float]

class Polarization(enum.IntEnum):
    S = 0
    P = 1

class _Fields:
    def __iter__(self) -> Iterator[float]: ...

class Complex(_Fields):
    re: float
    im: float
    def __init__(self, re: float, im: float) -> None: ...
    def __complex__(self) -> complex: ...

class Layer(_Fields):
    index: complex
    thickness: float
    def __init__(self, index: complex, thickness: float) -> None: ...

class PhaseShifts(_Fields):
    s: float
    p: float
    def __init__(self, s: float, p: float) -> None: ...

class Chromaticity(_Fields):
    x: float
    y: float
    def __init__(self, x: float, y: float) -> None: ...

class XYZ(_Fields):
    x: float
    y: float
    z: float
    def __init__(self, x: float, y: float, z: float) -> None: ...

class Lab(_Fields):
    lightness: float
    a: float
    b: float
    def __init__(self, lightness: float, a: float, b: float) -> None: ...

class LCh(_Fields):
    lightness: float
    chroma: float
    hue: float
    def __init__(self, lightness: float, chroma: float, hue: float) -> None: ...

class LibraryNotFoundError(OSError): ...

class ThinfilmError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

class InvalidInputError(ThinfilmError, ValueError): ...
class NoValueError(ThinfilmError, ArithmeticError): ...
class NullPointerError(ThinfilmError, ValueError): ...
class PanicError(ThinfilmError, RuntimeError): ...
class UnknownError(ThinfilmError, RuntimeError): ...

def brewster_angle(incident: float, transmitted: float) -> float: ...
def critical_angle(incident: float, transmitted: float) -> float: ...
def refraction_angle(incident: float, transmitted: float, angle: float) -> float: ...
def tir_phase_shifts(incident: float, transmitted: float, angle: float) -> PhaseShifts: ...
def tir_phase_difference(incident: float, transmitted: float, angle: float) -> float: ...
def penetration_depth(
    incident: float, transmitted: float, angle: float, wavelength: float
) -> float: ...
def tristimulus(spectrum: _V, x_weights: _V, y_weights: _V, z_weights: _V) -> XYZ: ...
def chromaticity(xyz: _V) -> Chromaticity: ...
def cielab(xyz: _V, white: _V) -> Lab: ...
def xyz_from_cielab(lab: _V, white: _V) -> XYZ: ...
def cielch(lab: _V) -> LCh: ...
def delta_e76(lab1: _V, lab2: _V) -> float: ...
def delta_e2000(lab1: _V, lab2: _V) -> float: ...
def normal_index(index: _Z, tangential_index: float) -> Complex: ...
def fresnel_reflection(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> Complex: ...
def fresnel_transmission(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> Complex: ...
def interface_reflectance(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> float: ...
def interface_transmittance(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> float: ...
def rough_reflection(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
def debye_waller_reflection(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
def rough_transmission(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
def rough_interface_reflectance(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> float: ...
def film_reflection(
    polarization: _Pol, ambient: float, film: _L, substrate: _Z, wavelength: float, angle: float
) -> Complex: ...
def film_transmission(
    polarization: _Pol, ambient: float, film: _L, substrate: _Z, wavelength: float, angle: float
) -> Complex: ...
def film_reflectance(
    polarization: _Pol, ambient: float, film: _L, substrate: _Z, wavelength: float, angle: float
) -> float: ...
def film_transmittance(
    polarization: _Pol, ambient: float, film: _L, substrate: _Z, wavelength: float, angle: float
) -> float: ...
def film_phase_thickness(ambient: float, film: _L, wavelength: float, angle: float) -> Complex: ...
def film_extremum_wavelength(
    ambient: float, film_index: float, thickness: float, angle: float, order: float
) -> float: ...
def film_thickness_from_fringes(
    ambient: float, film_index: float, angle: float, wavelength_1: float, wavelength_2: float
) -> float: ...
def brewster_angle_f32(incident: float, transmitted: float) -> float: ...
def critical_angle_f32(incident: float, transmitted: float) -> float: ...
def refraction_angle_f32(incident: float, transmitted: float, angle: float) -> float: ...
def tir_phase_shifts_f32(incident: float, transmitted: float, angle: float) -> PhaseShifts: ...
def tir_phase_difference_f32(incident: float, transmitted: float, angle: float) -> float: ...
def penetration_depth_f32(
    incident: float, transmitted: float, angle: float, wavelength: float
) -> float: ...
def tristimulus_f32(spectrum: _V, x_weights: _V, y_weights: _V, z_weights: _V) -> XYZ: ...
def chromaticity_f32(xyz: _V) -> Chromaticity: ...
def cielab_f32(xyz: _V, white: _V) -> Lab: ...
def xyz_from_cielab_f32(lab: _V, white: _V) -> XYZ: ...
def cielch_f32(lab: _V) -> LCh: ...
def delta_e76_f32(lab1: _V, lab2: _V) -> float: ...
def delta_e2000_f32(lab1: _V, lab2: _V) -> float: ...
def normal_index_f32(index: _Z, tangential_index: float) -> Complex: ...
def fresnel_reflection_f32(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> Complex: ...
def fresnel_transmission_f32(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> Complex: ...
def interface_reflectance_f32(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> float: ...
def interface_transmittance_f32(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> float: ...
def rough_reflection_f32(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
def debye_waller_reflection_f32(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
def rough_transmission_f32(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
def rough_interface_reflectance_f32(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> float: ...
def film_reflection_f32(
    polarization: _Pol, ambient: float, film: _L, substrate: _Z, wavelength: float, angle: float
) -> Complex: ...
def film_transmission_f32(
    polarization: _Pol, ambient: float, film: _L, substrate: _Z, wavelength: float, angle: float
) -> Complex: ...
def film_reflectance_f32(
    polarization: _Pol, ambient: float, film: _L, substrate: _Z, wavelength: float, angle: float
) -> float: ...
def film_transmittance_f32(
    polarization: _Pol, ambient: float, film: _L, substrate: _Z, wavelength: float, angle: float
) -> float: ...
def film_phase_thickness_f32(
    ambient: float, film: _L, wavelength: float, angle: float
) -> Complex: ...
def film_extremum_wavelength_f32(
    ambient: float, film_index: float, thickness: float, angle: float, order: float
) -> float: ...
def film_thickness_from_fringes_f32(
    ambient: float, film_index: float, angle: float, wavelength_1: float, wavelength_2: float
) -> float: ...
def internal_transmittance(layer: _L, tangential_index: float, wavelength: float) -> float: ...
def cascade_reflectance(
    front_reflectance: float,
    front_transmittance: float,
    front_reflectance_back: float,
    front_transmittance_back: float,
    back_reflectance: float,
    internal: float,
) -> float: ...
def cascade_transmittance(
    front_transmittance: float,
    front_reflectance_back: float,
    back_reflectance: float,
    back_transmittance: float,
    internal: float,
) -> float: ...
@overload
def slab_reflectance(
    polarization: _Pol, ambient: float, slab: Layer, exit: float, wavelength: float, angle: float
) -> float: ...
@overload
def slab_reflectance(
    polarization: _Pol,
    ambient: float,
    slab: tuple[complex, float],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def slab_transmittance(
    polarization: _Pol, ambient: float, slab: Layer, exit: float, wavelength: float, angle: float
) -> float: ...
@overload
def slab_transmittance(
    polarization: _Pol,
    ambient: float,
    slab: tuple[complex, float],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_reflectance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[Layer],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_reflectance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_transmittance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[Layer],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_transmittance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_absorptance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[Layer],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_absorptance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
def quarter_wave_thickness(index: float, wavelength: float, tangential_index: float) -> float: ...
def bragg_reflectance(
    high: float, low: float, pairs: int, ambient: float, substrate: float
) -> float: ...
def ideal_ar_index(ambient: float, substrate: float) -> float: ...
def quarter_wave_ar_reflectance(ambient: float, film: float, substrate: float) -> float: ...
def v_coat_thicknesses(
    ambient: float, outer: float, inner: float, substrate: float, wavelength: float
) -> tuple[float, float]: ...
def bragg_bandwidth(high: float, low: float) -> float: ...
def stack_reflection(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
def stack_transmission(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
def stack_reflectance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
def stack_transmittance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
def stack_absorptance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
def stack_layer_absorptance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
    layer: int,
) -> float: ...
def stack_layer_absorptances(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> tuple[float, ...]: ...
def stack_flux_at(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
    layer: int,
    depth: float,
) -> float: ...
def stack_absorption_density(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
    layer: int,
    depth: float,
) -> float: ...
def ellipsometric_angles(r_p: _Z, r_s: _Z) -> tuple[float, float]: ...
def pseudo_dielectric(r_p: _Z, r_s: _Z, ambient: float, angle: float) -> Complex: ...
def stack_ellipsometric_angles(
    ambient: float, layers: Sequence[_L], substrate: _Z, wavelength: float, angle: float
) -> tuple[float, float]: ...
def rho_from_angles(psi: float, delta: float) -> Complex: ...
def ellipsometric_nsc(psi: float, delta: float) -> tuple[float, float, float]: ...
def pseudo_dielectric_from_angles(
    psi: float, delta: float, ambient: float, angle: float
) -> Complex: ...
def internal_transmittance_f32(layer: _L, tangential_index: float, wavelength: float) -> float: ...
def cascade_reflectance_f32(
    front_reflectance: float,
    front_transmittance: float,
    front_reflectance_back: float,
    front_transmittance_back: float,
    back_reflectance: float,
    internal: float,
) -> float: ...
def cascade_transmittance_f32(
    front_transmittance: float,
    front_reflectance_back: float,
    back_reflectance: float,
    back_transmittance: float,
    internal: float,
) -> float: ...
@overload
def slab_reflectance_f32(
    polarization: _Pol, ambient: float, slab: Layer, exit: float, wavelength: float, angle: float
) -> float: ...
@overload
def slab_reflectance_f32(
    polarization: _Pol,
    ambient: float,
    slab: tuple[complex, float],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def slab_transmittance_f32(
    polarization: _Pol, ambient: float, slab: Layer, exit: float, wavelength: float, angle: float
) -> float: ...
@overload
def slab_transmittance_f32(
    polarization: _Pol,
    ambient: float,
    slab: tuple[complex, float],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_reflectance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[Layer],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_reflectance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_transmittance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[Layer],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_transmittance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_absorptance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[Layer],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def incoherent_stack_absorptance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
def quarter_wave_thickness_f32(
    index: float, wavelength: float, tangential_index: float
) -> float: ...
def bragg_reflectance_f32(
    high: float, low: float, pairs: int, ambient: float, substrate: float
) -> float: ...
def ideal_ar_index_f32(ambient: float, substrate: float) -> float: ...
def quarter_wave_ar_reflectance_f32(ambient: float, film: float, substrate: float) -> float: ...
def v_coat_thicknesses_f32(
    ambient: float, outer: float, inner: float, substrate: float, wavelength: float
) -> tuple[float, float]: ...
def bragg_bandwidth_f32(high: float, low: float) -> float: ...
def stack_reflection_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
def stack_transmission_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
def stack_reflectance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
def stack_transmittance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
def stack_absorptance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
def stack_layer_absorptance_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
    layer: int,
) -> float: ...
def stack_layer_absorptances_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> tuple[float, ...]: ...
def stack_flux_at_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
    layer: int,
    depth: float,
) -> float: ...
def stack_absorption_density_f32(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
    layer: int,
    depth: float,
) -> float: ...
def ellipsometric_angles_f32(r_p: _Z, r_s: _Z) -> tuple[float, float]: ...
def pseudo_dielectric_f32(r_p: _Z, r_s: _Z, ambient: float, angle: float) -> Complex: ...
def stack_ellipsometric_angles_f32(
    ambient: float, layers: Sequence[_L], substrate: _Z, wavelength: float, angle: float
) -> tuple[float, float]: ...
def rho_from_angles_f32(psi: float, delta: float) -> Complex: ...
def ellipsometric_nsc_f32(psi: float, delta: float) -> tuple[float, float, float]: ...
def pseudo_dielectric_from_angles_f32(
    psi: float, delta: float, ambient: float, angle: float
) -> Complex: ...
