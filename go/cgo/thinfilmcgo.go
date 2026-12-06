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
	return r.finish(C.rm_thinfilm_normal_index(boundaryPointer[C.rm_thinfilm_complex](&index), C.double(tangentialIndex), boundaryPointer[C.rm_thinfilm_complex](&r.out), &r.detail), "index,tangential_index")
}

// NormalIndexF32 calls the Rust normal_index function through the C library.
func NormalIndexF32(index thinfilm.Complex[float32], tangentialIndex float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	return r.finish(C.rm_thinfilm_normal_index_f32(boundaryPointer[C.rm_thinfilm_complex_f32](&index), C.float(tangentialIndex), boundaryPointer[C.rm_thinfilm_complex_f32](&r.out), &r.detail), "index,tangential_index")
}

// FresnelReflection calls the Rust fresnel_reflection function through the C library.
func FresnelReflection(polarization thinfilm.Polarization, incident, transmitted thinfilm.Complex[float64], tangentialIndex float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	return r.finish(C.rm_thinfilm_fresnel_reflection(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex](&incident), boundaryPointer[C.rm_thinfilm_complex](&transmitted), C.double(tangentialIndex), boundaryPointer[C.rm_thinfilm <<cut 84 chars by kit>>
}

// FresnelReflectionF32 calls the Rust fresnel_reflection function through the C library.
func FresnelReflectionF32(polarization thinfilm.Polarization, incident, transmitted thinfilm.Complex[float32], tangentialIndex float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	return r.finish(C.rm_thinfilm_fresnel_reflection_f32(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex_f32](&incident), boundaryPointer[C.rm_thinfilm_complex_f32](&transmitted), C.float(tangentialIndex), boundaryPointer[C. <<cut 99 chars by kit>>
}

// FresnelTransmission calls the Rust fresnel_transmission function through the C library.
func FresnelTransmission(polarization thinfilm.Polarization, incident, transmitted thinfilm.Complex[float64], tangentialIndex float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	return r.finish(C.rm_thinfilm_fresnel_transmission(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex](&incident), boundaryPointer[C.rm_thinfilm_complex](&transmitted), C.double(tangentialIndex), boundaryPointer[C.rm_thinfi <<cut 86 chars by kit>>
}

// FresnelTransmissionF32 calls the Rust fresnel_transmission function through the C library.
func FresnelTransmissionF32(polarization thinfilm.Polarization, incident, transmitted thinfilm.Complex[float32], tangentialIndex float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	return r.finish(C.rm_thinfilm_fresnel_transmission_f32(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex_f32](&incident), boundaryPointer[C.rm_thinfilm_complex_f32](&transmitted), C.float(tangentialIndex), boundaryPointer[ <<cut 101 chars by kit>>
}

// InterfaceReflectance calls the Rust interface_reflectance function through the C library.
func InterfaceReflectance(polarization thinfilm.Polarization, incident, transmitted thinfilm.Complex[float64], tangentialIndex float64) (float64, error) {
	r := result[float64]{}
	return r.finish(C.rm_thinfilm_interface_reflectance(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex](&incident), boundaryPointer[C.rm_thinfilm_complex](&transmitted), C.double(tangentialIndex), boundaryPointer[C.double]( <<cut 74 chars by kit>>
}

// InterfaceReflectanceF32 calls the Rust interface_reflectance function through the C library.
func InterfaceReflectanceF32(polarization thinfilm.Polarization, incident, transmitted thinfilm.Complex[float32], tangentialIndex float32) (float32, error) {
	r := result[float32]{}
	return r.finish(C.rm_thinfilm_interface_reflectance_f32(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex_f32](&incident), boundaryPointer[C.rm_thinfilm_complex_f32](&transmitted), C.float(tangentialIndex), boundaryPointer <<cut 84 chars by kit>>
}

// InterfaceTransmittance calls the Rust interface_transmittance function through the C library.
func InterfaceTransmittance(polarization thinfilm.Polarization, incident, transmitted thinfilm.Complex[float64], tangentialIndex float64) (float64, error) {
	r := result[float64]{}
	return r.finish(C.rm_thinfilm_interface_transmittance(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex](&incident), boundaryPointer[C.rm_thinfilm_complex](&transmitted), C.double(tangentialIndex), boundaryPointer[C.double <<cut 76 chars by kit>>
}

// InterfaceTransmittanceF32 calls the Rust interface_transmittance function through the C library.
func InterfaceTransmittanceF32(polarization thinfilm.Polarization, incident, transmitted thinfilm.Complex[float32], tangentialIndex float32) (float32, error) {
	r := result[float32]{}
	return r.finish(C.rm_thinfilm_interface_transmittance_f32(cPolarization(polarization), boundaryPointer[C.rm_thinfilm_complex_f32](&incident), boundaryPointer[C.rm_thinfilm_complex_f32](&transmitted), C.float(tangentialIndex), boundaryPoint <<cut 86 chars by kit>>
}

// BrewsterAngle calls the Rust brewster_angle function through the C library.
func BrewsterAngle(incident, transmitted float64) (float64, error) {
	r := result[float64]{}
	return r.finish(C.rm_thinfilm_brewster_angle(C.double(incident), C.double(transmitted), boundaryPointer[C.double](&r.out), &r.detail), "incident,transmitted")
}

// BrewsterAngleF32 calls the Rust brewster_angle function through the C library.
func BrewsterAngleF32(incident, transmitted float32) (float32, error) {
	r := result[float32]{}
	return r.finish(C.rm_thinfilm_brewster_angle_f32(C.float(incident), C.float(transmitted), boundaryPointer[C.float](&r.out), &r.detail), "incident,transmitted")
}

// CriticalAngle calls the Rust critical_angle function through the C library.
func CriticalAngle(incident, transmitted float64) (float64, error) {
	r := result[float64]{}
	return r.finish(C.rm_thinfilm_critical_angle(C.double(incident), C.double(transmitted), boundaryPointer[C.double](&r.out), &r.detail), "incident,transmitted")
}

// CriticalAngleF32 calls the Rust critical_angle function through the C library.
func CriticalAngleF32(incident, transmitted float32) (float32, error) {
	r := result[float32]{}
	return r.finish(C.rm_thinfilm_critical_angle_f32(C.float(incident), C.float(transmitted), boundaryPointer[C.float](&r.out), &r.detail), "incident,transmitted")
}

// RefractionAngle calls the Rust refraction_angle function through the C library.
func RefractionAngle(incident, transmitted, angle float64) (float64, error) {
	r := result[float64]{}
	return r.finish(C.rm_thinfilm_refraction_angle(C.double(incident), C.double(transmitted), C.double(angle), boundaryPointer[C.double](&r.out), &r.detail), "incident,transmitted,angle")
}

// RefractionAngleF32 calls the Rust refraction_angle function through the C library.
func RefractionAngleF32(incident, transmitted, angle float32) (float32, error) {
	r := result[float32]{}
	return r.finish(C.rm_thinfilm_refraction_angle_f32(C.float(incident), C.float(transmitted), C.float(angle), boundaryPointer[C.float](&r.out), &r.detail), "incident,transmitted,angle")
}

// FilmReflection calls the Rust film_reflection function through the C library.
func FilmReflection(polarization thinfilm.Polarization, ambient float64, film thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength, angle float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	return r.finish(C.rm_thinfilm_film_reflection(cPolarization(polarization), C.double(ambient), boundaryPointer[C.rm_thinfilm_layer](&film), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundaryP <<cut 106 chars by kit>>
}

// FilmReflectionF32 calls the Rust film_reflection function through the C library.
func FilmReflectionF32(polarization thinfilm.Polarization, ambient float32, film thinfilm.Layer[float32], substrate thinfilm.Complex[float32], wavelength, angle float32) (thinfilm.Complex[float32], error) {
	r := result[thinfilm.Complex[float32]]{}
	return r.finish(C.rm_thinfilm_film_reflection_f32(cPolarization(polarization), C.float(ambient), boundaryPointer[C.rm_thinfilm_layer_f32](&film), boundaryPointer[C.rm_thinfilm_complex_f32](&substrate), C.float(wavelength), C.float(angle),  <<cut 119 chars by kit>>
}

// FilmTransmission calls the Rust film_transmission function through the C library.
func FilmTransmission(polarization thinfilm.Polarization, ambient float64, film thinfilm.Layer[float64], substrate thinfilm.Complex[float64], wavelength, angle float64) (thinfilm.Complex[float64], error) {
	r := result[thinfilm.Complex[float64]]{}
	return r.finish(C.rm_thinfilm_film_transmission(cPolarization(polarization), C.double(ambient), boundaryPointer[C.rm_thinfilm_layer](&film), boundaryPointer[C.rm_thinfilm_complex](&substrate), C.double(wavelength), C.double(angle), boundar <<cut 108 chars by kit>>
}

// FilmTransmissionF32 calls the Rust film_transmission function through the C library.
func FilmTransmissionF32(polarization thinfilm.Polarization, ambie
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 23301 bytes)
