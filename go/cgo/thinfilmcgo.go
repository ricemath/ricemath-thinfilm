//go:build cgo

package thinfilmcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_thinfilm_capi.a -ldl -lpthread -lm
#include "ricemath_thinfilm.h"
*/
import "C"

import (
	"fmt"
	"math"
	"strings"
	"unsafe"

	thinfilm "github.com/ricemath/ricemath-thinfilm-rust/go"
)

// boundaryPointer reinterprets pointer-free numeric Go storage only during a C call.
// Complex and Layer contain the same ordered scalar fields as the C structs.
// C neither retains these pointers nor changes input storage.
func boundaryPointer[CType, GoType any](p *GoType) *CType {
	return (*CType)(unsafe.Pointer(p))
}

// cPolarization preserves invalid values when converting Go's wider integer.
func cPolarization(p thinfilm.Polarization) C.int32_t {
	if p != thinfilm.PolarizationS && p != thinfilm.PolarizationP {
		return -1
	}
	return C.int32_t(p)
}

// slicePointer supplies a non-null pointer even for an empty input slice.
func slicePointer[CType, GoType any](s []GoType) *CType {
	if len(s) == 0 {
		return boundaryPointer[CType](new(GoType))
	}
	return boundaryPointer[CType](&s[0])
}

type result[T any] struct {
	out    T
	detail C.rm_thinfilm_error_detail
}

func (r *result[T]) finish(code C.int32_t, names string) (T, error) {
	out, detail := r.out, &r.detail
	if code == 0 {
		return out, nil
	}
	reason := C.GoString(&detail.reason[0])
	switch code & 255 {
	case C.RM_THINFILM_INVALID_INPUT:
		name := C.GoString(&detail.field[0])
		if name == "" {
			position := int(code>>8) - 1
			fields := strings.Split(names, ",")
			if position >= 0 && position < len(fields) {
				name = fields[position]
			}
		}
		return out, &thinfilm.InvalidInputError{Name: name, Reason: reason}
	case C.RM_THINFILM_NO_VALUE:
		return out, &thinfilm.NoValueError{Reason: reason}
	default:
		return out, fmt.Errorf("thinfilmcgo: %s (status %d): %s", C.GoString(C.rm_thinfilm_error_kind_name(code)), int32(code), reason)
	}
}

// spectrumError checks lengths before passing the C API's single shared length.
func spectrumError[T thinfilm.Float](spectrum, xWeights, yWeights, zWeights []T) error {
	for i, a := range [][]T{spectrum, xWeights, yWeights, zWeights} {
		name := []string{"spectrum", "x_weights", "y_weights", "z_weights"}[i]
		if i == 0 && len(a) == 0 {
			return &thinfilm.InvalidInputError{Name: name, Reason: "must not be empty"}
		}
		if len(a) != len(spectrum) {
			return &thinfilm.InvalidInputError{Name: name, Reason: "must have the same length as the spectrum"}
		}
		for _, v := range a {
			if math.IsNaN(float64(v)) || math.IsInf(float64(v), 0) {
				return &thinfilm.InvalidInputError{Name: name, Reason: "must be finite"}
			}
		}
	}
	return nil
}

// NormalIndex calls the Rust normal_index function through the C library.
func NormalIndex(index thinfilm.Complex[float64], tangentialIndex float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	code := C.rm_thinfilm_normal_index(boundaryPointer[C.rm_thinfilm_complex](&index), C.double(tangentialIndex), boundaryPointer[C.rm_thinfilm_complex](&r.out), &r.detail)
	return r.finish(code, "index,tangential_index")
}

// NormalIndexF32 calls the Rust normal_index function through the C library.
func NormalIndexF32(index thinfilm.Complex[float32], tangentialIndex float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	code := C.rm_thinfilm_normal_index_f32(boundaryPointer[C.rm_thinfilm_complex_f32](&index), C.float(tangentialIndex), boundaryPointer[C.rm_thinfilm_complex_f32](&r.out), &r.detail)
	return r.finish(code, "index,tangential_index")
}

