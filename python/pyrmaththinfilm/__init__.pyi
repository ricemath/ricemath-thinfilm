import enum
from collections.abc import Iterator, Sequence
from typing import Any, Final, Protocol, TypeAlias, overload

__version__: Final[str]

_Z: TypeAlias = complex | Complex
_V: TypeAlias = Sequence[float]
_Pol: TypeAlias = Polarization | int
_L: TypeAlias = Layer | tuple[complex, float]

class UncertainNumber(Protocol):
    """An object with the attributes `nominal` and `std_dev` and the arithmetic operators."""

    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...
    def __add__(self, other: Any) -> Any: ...
    def __radd__(self, other: Any) -> Any: ...
    def __sub__(self, other: Any) -> Any: ...
    def __mul__(self, other: Any) -> Any: ...
    def __rmul__(self, other: Any) -> Any: ...

class NearLimitWarning(UserWarning): ...

class UncertainResult:
    """Fields with an uncertain number each, or None when `unavailable` names the reason."""

    unavailable: dict[str, str]
    def __getattr__(self, name: str) -> Any: ...

_N: TypeAlias = float | UncertainNumber
_UZ: TypeAlias = complex | Complex | UncertainNumber | Any
_UL: TypeAlias = Layer | tuple[_UZ, _N]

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

