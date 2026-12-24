# Stubs of the pyo3 module pyrmaththinfilm._native_pyo3. Its functions and result classes have the
# signatures of the ctypes layer, so this file re-exports (by name) the stubs of __init__.pyi;
# python/pyo3/tests/test_pyo3_parity.py checks each name and signature against the module.
from collections.abc import Sequence

from . import (
    XYZ as XYZ,
)
from . import (
    Chromaticity as Chromaticity,
)
from . import (
    Complex as Complex,
)
from . import (
    InvalidInputError as InvalidInputError,
)
from . import (
    Lab as Lab,
)
from . import (
    Layer as Layer,
)
from . import (
    LCh as LCh,
)
from . import (
    LibraryNotFoundError as LibraryNotFoundError,
)
from . import (
    NearLimitWarning as NearLimitWarning,
)
from . import (
    NoValueError as NoValueError,
)
from . import (
    NullPointerError as NullPointerError,
)
from . import (
    PanicError as PanicError,
)
from . import (
    PhaseShifts as PhaseShifts,
)
from . import (
    Polarization as Polarization,
)
from . import (
    ThinfilmError as ThinfilmError,
)
from . import (
    UncertainNumber as UncertainNumber,
)
from . import (
    UncertainResult as UncertainResult,
)
from . import (
    UnknownError as UnknownError,
)
from . import (
    bragg_bandwidth as bragg_bandwidth,
)
from . import (
    bragg_bandwidth_f32 as bragg_bandwidth_f32,
)
from . import (
    bragg_reflectance as bragg_reflectance,
)
from . import (
    bragg_reflectance_f32 as bragg_reflectance_f32,
)
from . import (
    brewster_angle as brewster_angle,
)
from . import (
    brewster_angle_f32 as brewster_angle_f32,
)
from . import (
    cascade_reflectance as cascade_reflectance,
)
from . import (
    cascade_reflectance_f32 as cascade_reflectance_f32,
)
from . import (
    cascade_transmittance as cascade_transmittance,
)
from . import (
    cascade_transmittance_f32 as cascade_transmittance_f32,
)
from . import (
    chromaticity as chromaticity,
)
from . import (
    chromaticity_f32 as chromaticity_f32,
)
from . import (
    cielab as cielab,
)
from . import (
    cielab_f32 as cielab_f32,
)
from . import (
    cielch as cielch,
)
from . import (
    cielch_f32 as cielch_f32,
)
from . import (
    critical_angle as critical_angle,
)
from . import (
    critical_angle_f32 as critical_angle_f32,
)
from . import (
    debye_waller_reflection as debye_waller_reflection,
)
from . import (
    debye_waller_reflection_f32 as debye_waller_reflection_f32,
)
from . import (
    delta_e76 as delta_e76,
)
from . import (
    delta_e76_f32 as delta_e76_f32,
)
from . import (
    delta_e2000 as delta_e2000,
)
from . import (
    delta_e2000_f32 as delta_e2000_f32,
)
from . import (
    ellipsometric_angles as ellipsometric_angles,
)
from . import (
    ellipsometric_angles_f32 as ellipsometric_angles_f32,
)
from . import (
    ellipsometric_nsc as ellipsometric_nsc,
)
from . import (
    ellipsometric_nsc_f32 as ellipsometric_nsc_f32,
)
from . import (
    film_extremum_wavelength as film_extremum_wavelength,
)
from . import (
    film_extremum_wavelength_f32 as film_extremum_wavelength_f32,
)
from . import (
    film_phase_thickness as film_phase_thickness,
)
from . import (
    film_phase_thickness_f32 as film_phase_thickness_f32,
)
from . import (
    film_reflectance as film_reflectance,
)
from . import (
    film_reflectance_f32 as film_reflectance_f32,
)
from . import (
    film_reflection as film_reflection,
)
from . import (
    film_reflection_f32 as film_reflection_f32,
)
from . import (
    film_thickness_from_fringes as film_thickness_from_fringes,
)
from . import (
    film_thickness_from_fringes_f32 as film_thickness_from_fringes_f32,
)
from . import (
    film_transmission as film_transmission,
)
from . import (
    film_transmission_f32 as film_transmission_f32,
)
from . import (
    film_transmittance as film_transmittance,
)
from . import (
    film_transmittance_f32 as film_transmittance_f32,
)
from . import (
    fresnel_reflection as fresnel_reflection,
)
from . import (
    fresnel_reflection_f32 as fresnel_reflection_f32,
)
from . import (
    fresnel_transmission as fresnel_transmission,
)
from . import (
    fresnel_transmission_f32 as fresnel_transmission_f32,
)
from . import (
    ideal_ar_index as ideal_ar_index,
)
from . import (
    ideal_ar_index_f32 as ideal_ar_index_f32,
)
from . import (
    incoherent_stack_absorptance as incoherent_stack_absorptance,
)
from . import (
    incoherent_stack_absorptance_f32 as incoherent_stack_absorptance_f32,
)
from . import (
    incoherent_stack_reflectance as incoherent_stack_reflectance,
)
from . import (
    incoherent_stack_reflectance_f32 as incoherent_stack_reflectance_f32,
)
from . import (
    incoherent_stack_transmittance as incoherent_stack_transmittance,
)
from . import (
    incoherent_stack_transmittance_f32 as incoherent_stack_transmittance_f32,
)
from . import (
    interface_reflectance as interface_reflectance,
)
from . import (
    interface_reflectance_f32 as interface_reflectance_f32,
)
from . import (
    interface_transmittance as interface_transmittance,
)
from . import (
    interface_transmittance_f32 as interface_transmittance_f32,
)
from . import (
    internal_transmittance as internal_transmittance,
)
from . import (
    internal_transmittance_f32 as internal_transmittance_f32,
)
from . import (
    normal_index as normal_index,
)
from . import (
    normal_index_f32 as normal_index_f32,
)
from . import (
    penetration_depth as penetration_depth,
)
from . import (
    penetration_depth_f32 as penetration_depth_f32,
)
from . import (
    pseudo_dielectric as pseudo_dielectric,
)
from . import (
    pseudo_dielectric_f32 as pseudo_dielectric_f32,
)
from . import (
    pseudo_dielectric_from_angles as pseudo_dielectric_from_angles,
)
from . import (
    pseudo_dielectric_from_angles_f32 as pseudo_dielectric_from_angles_f32,
)
from . import (
    quarter_wave_ar_reflectance as quarter_wave_ar_reflectance,
)
from . import (
    quarter_wave_ar_reflectance_f32 as quarter_wave_ar_reflectance_f32,
)
from . import (
    quarter_wave_thickness as quarter_wave_thickness,
)
from . import (
    quarter_wave_thickness_f32 as quarter_wave_thickness_f32,
)
from . import (
    refraction_angle as refraction_angle,
)
from . import (
    refraction_angle_f32 as refraction_angle_f32,
)
from . import (
    rho_from_angles as rho_from_angles,
)
from . import (
    rho_from_angles_f32 as rho_from_angles_f32,
)
from . import (
    rough_interface_reflectance as rough_interface_reflectance,
)
from . import (
    rough_interface_reflectance_f32 as rough_interface_reflectance_f32,
)
from . import (
    rough_reflection as rough_reflection,
)
from . import (
    rough_reflection_f32 as rough_reflection_f32,
)
from . import (
    rough_transmission as rough_transmission,
)
from . import (
    rough_transmission_f32 as rough_transmission_f32,
)
from . import (
    slab_reflectance as slab_reflectance,
)
from . import (
    slab_reflectance_f32 as slab_reflectance_f32,
)
from . import (
    slab_transmittance as slab_transmittance,
)
from . import (
    slab_transmittance_f32 as slab_transmittance_f32,
)
from . import (
    stack_absorptance as stack_absorptance,
)
from . import (
    stack_absorptance_f32 as stack_absorptance_f32,
)
from . import (
    stack_absorption_density as stack_absorption_density,
)
from . import (
    stack_absorption_density_f32 as stack_absorption_density_f32,
)
from . import (
    stack_ellipsometric_angles as stack_ellipsometric_angles,
)
from . import (
    stack_ellipsometric_angles_f32 as stack_ellipsometric_angles_f32,
)
from . import (
    stack_flux_at as stack_flux_at,
)
from . import (
    stack_flux_at_f32 as stack_flux_at_f32,
)
from . import (
    stack_layer_absorptance as stack_layer_absorptance,
)
from . import (
    stack_layer_absorptance_f32 as stack_layer_absorptance_f32,
)
from . import (
    stack_layer_absorptances as stack_layer_absorptances,
)
from . import (
    stack_layer_absorptances_f32 as stack_layer_absorptances_f32,
)
from . import (
    stack_reflectance as stack_reflectance,
)
from . import (
    stack_reflectance_f32 as stack_reflectance_f32,
)
from . import (
    stack_reflection as stack_reflection,
)
from . import (
    stack_reflection_f32 as stack_reflection_f32,
)
from . import (
    stack_transmission as stack_transmission,
)
from . import (
    stack_transmission_f32 as stack_transmission_f32,
)
from . import (
    stack_transmittance as stack_transmittance,
)
from . import (
    stack_transmittance_f32 as stack_transmittance_f32,
)
from . import (
    tir_phase_difference as tir_phase_difference,
)
from . import (
    tir_phase_difference_f32 as tir_phase_difference_f32,
)
from . import (
    tir_phase_shifts as tir_phase_shifts,
)
from . import (
    tir_phase_shifts_f32 as tir_phase_shifts_f32,
)
from . import (
    tristimulus as tristimulus,
)
from . import (
    tristimulus_f32 as tristimulus_f32,
)
from . import (
    v_coat_thicknesses as v_coat_thicknesses,
)
from . import (
    v_coat_thicknesses_f32 as v_coat_thicknesses_f32,
)
from . import (
    xyz_from_cielab as xyz_from_cielab,
)
from . import (
    xyz_from_cielab_f32 as xyz_from_cielab_f32,
)

def check(status: int, name: str, reason: str, numbers: dict[str, float] | None = None) -> None: ...
def raise_core_error(kind: str, name: str, reason: str, inputs: Sequence[str]) -> None: ...