// FresnelReflection calls the Rust fresnel_reflection function through the C library.
func FresnelReflection(polarization thinfilm.Polarization, incident thinfilm.Complex[float64], transmitted thinfilm.Complex[float64], tangentialIndex float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	code := C.rm_thinfilm_fresnel_reflection(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex](&incident), boundaryPointer[C.rm_thinfilm_complex](&transmitted), C.double(tangentialIndex), boundaryPointer[C.rm_thinfilm_complex](&r.out), &r.detail)
	return r.finish(code, "polarization,incident,transmitted,tangential_index")
}

// FresnelReflectionF32 calls the Rust fresnel_reflection function through the C library.
func FresnelReflectionF32(polarization thinfilm.Polarization, incident thinfilm.Complex[float32], transmitted thinfilm.Complex[float32], tangentialIndex float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	code := C.rm_thinfilm_fresnel_reflection_f32(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex_f32](&incident), boundaryPointer[C.rm_thinfilm_complex_f32](&transmitted), C.float(tangentialIndex), boundaryPointer[C.rm_thinfilm_complex_f32](&r.out), &r.detail)
	return r.finish(code, "polarization,incident,transmitted,tangential_index")
}

// FresnelTransmission calls the Rust fresnel_transmission function through the C library.
func FresnelTransmission(polarization thinfilm.Polarization, incident thinfilm.Complex[float64], transmitted thinfilm.Complex[float64], tangentialIndex float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	code := C.rm_thinfilm_fresnel_transmission(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex](&incident), boundaryPointer[C.rm_thinfilm_complex](&transmitted), C.double(tangentialIndex), boundaryPointer[C.rm_thinfilm_complex](&r.out), &r.detail)
	return r.finish(code, "polarization,incident,transmitted,tangential_index")
}

// FresnelTransmissionF32 calls the Rust fresnel_transmission function through the C library.
func FresnelTransmissionF32(polarization thinfilm.Polarization, incident thinfilm.Complex[float32], transmitted thinfilm.Complex[float32], tangentialIndex float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	code := C.rm_thinfilm_fresnel_transmission_f32(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex_f32](&incident), boundaryPointer[C.rm_thinfilm_complex_f32](&transmitted), C.float(tangentialIndex), boundaryPointer[C.rm_thinfilm_complex_f32](&r.out), &r.detail)
	return r.finish(code, "polarization,incident,transmitted,tangential_index")
}

// InterfaceReflectance calls the Rust interface_reflectance function through the C library.
func InterfaceReflectance(polarization thinfilm.Polarization, incident thinfilm.Complex[float64], transmitted thinfilm.Complex[float64], tangentialIndex float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_interface_reflectance(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex](&incident), boundaryPointer[C.rm_thinfilm_complex](&transmitted), C.double(tangentialIndex), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "polarization,incident,transmitted,tangential_index")
}

// InterfaceReflectanceF32 calls the Rust interface_reflectance function through the C library.
func InterfaceReflectanceF32(polarization thinfilm.Polarization, incident thinfilm.Complex[float32], transmitted thinfilm.Complex[float32], tangentialIndex float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_interface_reflectance_f32(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex_f32](&incident), boundaryPointer[C.rm_thinfilm_complex_f32](&transmitted), C.float(tangentialIndex), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "polarization,incident,transmitted,tangential_index")
}

// InterfaceTransmittance calls the Rust interface_transmittance function through the C library.
func InterfaceTransmittance(polarization thinfilm.Polarization, incident thinfilm.Complex[float64], transmitted thinfilm.Complex[float64], tangentialIndex float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_interface_transmittance(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex](&incident), boundaryPointer[C.rm_thinfilm_complex](&transmitted), C.double(tangentialIndex), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "polarization,incident,transmitted,tangential_index")
}

// InterfaceTransmittanceF32 calls the Rust interface_transmittance function through the C library.
func InterfaceTransmittanceF32(polarization thinfilm.Polarization, incident thinfilm.Complex[float32], transmitted thinfilm.Complex[float32], tangentialIndex float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_interface_transmittance_f32(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex_f32](&incident), boundaryPointer[C.rm_thinfilm_complex_f32](&transmitted), C.float(tangentialIndex), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "polarization,incident,transmitted,tangential_index")
}