@overload
def brewster_angle(incident: float, transmitted: float) -> float: ...
@overload
def brewster_angle(incident: _N, transmitted: _N) -> UncertainNumber: ...
@overload
def critical_angle(incident: float, transmitted: float) -> float: ...
@overload
def critical_angle(incident: _N, transmitted: _N) -> UncertainNumber: ...
@overload
def refraction_angle(incident: float, transmitted: float, angle: float) -> float: ...
@overload
def refraction_angle(incident: _N, transmitted: _N, angle: _N) -> UncertainNumber: ...
@overload
def tir_phase_shifts(incident: float, transmitted: float, angle: float) -> PhaseShifts: ...
@overload
def tir_phase_shifts(incident: _N, transmitted: _N, angle: _N) -> UncertainResult: ...
@overload
def tir_phase_difference(incident: float, transmitted: float, angle: float) -> float: ...
@overload
def tir_phase_difference(incident: _N, transmitted: _N, angle: _N) -> UncertainNumber: ...
@overload
def penetration_depth(
    incident: float, transmitted: float, angle: float, wavelength: float
) -> float: ...
@overload
def penetration_depth(
    incident: _N, transmitted: _N, angle: _N, wavelength: _N
) -> UncertainNumber: ...
def tristimulus(spectrum: _V, x_weights: _V, y_weights: _V, z_weights: _V) -> XYZ: ...
def chromaticity(xyz: _V) -> Chromaticity: ...
def cielab(xyz: _V, white: _V) -> Lab: ...
def xyz_from_cielab(lab: _V, white: _V) -> XYZ: ...
def cielch(lab: _V) -> LCh: ...
def delta_e76(lab1: _V, lab2: _V) -> float: ...
def delta_e2000(lab1: _V, lab2: _V) -> float: ...
@overload
def normal_index(index: _Z, tangential_index: float) -> Complex: ...
@overload
def normal_index(index: _UZ, tangential_index: _N) -> UncertainResult: ...
@overload
def fresnel_reflection(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> Complex: ...
@overload
def fresnel_reflection(
    polarization: _Pol, incident: _UZ, transmitted: _UZ, tangential_index: _N
) -> UncertainResult: ...
@overload
def fresnel_transmission(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> Complex: ...
@overload
def fresnel_transmission(
    polarization: _Pol, incident: _UZ, transmitted: _UZ, tangential_index: _N
) -> UncertainResult: ...
@overload
def interface_reflectance(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> float: ...
@overload
def interface_reflectance(
    polarization: _Pol, incident: _UZ, transmitted: _UZ, tangential_index: _N
) -> UncertainNumber: ...
@overload
def interface_transmittance(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> float: ...
@overload
def interface_transmittance(
    polarization: _Pol, incident: _UZ, transmitted: _UZ, tangential_index: _N
) -> UncertainNumber: ...
@overload
def rough_reflection(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
@overload
def rough_reflection(
    polarization: _Pol,
    incident: _UZ,
    transmitted: _UZ,
    tangential_index: _N,
    wavelength: _N,
    roughness: _N,
) -> UncertainResult: ...
@overload
def debye_waller_reflection(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
@overload
def debye_waller_reflection(
    polarization: _Pol,
    incident: _UZ,
    transmitted: _UZ,
    tangential_index: _N,
    wavelength: _N,
    roughness: _N,
) -> UncertainResult: ...
@overload
def rough_transmission(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
@overload
def rough_transmission(
    polarization: _Pol,
    incident: _UZ,
    transmitted: _UZ,
    tangential_index: _N,
    wavelength: _N,
    roughness: _N,
) -> UncertainResult: ...
@overload
def rough_interface_reflectance(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> float: ...
@overload
def rough_interface_reflectance(
    polarization: _Pol,
    incident: _UZ,
    transmitted: _UZ,
    tangential_index: _N,
    wavelength: _N,
    roughness: _N,
) -> UncertainNumber: ...
@overload
def film_reflection(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
@overload
def film_reflection(
    polarization: _Pol,
    ambient: _N,
    film: _UL,
    substrate: _UZ,
    wavelength: _N,
    angle: _N,
) -> UncertainResult: ...
@overload
def film_transmission(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
@overload
def film_transmission(
    polarization: _Pol,
    ambient: _N,
    film: _UL,
    substrate: _UZ,
    wavelength: _N,
    angle: _N,
) -> UncertainResult: ...
@overload
def film_reflectance(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def film_reflectance(
    polarization: _Pol,
    ambient: _N,
    film: _UL,
    substrate: _UZ,
    wavelength: _N,
    angle: _N,
) -> UncertainNumber: ...
@overload
def film_transmittance(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def film_transmittance(
    polarization: _Pol,
    ambient: _N,
    film: _UL,
    substrate: _UZ,
    wavelength: _N,
    angle: _N,
) -> UncertainNumber: ...
@overload
def film_phase_thickness(ambient: float, film: _L, wavelength: float, angle: float) -> Complex: ...
@overload
def film_phase_thickness(ambient: _N, film: _UL, wavelength: _N, angle: _N) -> UncertainResult: ...
@overload
def film_extremum_wavelength(
    ambient: float, film_index: float, thickness: float, angle: float, order: float
) -> float: ...
@overload
def film_extremum_wavelength(
    ambient: _N, film_index: _N, thickness: _N, angle: _N, order: _N
) -> UncertainNumber: ...
@overload
def film_thickness_from_fringes(
    ambient: float,
    film_index: float,
    angle: float,
    wavelength_1: float,
    wavelength_2: float,
) -> float: ...
@overload
def film_thickness_from_fringes(
    ambient: _N, film_index: _N, angle: _N, wavelength_1: _N, wavelength_2: _N
) -> UncertainNumber: ...
@overload
def brewster_angle_f32(incident: float, transmitted: float) -> float: ...
@overload
def brewster_angle_f32(incident: _N, transmitted: _N) -> UncertainNumber: ...
@overload
def critical_angle_f32(incident: float, transmitted: float) -> float: ...
@overload
def critical_angle_f32(incident: _N, transmitted: _N) -> UncertainNumber: ...
@overload
def refraction_angle_f32(incident: float, transmitted: float, angle: float) -> float: ...
@overload
def refraction_angle_f32(incident: _N, transmitted: _N, angle: _N) -> UncertainNumber: ...
@overload
def tir_phase_shifts_f32(incident: float, transmitted: float, angle: float) -> PhaseShifts: ...
@overload
def tir_phase_shifts_f32(incident: _N, transmitted: _N, angle: _N) -> UncertainResult: ...
@overload
def tir_phase_difference_f32(incident: float, transmitted: float, angle: float) -> float: ...
@overload
def tir_phase_difference_f32(incident: _N, transmitted: _N, angle: _N) -> UncertainNumber: ...
@overload
def penetration_depth_f32(
    incident: float, transmitted: float, angle: float, wavelength: float
) -> float: ...
@overload
def penetration_depth_f32(
    incident: _N, transmitted: _N, angle: _N, wavelength: _N
) -> UncertainNumber: ...
def tristimulus_f32(spectrum: _V, x_weights: _V, y_weights: _V, z_weights: _V) -> XYZ: ...
def chromaticity_f32(xyz: _V) -> Chromaticity: ...
def cielab_f32(xyz: _V, white: _V) -> Lab: ...
def xyz_from_cielab_f32(lab: _V, white: _V) -> XYZ: ...
def cielch_f32(lab: _V) -> LCh: ...
def delta_e76_f32(lab1: _V, lab2: _V) -> float: ...
def delta_e2000_f32(lab1: _V, lab2: _V) -> float: ...
@overload
def normal_index_f32(index: _Z, tangential_index: float) -> Complex: ...
@overload
def normal_index_f32(index: _UZ, tangential_index: _N) -> UncertainResult: ...
@overload
def fresnel_reflection_f32(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> Complex: ...
@overload
def fresnel_reflection_f32(
    polarization: _Pol, incident: _UZ, transmitted: _UZ, tangential_index: _N
) -> UncertainResult: ...
@overload
def fresnel_transmission_f32(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> Complex: ...
@overload
def fresnel_transmission_f32(
    polarization: _Pol, incident: _UZ, transmitted: _UZ, tangential_index: _N
) -> UncertainResult: ...
@overload
def interface_reflectance_f32(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> float: ...
@overload
def interface_reflectance_f32(
    polarization: _Pol, incident: _UZ, transmitted: _UZ, tangential_index: _N
) -> UncertainNumber: ...
@overload
def interface_transmittance_f32(
    polarization: _Pol, incident: _Z, transmitted: _Z, tangential_index: float
) -> float: ...
@overload
def interface_transmittance_f32(
    polarization: _Pol, incident: _UZ, transmitted: _UZ, tangential_index: _N
) -> UncertainNumber: ...
@overload
def rough_reflection_f32(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
@overload
def rough_reflection_f32(
    polarization: _Pol,
    incident: _UZ,
    transmitted: _UZ,
    tangential_index: _N,
    wavelength: _N,
    roughness: _N,
) -> UncertainResult: ...
@overload
def debye_waller_reflection_f32(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
@overload
def debye_waller_reflection_f32(
    polarization: _Pol,
    incident: _UZ,
    transmitted: _UZ,
    tangential_index: _N,
    wavelength: _N,
    roughness: _N,
) -> UncertainResult: ...
@overload
def rough_transmission_f32(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
@overload
def rough_transmission_f32(
    polarization: _Pol,
    incident: _UZ,
    transmitted: _UZ,
    tangential_index: _N,
    wavelength: _N,
    roughness: _N,
) -> UncertainResult: ...
@overload
def rough_interface_reflectance_f32(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> float: ...
@overload
def rough_interface_reflectance_f32(
    polarization: _Pol,
    incident: _UZ,
    transmitted: _UZ,
    tangential_index: _N,
    wavelength: _N,
    roughness: _N,
) -> UncertainNumber: ...
@overload
def film_reflection_f32(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
@overload
def film_reflection_f32(
    polarization: _Pol,
    ambient: _N,
    film: _UL,
    substrate: _UZ,
    wavelength: _N,
    angle: _N,
) -> UncertainResult: ...
@overload
def film_transmission_f32(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
@overload
def film_transmission_f32(
    polarization: _Pol,
    ambient: _N,
    film: _UL,
    substrate: _UZ,
    wavelength: _N,
    angle: _N,
) -> UncertainResult: ...
@overload
def film_reflectance_f32(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def film_reflectance_f32(
    polarization: _Pol,
    ambient: _N,
    film: _UL,
    substrate: _UZ,
    wavelength: _N,
    angle: _N,
) -> UncertainNumber: ...
@overload
def film_transmittance_f32(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def film_transmittance_f32(
    polarization: _Pol,
    ambient: _N,
    film: _UL,
    substrate: _UZ,
    wavelength: _N,
    angle: _N,
) -> UncertainNumber: ...
@overload
def film_phase_thickness_f32(
    ambient: float, film: _L, wavelength: float, angle: float
) -> Complex: ...
@overload
def film_phase_thickness_f32(
    ambient: _N, film: _UL, wavelength: _N, angle: _N
) -> UncertainResult: ...
@overload
def film_extremum_wavelength_f32(
    ambient: float, film_index: float, thickness: float, angle: float, order: float
) -> float: ...
@overload
def film_extremum_wavelength_f32(
    ambient: _N, film_index: _N, thickness: _N, angle: _N, order: _N
) -> UncertainNumber: ...
@overload
def film_thickness_from_fringes_f32(
    ambient: float,
    film_index: float,
    angle: float,
    wavelength_1: float,
    wavelength_2: float,
) -> float: ...
@overload
def film_thickness_from_fringes_f32(
    ambient: _N, film_index: _N, angle: _N, wavelength_1: _N, wavelength_2: _N
) -> UncertainNumber: ...
@overload
def internal_transmittance(layer: _L, tangential_index: float, wavelength: float) -> float: ...
@overload
def internal_transmittance(layer: _UL, tangential_index: _N, wavelength: _N) -> UncertainNumber: ...
@overload
def cascade_reflectance(
    front_reflectance: float,
    front_transmittance: float,
    front_reflectance_back: float,
    front_transmittance_back: float,
    back_reflectance: float,
    internal: float,
) -> float: ...
@overload
def cascade_reflectance(
    front_reflectance: _N,
    front_transmittance: _N,
    front_reflectance_back: _N,
    front_transmittance_back: _N,
    back_reflectance: _N,
    internal: _N,
) -> UncertainNumber: ...
@overload
def cascade_transmittance(
    front_transmittance: float,
    front_reflectance_back: float,
    back_reflectance: float,
    back_transmittance: float,
    internal: float,
) -> float: ...
@overload
def cascade_transmittance(
    front_transmittance: _N,
    front_reflectance_back: _N,
    back_reflectance: _N,
    back_transmittance: _N,
    internal: _N,
) -> UncertainNumber: ...
@overload
@overload
def slab_reflectance(
    polarization: _Pol,
    ambient: float,
    slab: Layer,
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
@overload
def slab_reflectance(
    polarization: _Pol, ambient: _N, slab: Layer, exit: _N, wavelength: _N, angle: _N
) -> UncertainNumber: ...
@overload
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
def slab_reflectance(
    polarization: _Pol,
    ambient: _N,
    slab: tuple[complex, _N],
    exit: _N,
    wavelength: _N,
    angle: _N,
) -> UncertainNumber: ...

slab_transmittance = slab_reflectance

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

incoherent_stack_transmittance = incoherent_stack_reflectance
incoherent_stack_absorptance = incoherent_stack_reflectance

@overload
def quarter_wave_thickness(index: float, wavelength: float, tangential_index: float) -> float: ...
@overload
def quarter_wave_thickness(index: _N, wavelength: _N, tangential_index: _N) -> UncertainNumber: ...
@overload
def bragg_reflectance(
    high: float, low: float, pairs: int, ambient: float, substrate: float
) -> float: ...
@overload
def bragg_reflectance(
    high: _N, low: _N, pairs: int, ambient: _N, substrate: _N
) -> UncertainNumber: ...
@overload
def ideal_ar_index(ambient: float, substrate: float) -> float: ...
@overload
def ideal_ar_index(ambient: _N, substrate: _N) -> UncertainNumber: ...
@overload
def quarter_wave_ar_reflectance(ambient: float, film: float, substrate: float) -> float: ...
@overload
def quarter_wave_ar_reflectance(ambient: _N, film: _N, substrate: _N) -> UncertainNumber: ...
@overload
def v_coat_thicknesses(
    ambient: float, outer: float, inner: float, substrate: float, wavelength: float
) -> tuple[float, float]: ...
@overload
def v_coat_thicknesses(
    ambient: _N, outer: _N, inner: _N, substrate: _N, wavelength: _N
) -> UncertainResult: ...
@overload
def bragg_bandwidth(high: float, low: float) -> float: ...
@overload
def bragg_bandwidth(high: _N, low: _N) -> UncertainNumber: ...
def stack_reflection(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...

stack_transmission = stack_reflection

def stack_reflectance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...

stack_transmittance = stack_reflectance
stack_absorptance = stack_reflectance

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

stack_absorption_density = stack_flux_at

@overload
def ellipsometric_angles(r_p: _Z, r_s: _Z) -> tuple[float, float]: ...
@overload
def ellipsometric_angles(r_p: _UZ, r_s: _UZ) -> UncertainResult: ...
@overload
def pseudo_dielectric(r_p: _Z, r_s: _Z, ambient: float, angle: float) -> Complex: ...
@overload
def pseudo_dielectric(r_p: _UZ, r_s: _UZ, ambient: _N, angle: _N) -> UncertainResult: ...
def stack_ellipsometric_angles(
    ambient: float, layers: Sequence[_L], substrate: _Z, wavelength: float, angle: float
) -> tuple[float, float]: ...
@overload
def rho_from_angles(psi: float, delta: float) -> Complex: ...
@overload
def rho_from_angles(psi: _N, delta: _N) -> UncertainResult: ...
@overload
def ellipsometric_nsc(psi: float, delta: float) -> tuple[float, float, float]: ...
@overload
def ellipsometric_nsc(psi: _N, delta: _N) -> UncertainResult: ...
@overload
def pseudo_dielectric_from_angles(
    psi: float, delta: float, ambient: float, angle: float
) -> Complex: ...
@overload
def pseudo_dielectric_from_angles(
    psi: _N, delta: _N, ambient: _N, angle: _N
) -> UncertainResult: ...

internal_transmittance_f32 = internal_transmittance
cascade_reflectance_f32 = cascade_reflectance
cascade_transmittance_f32 = cascade_transmittance
slab_reflectance_f32 = slab_reflectance
slab_transmittance_f32 = slab_transmittance
incoherent_stack_reflectance_f32 = incoherent_stack_reflectance
incoherent_stack_transmittance_f32 = incoherent_stack_transmittance
incoherent_stack_absorptance_f32 = incoherent_stack_absorptance
quarter_wave_thickness_f32 = quarter_wave_thickness
bragg_reflectance_f32 = bragg_reflectance
ideal_ar_index_f32 = ideal_ar_index
quarter_wave_ar_reflectance_f32 = quarter_wave_ar_reflectance
v_coat_thicknesses_f32 = v_coat_thicknesses
bragg_bandwidth_f32 = bragg_bandwidth
stack_reflection_f32 = stack_reflection
stack_transmission_f32 = stack_transmission
stack_reflectance_f32 = stack_reflectance
stack_transmittance_f32 = stack_transmittance
stack_absorptance_f32 = stack_absorptance
stack_layer_absorptance_f32 = stack_layer_absorptance
stack_layer_absorptances_f32 = stack_layer_absorptances
stack_flux_at_f32 = stack_flux_at
stack_absorption_density_f32 = stack_absorption_density
ellipsometric_angles_f32 = ellipsometric_angles
pseudo_dielectric_f32 = pseudo_dielectric
stack_ellipsometric_angles_f32 = stack_ellipsometric_angles
rho_from_angles_f32 = rho_from_angles
ellipsometric_nsc_f32 = ellipsometric_nsc
pseudo_dielectric_from_angles_f32 = pseudo_dielectric_from_angles