// BrewsterAngle calls the Rust brewster_angle function through the C library.
func BrewsterAngle(incident float64, transmitted float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_brewster_angle(C.double(incident), C.double(transmitted), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "incident,transmitted")
}

// BrewsterAngleF32 calls the Rust brewster_angle function through the C library.
func BrewsterAngleF32(incident float32, transmitted float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_brewster_angle_f32(C.float(incident), C.float(transmitted), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "incident,transmitted")
}

// CriticalAngle calls the Rust critical_angle function through the C library.
func CriticalAngle(incident float64, transmitted float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_critical_angle(C.double(incident), C.double(transmitted), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "incident,transmitted")
}

// CriticalAngleF32 calls the Rust critical_angle function through the C library.
func CriticalAngleF32(incident float32, transmitted float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_critical_angle_f32(C.float(incident), C.float(transmitted), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "incident,transmitted")
}

// RefractionAngle calls the Rust refraction_angle function through the C library.
func RefractionAngle(incident float64, transmitted float64, angle float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_refraction_angle(C.double(incident), C.double(transmitted), C.double(angle), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "incident,transmitted,angle")
}

// RefractionAngleF32 calls the Rust refraction_angle function through the C library.
func RefractionAngleF32(incident float32, transmitted float32, angle float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_refraction_angle_f32(C.float(incident), C.float(transmitted), C.float(angle), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "incident,transmitted,angle")
}

// FilmReflection calls the Rust film_reflection function through the C library.
func FilmReflection(polarization thinfilm.Polarization, ambient float64, film thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength float64, angle float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	code := C.rm_thinfilm_film_reflection(cPolarization(polarization), C.double(ambient), boundaryPointer[C.rm_thinfilm_layer](&film), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryPointer[C.rm_thinfilm_complex](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,film,substrate,wavelength,angle")
}

// FilmReflectionF32 calls the Rust film_reflection function through the C library.
func FilmReflectionF32(polarization thinfilm.Polarization, ambient float32, film thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength float32, angle float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	code := C.rm_thinfilm_film_reflection_f32(cPolarization(polarization), C.float(ambient), boundaryPointer[C.rm_thinfilm_layer_f32](&film), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle), boundaryPointer[C.rm_thinfilm_complex_f32](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,film,substrate,wavelength,angle")
}

// FilmTransmission calls the Rust film_transmission function through the C library.
func FilmTransmission(polarization thinfilm.Polarization, ambient float64, film thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength float64, angle float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	code := C.rm_thinfilm_film_transmission(cPolarization(polarization), C.double(ambient), boundaryPointer[C.rm_thinfilm_layer](&film), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryPointer[C.rm_thinfilm_complex](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,film,substrate,wavelength,angle")
}

// FilmTransmissionF32 calls the Rust film_transmission function through the C library.
func FilmTransmissionF32(polarization thinfilm.Polarization, ambient float32, film thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength float32, angle float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	code := C.rm_thinfilm_film_transmission_f32(cPolarization(polarization), C.float(ambient), boundaryPointer[C.rm_thinfilm_layer_f32](&film), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle), boundaryPointer[C.rm_thinfilm_complex_f32](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,film,substrate,wavelength,angle")
}

// FilmReflectance calls the Rust film_reflectance function through the C library.
func FilmReflectance(polarization thinfilm.Polarization, ambient float64, film thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength float64, angle float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_film_reflectance(cPolarization(polarization), C.double(ambient), boundaryPointer[C.rm_thinfilm_layer](&film), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,film,substrate,wavelength,angle")
}

// FilmReflectanceF32 calls the Rust film_reflectance function through the C library.
func FilmReflectanceF32(polarization thinfilm.Polarization, ambient float32, film thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength float32, angle float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_film_reflectance_f32(cPolarization(polarization), C.float(ambient), boundaryPointer[C.rm_thinfilm_layer_f32](&film), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,film,substrate,wavelength,angle")
}

// FilmTransmittance calls the Rust film_transmittance function through the C library.
func FilmTransmittance(polarization thinfilm.Polarization, ambient float64, film thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength float64, angle float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_film_transmittance(cPolarization(polarization), C.double(ambient), boundaryPointer[C.rm_thinfilm_layer](&film), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,film,substrate,wavelength,angle")
}

// FilmTransmittanceF32 calls the Rust film_transmittance function through the C library.
func FilmTransmittanceF32(polarization thinfilm.Polarization, ambient float32, film thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength float32, angle float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_film_transmittance_f32(cPolarization(polarization), C.float(ambient), boundaryPointer[C.rm_thinfilm_layer_f32](&film), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,film,substrate,wavelength,angle")
}

// InternalTransmittance calls the Rust internal_transmittance function through the C library.
func InternalTransmittance(layer thinfilm.Layer[float64], tangentialIndex float64, wavelength float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_internal_transmittance(boundaryPointer[C.rm_thinfilm_layer](&layer), C.double(tangentialIndex), C.double(wavelength), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "layer,tangential_index,wavelength")
}

// InternalTransmittanceF32 calls the Rust internal_transmittance function through the C library.
func InternalTransmittanceF32(layer thinfilm.Layer[float32], tangentialIndex float32, wavelength float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_internal_transmittance_f32(boundaryPointer[C.rm_thinfilm_layer_f32](&layer), C.float(tangentialIndex), C.float(wavelength), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "layer,tangential_index,wavelength")
}

// CascadeReflectance calls the Rust cascade_reflectance function through the C library.
func CascadeReflectance(frontReflectance float64, frontTransmittance float64, frontReflectanceBack float64, frontTransmittanceBack float64, backReflectance float64, internal float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_cascade_reflectance(C.double(frontReflectance), C.double(frontTransmittance), C.double(frontReflectanceBack), C.double(frontTransmittanceBack), C.double(backReflectance), C.double(internal), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "front_reflectance,front_transmittance,front_reflectance_back,front_transmittance_back,back_reflectance,internal")
}

// CascadeReflectanceF32 calls the Rust cascade_reflectance function through the C library.
func CascadeReflectanceF32(frontReflectance float32, frontTransmittance float32, frontReflectanceBack float32, frontTransmittanceBack float32, backReflectance float32, internal float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_cascade_reflectance_f32(C.float(frontReflectance), C.float(frontTransmittance), C.float(frontReflectanceBack), C.float(frontTransmittanceBack), C.float(backReflectance), C.float(internal), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "front_reflectance,front_transmittance,front_reflectance_back,front_transmittance_back,back_reflectance,internal")
}

// CascadeTransmittance calls the Rust cascade_transmittance function through the C library.
func CascadeTransmittance(frontTransmittance float64, frontReflectanceBack float64, backReflectance float64, backTransmittance float64, internal float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_cascade_transmittance(C.double(frontTransmittance), C.double(frontReflectanceBack), C.double(backReflectance), C.double(backTransmittance), C.double(internal), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "front_transmittance,front_reflectance_back,back_reflectance,back_transmittance,internal")
}

// CascadeTransmittanceF32 calls the Rust cascade_transmittance function through the C library.
func CascadeTransmittanceF32(frontTransmittance float32, frontReflectanceBack float32, backReflectance float32, backTransmittance float32, internal float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_cascade_transmittance_f32(C.float(frontTransmittance), C.float(frontReflectanceBack), C.float(backReflectance), C.float(backTransmittance), C.float(internal), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "front_transmittance,front_reflectance_back,back_reflectance,back_transmittance,internal")
}

// SlabReflectance calls the Rust slab_reflectance function through the C library.
func SlabReflectance(polarization thinfilm.Polarization, ambient float64, slab thinfilm.Layer[float64], exit float64, wavelength float64, angle float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_slab_reflectance(cPolarization(polarization), C.double(ambient), boundaryPointer[C.rm_thinfilm_layer](&slab), C.double(exit), C.double(wavelength), C.double(angle), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,slab,exit,wavelength,angle")
}

// SlabReflectanceF32 calls the Rust slab_reflectance function through the C library.
func SlabReflectanceF32(polarization thinfilm.Polarization, ambient float32, slab thinfilm.Layer[float32], exit float32, wavelength float32, angle float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_slab_reflectance_f32(cPolarization(polarization), C.float(ambient), boundaryPointer[C.rm_thinfilm_layer_f32](&slab), C.float(exit), C.float(wavelength), C.float(angle), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,slab,exit,wavelength,angle")
}

// SlabTransmittance calls the Rust slab_transmittance function through the C library.
func SlabTransmittance(polarization thinfilm.Polarization, ambient float64, slab thinfilm.Layer[float64], exit float64, wavelength float64, angle float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_slab_transmittance(cPolarization(polarization), C.double(ambient), boundaryPointer[C.rm_thinfilm_layer](&slab), C.double(exit), C.double(wavelength), C.double(angle), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,slab,exit,wavelength,angle")
}

// SlabTransmittanceF32 calls the Rust slab_transmittance function through the C library.
func SlabTransmittanceF32(polarization thinfilm.Polarization, ambient float32, slab thinfilm.Layer[float32], exit float32, wavelength float32, angle float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_slab_transmittance_f32(cPolarization(polarization), C.float(ambient), boundaryPointer[C.rm_thinfilm_layer_f32](&slab), C.float(exit), C.float(wavelength), C.float(angle), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,slab,exit,wavelength,angle")
}

// PseudoDielectric calls the Rust pseudo_dielectric function through the C library.
func PseudoDielectric(rP thinfilm.Complex[float64], rS thinfilm.Complex[float64], ambient float64, angle float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	code := C.rm_thinfilm_pseudo_dielectric(boundaryPointer[C.rm_thinfilm_complex](&rP), boundaryPointer[C.rm_thinfilm_complex](&rS), C.double(ambient), C.double(angle), boundaryPointer[C.rm_thinfilm_complex](&r.out), &r.detail)
	return r.finish(code, "r_p,r_s,ambient,angle")
}

// PseudoDielectricF32 calls the Rust pseudo_dielectric function through the C library.
func PseudoDielectricF32(rP thinfilm.Complex[float32], rS thinfilm.Complex[float32], ambient float32, angle float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	code := C.rm_thinfilm_pseudo_dielectric_f32(boundaryPointer[C.rm_thinfilm_complex_f32](&rP), boundaryPointer[C.rm_thinfilm_complex_f32](&rS), C.float(ambient), C.float(angle), boundaryPointer[C.rm_thinfilm_complex_f32](&r.out), &r.detail)
	return r.finish(code, "r_p,r_s,ambient,angle")
}

// QuarterWaveThickness calls the Rust quarter_wave_thickness function through the C library.
func QuarterWaveThickness(index float64, wavelength float64, tangentialIndex float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_quarter_wave_thickness(C.double(index), C.double(wavelength), C.double(tangentialIndex), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "index,wavelength,tangential_index")
}

// QuarterWaveThicknessF32 calls the Rust quarter_wave_thickness function through the C library.
func QuarterWaveThicknessF32(index float32, wavelength float32, tangentialIndex float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_quarter_wave_thickness_f32(C.float(index), C.float(wavelength), C.float(tangentialIndex), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "index,wavelength,tangential_index")
}

// BraggReflectance calls the Rust bragg_reflectance function through the C library.
func BraggReflectance(high float64, low float64, pairs uint32, ambient float64, substrate float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_bragg_reflectance(C.double(high), C.double(low), C.uint32_t(pairs), C.double(ambient), C.double(substrate), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "high,low,pairs,ambient,substrate")
}

// BraggReflectanceF32 calls the Rust bragg_reflectance function through the C library.
func BraggReflectanceF32(high float32, low float32, pairs uint32, ambient float32, substrate float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_bragg_reflectance_f32(C.float(high), C.float(low), C.uint32_t(pairs), C.float(ambient), C.float(substrate), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "high,low,pairs,ambient,substrate")
}

// BraggBandwidth calls the Rust bragg_bandwidth function through the C library.
func BraggBandwidth(high float64, low float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_bragg_bandwidth(C.double(high), C.double(low), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "high,low")
}

// BraggBandwidthF32 calls the Rust bragg_bandwidth function through the C library.
func BraggBandwidthF32(high float32, low float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_bragg_bandwidth_f32(C.float(high), C.float(low), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "high,low")
}

// EllipsometricAngles calls the Rust ellipsometric_angles function through the C library.
func EllipsometricAngles(rP thinfilm.Complex[float64], rS thinfilm.Complex[float64]) ([2]float64, error) {
	r := result[[2]float64]{}
	code := C.rm_thinfilm_ellipsometric_angles(boundaryPointer[C.rm_thinfilm_complex](&rP), boundaryPointer[C.rm_thinfilm_complex](&rS), boundaryPointer[C.double](&r.out[0]), &r.detail)
	return r.finish(code, "r_p,r_s")
}

// EllipsometricAnglesF32 calls the Rust ellipsometric_angles function through the C library.
func EllipsometricAnglesF32(rP thinfilm.Complex[float32], rS thinfilm.Complex[float32]) ([2]float32, error) {
	r := result[[2]float32]{}
	code := C.rm_thinfilm_ellipsometric_angles_f32(boundaryPointer[C.rm_thinfilm_complex_f32](&rP), boundaryPointer[C.rm_thinfilm_complex_f32](&rS), boundaryPointer[C.float](&r.out[0]), &r.detail)
	return r.finish(code, "r_p,r_s")
}

// Chromaticity calls the Rust chromaticity function through the C library.
func Chromaticity(xyz [3]float64) ([2]float64, error) {
	r := result[[2]float64]{}
	code := C.rm_thinfilm_chromaticity(boundaryPointer[C.double](&xyz[0]), boundaryPointer[C.double](&r.out[0]), &r.detail)
	return r.finish(code, "xyz")
}

// ChromaticityF32 calls the Rust chromaticity function through the C library.
func ChromaticityF32(xyz [3]float32) ([2]float32, error) {
	r := result[[2]float32]{}
	code := C.rm_thinfilm_chromaticity_f32(boundaryPointer[C.float](&xyz[0]), boundaryPointer[C.float](&r.out[0]), &r.detail)
	return r.finish(code, "xyz")
}

// Cielab calls the Rust cielab function through the C library.
func Cielab(xyz [3]float64, white [3]float64) ([3]float64, error) {
	r := result[[3]float64]{}
	code := C.rm_thinfilm_cielab(boundaryPointer[C.double](&xyz[0]), boundaryPointer[C.double](&white[0]), boundaryPointer[C.double](&r.out[0]), &r.detail)
	return r.finish(code, "xyz,white")
}

// CielabF32 calls the Rust cielab function through the C library.
func CielabF32(xyz [3]float32, white [3]float32) ([3]float32, error) {
	r := result[[3]float32]{}
	code := C.rm_thinfilm_cielab_f32(boundaryPointer[C.float](&xyz[0]), boundaryPointer[C.float](&white[0]), boundaryPointer[C.float](&r.out[0]), &r.detail)
	return r.finish(code, "xyz,white")
}

// StackReflection calls the Rust stack_reflection function through the C library.
func StackReflection(polarization thinfilm.Polarization, ambient float64, layers []thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength float64, angle float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	code := C.rm_thinfilm_stack_reflection(cPolarization(polarization), C.double(ambient), slicePointer[C.rm_thinfilm_layer](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryPointer[C.rm_thinfilm_complex](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// StackReflectionF32 calls the Rust stack_reflection function through the C library.
func StackReflectionF32(polarization thinfilm.Polarization, ambient float32, layers []thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength float32, angle float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	code := C.rm_thinfilm_stack_reflection_f32(cPolarization(polarization), C.float(ambient), slicePointer[C.rm_thinfilm_layer_f32](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle), boundaryPointer[C.rm_thinfilm_complex_f32](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// StackTransmission calls the Rust stack_transmission function through the C library.
func StackTransmission(polarization thinfilm.Polarization, ambient float64, layers []thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength float64, angle float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	code := C.rm_thinfilm_stack_transmission(cPolarization(polarization), C.double(ambient), slicePointer[C.rm_thinfilm_layer](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryPointer[C.rm_thinfilm_complex](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// StackTransmissionF32 calls the Rust stack_transmission function through the C library.
func StackTransmissionF32(polarization thinfilm.Polarization, ambient float32, layers []thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength float32, angle float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	code := C.rm_thinfilm_stack_transmission_f32(cPolarization(polarization), C.float(ambient), slicePointer[C.rm_thinfilm_layer_f32](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle), boundaryPointer[C.rm_thinfilm_complex_f32](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// StackReflectance calls the Rust stack_reflectance function through the C library.
func StackReflectance(polarization thinfilm.Polarization, ambient float64, layers []thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength float64, angle float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_stack_reflectance(cPolarization(polarization), C.double(ambient), slicePointer[C.rm_thinfilm_layer](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// StackReflectanceF32 calls the Rust stack_reflectance function through the C library.
func StackReflectanceF32(polarization thinfilm.Polarization, ambient float32, layers []thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength float32, angle float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_stack_reflectance_f32(cPolarization(polarization), C.float(ambient), slicePointer[C.rm_thinfilm_layer_f32](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// StackTransmittance calls the Rust stack_transmittance function through the C library.
func StackTransmittance(polarization thinfilm.Polarization, ambient float64, layers []thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength float64, angle float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_stack_transmittance(cPolarization(polarization), C.double(ambient), slicePointer[C.rm_thinfilm_layer](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// StackTransmittanceF32 calls the Rust stack_transmittance function through the C library.
func StackTransmittanceF32(polarization thinfilm.Polarization, ambient float32, layers []thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength float32, angle float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_stack_transmittance_f32(cPolarization(polarization), C.float(ambient), slicePointer[C.rm_thinfilm_layer_f32](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// StackAbsorptance calls the Rust stack_absorptance function through the C library.
func StackAbsorptance(polarization thinfilm.Polarization, ambient float64, layers []thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength float64, angle float64) (float64, error) {
	r := result[float64]{}
	code := C.rm_thinfilm_stack_absorptance(cPolarization(polarization), C.double(ambient), slicePointer[C.rm_thinfilm_layer](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryPointer[C.double](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// StackAbsorptanceF32 calls the Rust stack_absorptance function through the C library.
func StackAbsorptanceF32(polarization thinfilm.Polarization, ambient float32, layers []thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength float32, angle float32) (float32, error) {
	r := result[float32]{}
	code := C.rm_thinfilm_stack_absorptance_f32(cPolarization(polarization), C.float(ambient), slicePointer[C.rm_thinfilm_layer_f32](layers), C.size_t(len(layers)), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle), boundaryPointer[C.float](&r.out), &r.detail)
	return r.finish(code, "polarization,ambient,layers,layers_len,substrate,wavelength,angle")
}

// Tristimulus calls the Rust tristimulus function through the C library.
func Tristimulus(spectrum []float64, xWeights []float64, yWeights []float64, zWeights []float64) ([3]float64, error) {
	if err := spectrumError(spectrum, xWeights, yWeights, zWeights); err != nil {
		return [3]float64{}, err
	}
	r := result[[3]float64]{}
	code := C.rm_thinfilm_tristimulus(slicePointer[C.double](spectrum), slicePointer[C.double](xWeights), slicePointer[C.double](yWeights), slicePointer[C.double](zWeights), C.size_t(len(spectrum)), boundaryPointer[C.double](&r.out[0]), &r.detail)
	return r.finish(code, "spectrum,x_weights,y_weights,z_weights,len")
}

// TristimulusF32 calls the Rust tristimulus function through the C library.
func TristimulusF32(spectrum []float32, xWeights []float32, yWeights []float32, zWeights []float32) ([3]float32, error) {
	if err := spectrumError(spectrum, xWeights, yWeights, zWeights); err != nil {
		return [3]float32{}, err
	}
	r := result[[3]float32]{}
	code := C.rm_thinfilm_tristimulus_f32(slicePointer[C.float](spectrum), slicePointer[C.float](xWeights), slicePointer[C.float](yWeights), slicePointer[C.float](zWeights), C.size_t(len(spectrum)), boundaryPointer[C.float](&r.out[0]), &r.detail)
	return r.finish(code, "spectrum,x_weights,y_weights,z_weights,len")
}
