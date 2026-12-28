<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Thinfilm;

use FFI;

/** Generated static wrappers: Uncertain. */
final class Uncertain
{
    /** Brewster angle with uncertainty; inputs incident, transmitted. n_in=2, n_out=1. */
    public static function brewsterAnglePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_brewster_angle_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Brewster angle with uncertainty; inputs incident, transmitted. n_in=2, n_out=1. */
    public static function brewsterAnglePropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_brewster_angle_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Critical angle with uncertainty; inputs incident, transmitted. n_in=2, n_out=1. */
    public static function criticalAnglePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_critical_angle_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Critical angle with uncertainty; inputs incident, transmitted. n_in=2, n_out=1. */
    public static function criticalAnglePropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_critical_angle_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Refraction angle with uncertainty; inputs incident, transmitted, angle. n_in=3, n_out=1. */
    public static function refractionAnglePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_refraction_angle_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** Refraction angle with uncertainty; inputs incident, transmitted, angle. n_in=3, n_out=1. */
    public static function refractionAnglePropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_refraction_angle_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** Normal index [re, im]; inputs index.re, index.im, tangential_index. n_in=3, n_out=2. */
    public static function normalIndexPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[6]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_normal_index_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** Normal index [re, im]; inputs index.re, index.im, tangential_index. n_in=3, n_out=2. */
    public static function normalIndexPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[6]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_normal_index_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** Fresnel reflection [re, im]; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=2. */
    public static function fresnelReflectionPropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[10]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_reflection_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Fresnel reflection [re, im]; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=2. */
    public static function fresnelReflectionPropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[10]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_reflection_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Fresnel transmission [re, im]; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=2. */
    public static function fresnelTransmissionPropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[10]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_transmission_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Fresnel transmission [re, im]; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=2. */
    public static function fresnelTransmissionPropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[10]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_transmission_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Interface reflectance; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=1. */
    public static function interfaceReflectancePropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_reflectance_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Interface reflectance; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=1. */
    public static function interfaceReflectancePropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_reflectance_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Interface transmittance; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=1. */
    public static function interfaceTransmittancePropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_transmittance_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Interface transmittance; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=1. */
    public static function interfaceTransmittancePropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_transmittance_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Film reflection [re, im]; inputs ambient, film.index (2), film.thickness, substrate (2), wavelength, angle. n_in=8, n_out=2. */
    public static function filmReflectionPropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 8);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[16]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflection_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 8);
    }

    /** Film reflection [re, im]; inputs ambient, film.index (2), film.thickness, substrate (2), wavelength, angle. n_in=8, n_out=2. */
    public static function filmReflectionPropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 8);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[16]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflection_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 8);
    }

    /** Film transmission [re, im]; inputs as film reflection. n_in=8, n_out=2. */
    public static function filmTransmissionPropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 8);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[16]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmission_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 8);
    }

    /** Film transmission [re, im]; inputs as film reflection. n_in=8, n_out=2. */
    public static function filmTransmissionPropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 8);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[16]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmission_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 8);
    }

    /** Film reflectance; inputs as film reflection. n_in=8, n_out=1. */
    public static function filmReflectancePropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 8);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[8]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflectance_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 8);
    }

    /** Film reflectance; inputs as film reflection. n_in=8, n_out=1. */
    public static function filmReflectancePropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 8);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[8]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflectance_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 8);
    }

    /** Film transmittance; inputs as film reflection. n_in=8, n_out=1. */
    public static function filmTransmittancePropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 8);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[8]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmittance_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 8);
    }

    /** Film transmittance; inputs as film reflection. n_in=8, n_out=1. */
    public static function filmTransmittancePropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 8);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[8]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmittance_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 8);
    }

    /** Internal transmittance; inputs layer.index (2), layer.thickness, tangential_index, wavelength. n_in=5, n_out=1. */
    public static function internalTransmittancePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_internal_transmittance_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Internal transmittance; inputs layer.index (2), layer.thickness, tangential_index, wavelength. n_in=5, n_out=1. */
    public static function internalTransmittancePropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_internal_transmittance_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Cascade reflectance; six scalar inputs in plain order. n_in=6, n_out=1. */
    public static function cascadeReflectancePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 6);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[6]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_reflectance_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 6);
    }

    /** Cascade reflectance; six scalar inputs in plain order. n_in=6, n_out=1. */
    public static function cascadeReflectancePropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 6);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[6]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_reflectance_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 6);
    }

    /** Cascade transmittance; five scalar inputs in plain order. n_in=5, n_out=1. */
    public static function cascadeTransmittancePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_transmittance_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Cascade transmittance; five scalar inputs in plain order. n_in=5, n_out=1. */
    public static function cascadeTransmittancePropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_transmittance_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Slab reflectance; inputs ambient, slab.index (2), slab.thickness, exit, wavelength, angle. n_in=7, n_out=1. */
    public static function slabReflectancePropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[7]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_reflectance_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Slab reflectance; inputs ambient, slab.index (2), slab.thickness, exit, wavelength, angle. n_in=7, n_out=1. */
    public static function slabReflectancePropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[7]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_reflectance_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Slab transmittance; inputs as slab reflectance. n_in=7, n_out=1. */
    public static function slabTransmittancePropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[7]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_transmittance_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Slab transmittance; inputs as slab reflectance. n_in=7, n_out=1. */
    public static function slabTransmittancePropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[7]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_transmittance_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Pseudo dielectric function [re, im]; inputs r_p (2), r_s (2), ambient, angle. n_in=6, n_out=2. */
    public static function pseudoDielectricPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 6);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[12]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 6);
    }

    /** Pseudo dielectric function [re, im]; inputs r_p (2), r_s (2), ambient, angle. n_in=6, n_out=2. */
    public static function pseudoDielectricPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 6);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[12]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 6);
    }

    /** Quarter-wave thickness; inputs index, wavelength, tangential_index. n_in=3, n_out=1. */
    public static function quarterWaveThicknessPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_thickness_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** Quarter-wave thickness; inputs index, wavelength, tangential_index. n_in=3, n_out=1. */
    public static function quarterWaveThicknessPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_thickness_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** Bragg reflectance; exact pairs, then inputs high, low, ambient, substrate. n_in=4, n_out=1. */
    public static function braggReflectancePropagate(int $pairs, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_reflectance_propagate($pairs, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** Bragg reflectance; exact pairs, then inputs high, low, ambient, substrate. n_in=4, n_out=1. */
    public static function braggReflectancePropagateF32(int $pairs, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[4]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_reflectance_propagate_f32($pairs, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** Bragg bandwidth; inputs high, low. n_in=2, n_out=1. */
    public static function braggBandwidthPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_bandwidth_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Bragg bandwidth; inputs high, low. n_in=2, n_out=1. */
    public static function braggBandwidthPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_bandwidth_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Ellipsometric angles [psi, delta]; inputs r_p (2), r_s (2). Delta is unavailable at the phase wrap. n_in=4, n_out=2. */
    public static function ellipsometricAnglesPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[8]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_angles_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** Ellipsometric angles [psi, delta]; inputs r_p (2), r_s (2). Delta is unavailable at the phase wrap. n_in=4, n_out=2. */
    public static function ellipsometricAnglesPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[8]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_angles_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** Rough reflection [re, im]; inputs incident (2), transmitted (2), tangential_index, wavelength, roughness. n_in=7, n_out=2. */
    public static function roughReflectionPropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[14]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_reflection_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Rough reflection [re, im]; inputs incident (2), transmitted (2), tangential_index, wavelength, roughness. n_in=7, n_out=2. */
    public static function roughReflectionPropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[14]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_reflection_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Debye-Waller reflection [re, im]; inputs as rough reflection. n_in=7, n_out=2. */
    public static function debyeWallerReflectionPropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[14]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_debye_waller_reflection_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Debye-Waller reflection [re, im]; inputs as rough reflection. n_in=7, n_out=2. */
    public static function debyeWallerReflectionPropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[14]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_debye_waller_reflection_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Rough transmission [re, im]; inputs as rough reflection. n_in=7, n_out=2. */
    public static function roughTransmissionPropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[14]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_transmission_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Rough transmission [re, im]; inputs as rough reflection. n_in=7, n_out=2. */
    public static function roughTransmissionPropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[14]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_transmission_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Rough interface reflectance; inputs as rough reflection. n_in=7, n_out=1. */
    public static function roughInterfaceReflectancePropagate(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[7]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_interface_reflectance_propagate($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Rough interface reflectance; inputs as rough reflection. n_in=7, n_out=1. */
    public static function roughInterfaceReflectancePropagateF32(int $polarization, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 7);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[7]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_interface_reflectance_propagate_f32($polarization, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 7);
    }

    /** Film phase thickness [re, im]; inputs ambient, film.index (2), film.thickness, wavelength, angle. n_in=6, n_out=2. */
    public static function filmPhaseThicknessPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 6);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[12]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_phase_thickness_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 6);
    }

    /** Film phase thickness [re, im]; inputs ambient, film.index (2), film.thickness, wavelength, angle. n_in=6, n_out=2. */
    public static function filmPhaseThicknessPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 6);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[12]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_phase_thickness_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 6);
    }

    /** Film extremum wavelength; exact order, then inputs ambient, film_index, thickness, angle. n_in=4, n_out=1. */
    public static function filmExtremumWavelengthPropagate(float $order, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_extremum_wavelength_propagate($order, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** Film extremum wavelength; exact order, then inputs ambient, film_index, thickness, angle. n_in=4, n_out=1. */
    public static function filmExtremumWavelengthPropagateF32(float $order, array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[4]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_extremum_wavelength_propagate_f32($order, $v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** Film thickness from fringes; inputs ambient, film_index, angle, wavelength_1, wavelength_2. n_in=5, n_out=1. */
    public static function filmThicknessFromFringesPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_thickness_from_fringes_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Film thickness from fringes; inputs ambient, film_index, angle, wavelength_1, wavelength_2. n_in=5, n_out=1. */
    public static function filmThicknessFromFringesPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[5]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_thickness_from_fringes_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Ideal anti-reflection index; inputs ambient, substrate. n_in=2, n_out=1. */
    public static function idealArIndexPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ideal_ar_index_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Ideal anti-reflection index; inputs ambient, substrate. n_in=2, n_out=1. */
    public static function idealArIndexPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ideal_ar_index_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Quarter-wave AR reflectance; inputs ambient, film, substrate. n_in=3, n_out=1. */
    public static function quarterWaveArReflectancePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_ar_reflectance_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** Quarter-wave AR reflectance; inputs ambient, film, substrate. n_in=3, n_out=1. */
    public static function quarterWaveArReflectancePropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_ar_reflectance_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** V-coat thicknesses [outer, inner]; inputs ambient, outer, inner, substrate, wavelength. n_in=5, n_out=2. */
    public static function vCoatThicknessesPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[10]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_v_coat_thicknesses_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** V-coat thicknesses [outer, inner]; inputs ambient, outer, inner, substrate, wavelength. n_in=5, n_out=2. */
    public static function vCoatThicknessesPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 5);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[10]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_v_coat_thicknesses_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 5);
    }

    /** Rho from angles [re, im]; inputs psi, delta. n_in=2, n_out=2. */
    public static function rhoFromAnglesPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rho_from_angles_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Rho from angles [re, im]; inputs psi, delta. n_in=2, n_out=2. */
    public static function rhoFromAnglesPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[4]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rho_from_angles_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Ellipsometric n, s, c; inputs psi, delta. n_in=2, n_out=3. */
    public static function ellipsometricNscPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[3]');
        $outS = $ffi->new('double[3]');
        $note = $ffi->new('int32_t[3]');
        $grad = $ffi->new('double[6]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_nsc_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Ellipsometric n, s, c; inputs psi, delta. n_in=2, n_out=3. */
    public static function ellipsometricNscPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 2);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[3]');
        $outS = $ffi->new('float[3]');
        $note = $ffi->new('int32_t[3]');
        $grad = $ffi->new('float[6]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_nsc_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 2);
    }

    /** Pseudo dielectric from angles [re, im]; inputs psi, delta, ambient, angle. n_in=4, n_out=2. */
    public static function pseudoDielectricFromAnglesPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[8]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_from_angles_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** Pseudo dielectric from angles [re, im]; inputs psi, delta, ambient, angle. n_in=4, n_out=2. */
    public static function pseudoDielectricFromAnglesPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[8]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_from_angles_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** TIR phase shifts [s, p]; inputs incident, transmitted, angle. n_in=3, n_out=2. */
    public static function tirPhaseShiftsPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[2]');
        $outS = $ffi->new('double[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('double[6]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_shifts_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** TIR phase shifts [s, p]; inputs incident, transmitted, angle. n_in=3, n_out=2. */
    public static function tirPhaseShiftsPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[2]');
        $outS = $ffi->new('float[2]');
        $note = $ffi->new('int32_t[2]');
        $grad = $ffi->new('float[6]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_shifts_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** TIR phase difference; inputs incident, transmitted, angle. n_in=3, n_out=1. */
    public static function tirPhaseDifferencePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_difference_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** TIR phase difference; inputs incident, transmitted, angle. n_in=3, n_out=1. */
    public static function tirPhaseDifferencePropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 3);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_difference_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 3);
    }

    /** Penetration depth; inputs incident, transmitted, angle, wavelength. n_in=4, n_out=1. */
    public static function penetrationDepthPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, false);
        $s = Native::reals($ffi, $stdDevs, false);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, false);
        $outV = $ffi->new('double[1]');
        $outS = $ffi->new('double[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_penetration_depth_propagate($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** Penetration depth; inputs incident, transmitted, angle, wavelength. n_in=4, n_out=1. */
    public static function penetrationDepthPropagateF32(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        Native::lengths($values, $stdDevs, $correlation, 4);
        $v = Native::reals($ffi, $values, true);
        $s = Native::reals($ffi, $stdDevs, true);
        $c = $correlation === null ? null : Native::reals($ffi, $correlation, true);
        $outV = $ffi->new('float[1]');
        $outS = $ffi->new('float[1]');
        $note = $ffi->new('int32_t[1]');
        $grad = $ffi->new('float[4]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_penetration_depth_propagate_f32($v, $s, $c, $outV, $outS, $note, $grad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagated($outV, $outS, $note, $grad, 4);
    }

    /** Call rm_thinfilm_brewster_angle_u. */
    public static function brewsterAngleMeasured(Measured $incident, Measured $transmitted): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, false);
        $c_transmitted = Native::measured($ffi, $transmitted, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_brewster_angle_u($c_incident, $c_transmitted, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_brewster_angle_f32_u. */
    public static function brewsterAngleMeasuredF32(Measured $incident, Measured $transmitted): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, true);
        $c_transmitted = Native::measured($ffi, $transmitted, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_brewster_angle_f32_u($c_incident, $c_transmitted, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_critical_angle_u. */
    public static function criticalAngleMeasured(Measured $incident, Measured $transmitted): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, false);
        $c_transmitted = Native::measured($ffi, $transmitted, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_critical_angle_u($c_incident, $c_transmitted, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_critical_angle_f32_u. */
    public static function criticalAngleMeasuredF32(Measured $incident, Measured $transmitted): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, true);
        $c_transmitted = Native::measured($ffi, $transmitted, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_critical_angle_f32_u($c_incident, $c_transmitted, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_refraction_angle_u. */
    public static function refractionAngleMeasured(Measured $incident, Measured $transmitted, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, false);
        $c_transmitted = Native::measured($ffi, $transmitted, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_refraction_angle_u($c_incident, $c_transmitted, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_refraction_angle_f32_u. */
    public static function refractionAngleMeasuredF32(Measured $incident, Measured $transmitted, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, true);
        $c_transmitted = Native::measured($ffi, $transmitted, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_refraction_angle_f32_u($c_incident, $c_transmitted, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_normal_index_u. */
    public static function normalIndexMeasured(MeasuredComplex $index, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_index = Native::measuredComplex($ffi, $index, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_normal_index_u(FFI::addr($c_index), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_normal_index_f32_u. */
    public static function normalIndexMeasuredF32(MeasuredComplex $index, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_index = Native::measuredComplex($ffi, $index, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_normal_index_f32_u(FFI::addr($c_index), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_fresnel_reflection_u. */
    public static function fresnelReflectionMeasured(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, false);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_reflection_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_fresnel_reflection_f32_u. */
    public static function fresnelReflectionMeasuredF32(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, true);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_reflection_f32_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_fresnel_transmission_u. */
    public static function fresnelTransmissionMeasured(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, false);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_transmission_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_fresnel_transmission_f32_u. */
    public static function fresnelTransmissionMeasuredF32(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, true);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_transmission_f32_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_interface_reflectance_u. */
    public static function interfaceReflectanceMeasured(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, false);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_reflectance_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_interface_reflectance_f32_u. */
    public static function interfaceReflectanceMeasuredF32(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, true);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_reflectance_f32_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_interface_transmittance_u. */
    public static function interfaceTransmittanceMeasured(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, false);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_transmittance_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_interface_transmittance_f32_u. */
    public static function interfaceTransmittanceMeasuredF32(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, true);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_transmittance_f32_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_film_reflection_u. */
    public static function filmReflectionMeasured(int $polarization, Measured $ambient, MeasuredLayer $film, MeasuredComplex $substrate, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_film = Native::measuredLayer($ffi, $film, false);
        $c_substrate = Native::measuredComplex($ffi, $substrate, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflection_u($polarization, $c_ambient, FFI::addr($c_film), FFI::addr($c_substrate), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_film_reflection_f32_u. */
    public static function filmReflectionMeasuredF32(int $polarization, Measured $ambient, MeasuredLayer $film, MeasuredComplex $substrate, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_film = Native::measuredLayer($ffi, $film, true);
        $c_substrate = Native::measuredComplex($ffi, $substrate, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflection_f32_u($polarization, $c_ambient, FFI::addr($c_film), FFI::addr($c_substrate), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_film_transmission_u. */
    public static function filmTransmissionMeasured(int $polarization, Measured $ambient, MeasuredLayer $film, MeasuredComplex $substrate, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_film = Native::measuredLayer($ffi, $film, false);
        $c_substrate = Native::measuredComplex($ffi, $substrate, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmission_u($polarization, $c_ambient, FFI::addr($c_film), FFI::addr($c_substrate), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_film_transmission_f32_u. */
    public static function filmTransmissionMeasuredF32(int $polarization, Measured $ambient, MeasuredLayer $film, MeasuredComplex $substrate, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_film = Native::measuredLayer($ffi, $film, true);
        $c_substrate = Native::measuredComplex($ffi, $substrate, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmission_f32_u($polarization, $c_ambient, FFI::addr($c_film), FFI::addr($c_substrate), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_film_reflectance_u. */
    public static function filmReflectanceMeasured(int $polarization, Measured $ambient, MeasuredLayer $film, MeasuredComplex $substrate, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_film = Native::measuredLayer($ffi, $film, false);
        $c_substrate = Native::measuredComplex($ffi, $substrate, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflectance_u($polarization, $c_ambient, FFI::addr($c_film), FFI::addr($c_substrate), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_film_reflectance_f32_u. */
    public static function filmReflectanceMeasuredF32(int $polarization, Measured $ambient, MeasuredLayer $film, MeasuredComplex $substrate, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_film = Native::measuredLayer($ffi, $film, true);
        $c_substrate = Native::measuredComplex($ffi, $substrate, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflectance_f32_u($polarization, $c_ambient, FFI::addr($c_film), FFI::addr($c_substrate), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_film_transmittance_u. */
    public static function filmTransmittanceMeasured(int $polarization, Measured $ambient, MeasuredLayer $film, MeasuredComplex $substrate, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_film = Native::measuredLayer($ffi, $film, false);
        $c_substrate = Native::measuredComplex($ffi, $substrate, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmittance_u($polarization, $c_ambient, FFI::addr($c_film), FFI::addr($c_substrate), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_film_transmittance_f32_u. */
    public static function filmTransmittanceMeasuredF32(int $polarization, Measured $ambient, MeasuredLayer $film, MeasuredComplex $substrate, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_film = Native::measuredLayer($ffi, $film, true);
        $c_substrate = Native::measuredComplex($ffi, $substrate, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmittance_f32_u($polarization, $c_ambient, FFI::addr($c_film), FFI::addr($c_substrate), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_internal_transmittance_u. */
    public static function internalTransmittanceMeasured(MeasuredLayer $layer, Measured $tangentialIndex, Measured $wavelength): array
    {
        $ffi = Native::ffi();
        $c_layer = Native::measuredLayer($ffi, $layer, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_internal_transmittance_u(FFI::addr($c_layer), $c_tangentialIndex, $c_wavelength, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_internal_transmittance_f32_u. */
    public static function internalTransmittanceMeasuredF32(MeasuredLayer $layer, Measured $tangentialIndex, Measured $wavelength): array
    {
        $ffi = Native::ffi();
        $c_layer = Native::measuredLayer($ffi, $layer, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_internal_transmittance_f32_u(FFI::addr($c_layer), $c_tangentialIndex, $c_wavelength, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_cascade_reflectance_u. */
    public static function cascadeReflectanceMeasured(Measured $frontReflectance, Measured $frontTransmittance, Measured $frontReflectanceBack, Measured $frontTransmittanceBack, Measured $backReflectance, Measured $internal): array
    {
        $ffi = Native::ffi();
        $c_frontReflectance = Native::measured($ffi, $frontReflectance, false);
        $c_frontTransmittance = Native::measured($ffi, $frontTransmittance, false);
        $c_frontReflectanceBack = Native::measured($ffi, $frontReflectanceBack, false);
        $c_frontTransmittanceBack = Native::measured($ffi, $frontTransmittanceBack, false);
        $c_backReflectance = Native::measured($ffi, $backReflectance, false);
        $c_internal = Native::measured($ffi, $internal, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_reflectance_u($c_frontReflectance, $c_frontTransmittance, $c_frontReflectanceBack, $c_frontTransmittanceBack, $c_backReflectance, $c_internal, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_cascade_reflectance_f32_u. */
    public static function cascadeReflectanceMeasuredF32(Measured $frontReflectance, Measured $frontTransmittance, Measured $frontReflectanceBack, Measured $frontTransmittanceBack, Measured $backReflectance, Measured $internal): array
    {
        $ffi = Native::ffi();
        $c_frontReflectance = Native::measured($ffi, $frontReflectance, true);
        $c_frontTransmittance = Native::measured($ffi, $frontTransmittance, true);
        $c_frontReflectanceBack = Native::measured($ffi, $frontReflectanceBack, true);
        $c_frontTransmittanceBack = Native::measured($ffi, $frontTransmittanceBack, true);
        $c_backReflectance = Native::measured($ffi, $backReflectance, true);
        $c_internal = Native::measured($ffi, $internal, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_reflectance_f32_u($c_frontReflectance, $c_frontTransmittance, $c_frontReflectanceBack, $c_frontTransmittanceBack, $c_backReflectance, $c_internal, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_cascade_transmittance_u. */
    public static function cascadeTransmittanceMeasured(Measured $frontTransmittance, Measured $frontReflectanceBack, Measured $backReflectance, Measured $backTransmittance, Measured $internal): array
    {
        $ffi = Native::ffi();
        $c_frontTransmittance = Native::measured($ffi, $frontTransmittance, false);
        $c_frontReflectanceBack = Native::measured($ffi, $frontReflectanceBack, false);
        $c_backReflectance = Native::measured($ffi, $backReflectance, false);
        $c_backTransmittance = Native::measured($ffi, $backTransmittance, false);
        $c_internal = Native::measured($ffi, $internal, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_transmittance_u($c_frontTransmittance, $c_frontReflectanceBack, $c_backReflectance, $c_backTransmittance, $c_internal, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_cascade_transmittance_f32_u. */
    public static function cascadeTransmittanceMeasuredF32(Measured $frontTransmittance, Measured $frontReflectanceBack, Measured $backReflectance, Measured $backTransmittance, Measured $internal): array
    {
        $ffi = Native::ffi();
        $c_frontTransmittance = Native::measured($ffi, $frontTransmittance, true);
        $c_frontReflectanceBack = Native::measured($ffi, $frontReflectanceBack, true);
        $c_backReflectance = Native::measured($ffi, $backReflectance, true);
        $c_backTransmittance = Native::measured($ffi, $backTransmittance, true);
        $c_internal = Native::measured($ffi, $internal, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_transmittance_f32_u($c_frontTransmittance, $c_frontReflectanceBack, $c_backReflectance, $c_backTransmittance, $c_internal, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_slab_reflectance_u. */
    public static function slabReflectanceMeasured(int $polarization, Measured $ambient, MeasuredLayer $slab, Measured $exit, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_slab = Native::measuredLayer($ffi, $slab, false);
        $c_exit = Native::measured($ffi, $exit, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_reflectance_u($polarization, $c_ambient, FFI::addr($c_slab), $c_exit, $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_slab_reflectance_f32_u. */
    public static function slabReflectanceMeasuredF32(int $polarization, Measured $ambient, MeasuredLayer $slab, Measured $exit, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_slab = Native::measuredLayer($ffi, $slab, true);
        $c_exit = Native::measured($ffi, $exit, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_reflectance_f32_u($polarization, $c_ambient, FFI::addr($c_slab), $c_exit, $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_slab_transmittance_u. */
    public static function slabTransmittanceMeasured(int $polarization, Measured $ambient, MeasuredLayer $slab, Measured $exit, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_slab = Native::measuredLayer($ffi, $slab, false);
        $c_exit = Native::measured($ffi, $exit, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_transmittance_u($polarization, $c_ambient, FFI::addr($c_slab), $c_exit, $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_slab_transmittance_f32_u. */
    public static function slabTransmittanceMeasuredF32(int $polarization, Measured $ambient, MeasuredLayer $slab, Measured $exit, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_slab = Native::measuredLayer($ffi, $slab, true);
        $c_exit = Native::measured($ffi, $exit, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_transmittance_f32_u($polarization, $c_ambient, FFI::addr($c_slab), $c_exit, $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_pseudo_dielectric_u. */
    public static function pseudoDielectricMeasured(MeasuredComplex $rP, MeasuredComplex $rS, Measured $ambient, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_rP = Native::measuredComplex($ffi, $rP, false);
        $c_rS = Native::measuredComplex($ffi, $rS, false);
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_u(FFI::addr($c_rP), FFI::addr($c_rS), $c_ambient, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_pseudo_dielectric_f32_u. */
    public static function pseudoDielectricMeasuredF32(MeasuredComplex $rP, MeasuredComplex $rS, Measured $ambient, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_rP = Native::measuredComplex($ffi, $rP, true);
        $c_rS = Native::measuredComplex($ffi, $rS, true);
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_f32_u(FFI::addr($c_rP), FFI::addr($c_rS), $c_ambient, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_quarter_wave_thickness_u. */
    public static function quarterWaveThicknessMeasured(Measured $index, Measured $wavelength, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_index = Native::measured($ffi, $index, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_thickness_u($c_index, $c_wavelength, $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_quarter_wave_thickness_f32_u. */
    public static function quarterWaveThicknessMeasuredF32(Measured $index, Measured $wavelength, Measured $tangentialIndex): array
    {
        $ffi = Native::ffi();
        $c_index = Native::measured($ffi, $index, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_thickness_f32_u($c_index, $c_wavelength, $c_tangentialIndex, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_bragg_reflectance_u. */
    public static function braggReflectanceMeasured(Measured $high, Measured $low, int $pairs, Measured $ambient, Measured $substrate): array
    {
        $ffi = Native::ffi();
        $c_high = Native::measured($ffi, $high, false);
        $c_low = Native::measured($ffi, $low, false);
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_substrate = Native::measured($ffi, $substrate, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_reflectance_u($c_high, $c_low, $pairs, $c_ambient, $c_substrate, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_bragg_reflectance_f32_u. */
    public static function braggReflectanceMeasuredF32(Measured $high, Measured $low, int $pairs, Measured $ambient, Measured $substrate): array
    {
        $ffi = Native::ffi();
        $c_high = Native::measured($ffi, $high, true);
        $c_low = Native::measured($ffi, $low, true);
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_substrate = Native::measured($ffi, $substrate, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_reflectance_f32_u($c_high, $c_low, $pairs, $c_ambient, $c_substrate, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_bragg_bandwidth_u. */
    public static function braggBandwidthMeasured(Measured $high, Measured $low): array
    {
        $ffi = Native::ffi();
        $c_high = Native::measured($ffi, $high, false);
        $c_low = Native::measured($ffi, $low, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_bandwidth_u($c_high, $c_low, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_bragg_bandwidth_f32_u. */
    public static function braggBandwidthMeasuredF32(Measured $high, Measured $low): array
    {
        $ffi = Native::ffi();
        $c_high = Native::measured($ffi, $high, true);
        $c_low = Native::measured($ffi, $low, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_bandwidth_f32_u($c_high, $c_low, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_ellipsometric_angles_u. */
    public static function ellipsometricAnglesMeasured(MeasuredComplex $rP, MeasuredComplex $rS): array
    {
        $ffi = Native::ffi();
        $c_rP = Native::measuredComplex($ffi, $rP, false);
        $c_rS = Native::measuredComplex($ffi, $rS, false);
        $out = $ffi->new('rm_thinfilm_measured[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_angles_u(FFI::addr($c_rP), FFI::addr($c_rS), $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'array', $note);
    }

    /** Call rm_thinfilm_ellipsometric_angles_f32_u. */
    public static function ellipsometricAnglesMeasuredF32(MeasuredComplex $rP, MeasuredComplex $rS): array
    {
        $ffi = Native::ffi();
        $c_rP = Native::measuredComplex($ffi, $rP, true);
        $c_rS = Native::measuredComplex($ffi, $rS, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_angles_f32_u(FFI::addr($c_rP), FFI::addr($c_rS), $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'array', $note);
    }

    /** Call rm_thinfilm_rough_reflection_u. */
    public static function roughReflectionMeasured(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex, Measured $wavelength, Measured $roughness): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, false);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_roughness = Native::measured($ffi, $roughness, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_reflection_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $c_wavelength, $c_roughness, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_rough_reflection_f32_u. */
    public static function roughReflectionMeasuredF32(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex, Measured $wavelength, Measured $roughness): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, true);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_roughness = Native::measured($ffi, $roughness, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_reflection_f32_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $c_wavelength, $c_roughness, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_debye_waller_reflection_u. */
    public static function debyeWallerReflectionMeasured(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex, Measured $wavelength, Measured $roughness): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, false);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_roughness = Native::measured($ffi, $roughness, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_debye_waller_reflection_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $c_wavelength, $c_roughness, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_debye_waller_reflection_f32_u. */
    public static function debyeWallerReflectionMeasuredF32(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex, Measured $wavelength, Measured $roughness): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, true);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_roughness = Native::measured($ffi, $roughness, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_debye_waller_reflection_f32_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $c_wavelength, $c_roughness, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_rough_transmission_u. */
    public static function roughTransmissionMeasured(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex, Measured $wavelength, Measured $roughness): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, false);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_roughness = Native::measured($ffi, $roughness, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_transmission_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $c_wavelength, $c_roughness, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_rough_transmission_f32_u. */
    public static function roughTransmissionMeasuredF32(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex, Measured $wavelength, Measured $roughness): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, true);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_roughness = Native::measured($ffi, $roughness, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_transmission_f32_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $c_wavelength, $c_roughness, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_rough_interface_reflectance_u. */
    public static function roughInterfaceReflectanceMeasured(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex, Measured $wavelength, Measured $roughness): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, false);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, false);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_roughness = Native::measured($ffi, $roughness, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_interface_reflectance_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $c_wavelength, $c_roughness, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_rough_interface_reflectance_f32_u. */
    public static function roughInterfaceReflectanceMeasuredF32(int $polarization, MeasuredComplex $incident, MeasuredComplex $transmitted, Measured $tangentialIndex, Measured $wavelength, Measured $roughness): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measuredComplex($ffi, $incident, true);
        $c_transmitted = Native::measuredComplex($ffi, $transmitted, true);
        $c_tangentialIndex = Native::measured($ffi, $tangentialIndex, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_roughness = Native::measured($ffi, $roughness, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_interface_reflectance_f32_u($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $c_tangentialIndex, $c_wavelength, $c_roughness, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_film_phase_thickness_u. */
    public static function filmPhaseThicknessMeasured(Measured $ambient, MeasuredLayer $film, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_film = Native::measuredLayer($ffi, $film, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_phase_thickness_u($c_ambient, FFI::addr($c_film), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_film_phase_thickness_f32_u. */
    public static function filmPhaseThicknessMeasuredF32(Measured $ambient, MeasuredLayer $film, Measured $wavelength, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_film = Native::measuredLayer($ffi, $film, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_phase_thickness_f32_u($c_ambient, FFI::addr($c_film), $c_wavelength, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_film_extremum_wavelength_u. */
    public static function filmExtremumWavelengthMeasured(Measured $ambient, Measured $filmIndex, Measured $thickness, Measured $angle, float $order): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_filmIndex = Native::measured($ffi, $filmIndex, false);
        $c_thickness = Native::measured($ffi, $thickness, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_extremum_wavelength_u($c_ambient, $c_filmIndex, $c_thickness, $c_angle, $order, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_film_extremum_wavelength_f32_u. */
    public static function filmExtremumWavelengthMeasuredF32(Measured $ambient, Measured $filmIndex, Measured $thickness, Measured $angle, float $order): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_filmIndex = Native::measured($ffi, $filmIndex, true);
        $c_thickness = Native::measured($ffi, $thickness, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_extremum_wavelength_f32_u($c_ambient, $c_filmIndex, $c_thickness, $c_angle, $order, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_film_thickness_from_fringes_u. */
    public static function filmThicknessFromFringesMeasured(Measured $ambient, Measured $filmIndex, Measured $angle, Measured $wavelength1, Measured $wavelength2): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_filmIndex = Native::measured($ffi, $filmIndex, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $c_wavelength1 = Native::measured($ffi, $wavelength1, false);
        $c_wavelength2 = Native::measured($ffi, $wavelength2, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_thickness_from_fringes_u($c_ambient, $c_filmIndex, $c_angle, $c_wavelength1, $c_wavelength2, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_film_thickness_from_fringes_f32_u. */
    public static function filmThicknessFromFringesMeasuredF32(Measured $ambient, Measured $filmIndex, Measured $angle, Measured $wavelength1, Measured $wavelength2): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_filmIndex = Native::measured($ffi, $filmIndex, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $c_wavelength1 = Native::measured($ffi, $wavelength1, true);
        $c_wavelength2 = Native::measured($ffi, $wavelength2, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_thickness_from_fringes_f32_u($c_ambient, $c_filmIndex, $c_angle, $c_wavelength1, $c_wavelength2, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_ideal_ar_index_u. */
    public static function idealArIndexMeasured(Measured $ambient, Measured $substrate): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_substrate = Native::measured($ffi, $substrate, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ideal_ar_index_u($c_ambient, $c_substrate, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_ideal_ar_index_f32_u. */
    public static function idealArIndexMeasuredF32(Measured $ambient, Measured $substrate): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_substrate = Native::measured($ffi, $substrate, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ideal_ar_index_f32_u($c_ambient, $c_substrate, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_quarter_wave_ar_reflectance_u. */
    public static function quarterWaveArReflectanceMeasured(Measured $ambient, Measured $film, Measured $substrate): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_film = Native::measured($ffi, $film, false);
        $c_substrate = Native::measured($ffi, $substrate, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_ar_reflectance_u($c_ambient, $c_film, $c_substrate, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_quarter_wave_ar_reflectance_f32_u. */
    public static function quarterWaveArReflectanceMeasuredF32(Measured $ambient, Measured $film, Measured $substrate): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_film = Native::measured($ffi, $film, true);
        $c_substrate = Native::measured($ffi, $substrate, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_ar_reflectance_f32_u($c_ambient, $c_film, $c_substrate, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_v_coat_thicknesses_u. */
    public static function vCoatThicknessesMeasured(Measured $ambient, Measured $outer, Measured $inner, Measured $substrate, Measured $wavelength): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_outer = Native::measured($ffi, $outer, false);
        $c_inner = Native::measured($ffi, $inner, false);
        $c_substrate = Native::measured($ffi, $substrate, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $out = $ffi->new('rm_thinfilm_measured[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_v_coat_thicknesses_u($c_ambient, $c_outer, $c_inner, $c_substrate, $c_wavelength, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'array', $note);
    }

    /** Call rm_thinfilm_v_coat_thicknesses_f32_u. */
    public static function vCoatThicknessesMeasuredF32(Measured $ambient, Measured $outer, Measured $inner, Measured $substrate, Measured $wavelength): array
    {
        $ffi = Native::ffi();
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_outer = Native::measured($ffi, $outer, true);
        $c_inner = Native::measured($ffi, $inner, true);
        $c_substrate = Native::measured($ffi, $substrate, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_v_coat_thicknesses_f32_u($c_ambient, $c_outer, $c_inner, $c_substrate, $c_wavelength, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'array', $note);
    }

    /** Call rm_thinfilm_rho_from_angles_u. */
    public static function rhoFromAnglesMeasured(Measured $psi, Measured $delta): array
    {
        $ffi = Native::ffi();
        $c_psi = Native::measured($ffi, $psi, false);
        $c_delta = Native::measured($ffi, $delta, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rho_from_angles_u($c_psi, $c_delta, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_rho_from_angles_f32_u. */
    public static function rhoFromAnglesMeasuredF32(Measured $psi, Measured $delta): array
    {
        $ffi = Native::ffi();
        $c_psi = Native::measured($ffi, $psi, true);
        $c_delta = Native::measured($ffi, $delta, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rho_from_angles_f32_u($c_psi, $c_delta, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_ellipsometric_nsc_u. */
    public static function ellipsometricNscMeasured(Measured $psi, Measured $delta): array
    {
        $ffi = Native::ffi();
        $c_psi = Native::measured($ffi, $psi, false);
        $c_delta = Native::measured($ffi, $delta, false);
        $out = $ffi->new('rm_thinfilm_measured[3]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_nsc_u($c_psi, $c_delta, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'array', $note);
    }

    /** Call rm_thinfilm_ellipsometric_nsc_f32_u. */
    public static function ellipsometricNscMeasuredF32(Measured $psi, Measured $delta): array
    {
        $ffi = Native::ffi();
        $c_psi = Native::measured($ffi, $psi, true);
        $c_delta = Native::measured($ffi, $delta, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[3]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_nsc_f32_u($c_psi, $c_delta, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'array', $note);
    }

    /** Call rm_thinfilm_pseudo_dielectric_from_angles_u. */
    public static function pseudoDielectricFromAnglesMeasured(Measured $psi, Measured $delta, Measured $ambient, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_psi = Native::measured($ffi, $psi, false);
        $c_delta = Native::measured($ffi, $delta, false);
        $c_ambient = Native::measured($ffi, $ambient, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured_complex[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_from_angles_u($c_psi, $c_delta, $c_ambient, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_pseudo_dielectric_from_angles_f32_u. */
    public static function pseudoDielectricFromAnglesMeasuredF32(Measured $psi, Measured $delta, Measured $ambient, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_psi = Native::measured($ffi, $psi, true);
        $c_delta = Native::measured($ffi, $delta, true);
        $c_ambient = Native::measured($ffi, $ambient, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_complex_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_from_angles_f32_u($c_psi, $c_delta, $c_ambient, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'complex', $note);
    }

    /** Call rm_thinfilm_tir_phase_shifts_u. */
    public static function tirPhaseShiftsMeasured(Measured $incident, Measured $transmitted, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, false);
        $c_transmitted = Native::measured($ffi, $transmitted, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_shifts_u($c_incident, $c_transmitted, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'array', $note);
    }

    /** Call rm_thinfilm_tir_phase_shifts_f32_u. */
    public static function tirPhaseShiftsMeasuredF32(Measured $incident, Measured $transmitted, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, true);
        $c_transmitted = Native::measured($ffi, $transmitted, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[2]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_shifts_f32_u($c_incident, $c_transmitted, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'array', $note);
    }

    /** Call rm_thinfilm_tir_phase_difference_u. */
    public static function tirPhaseDifferenceMeasured(Measured $incident, Measured $transmitted, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, false);
        $c_transmitted = Native::measured($ffi, $transmitted, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_difference_u($c_incident, $c_transmitted, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_tir_phase_difference_f32_u. */
    public static function tirPhaseDifferenceMeasuredF32(Measured $incident, Measured $transmitted, Measured $angle): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, true);
        $c_transmitted = Native::measured($ffi, $transmitted, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_difference_f32_u($c_incident, $c_transmitted, $c_angle, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_penetration_depth_u. */
    public static function penetrationDepthMeasured(Measured $incident, Measured $transmitted, Measured $angle, Measured $wavelength): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, false);
        $c_transmitted = Native::measured($ffi, $transmitted, false);
        $c_angle = Native::measured($ffi, $angle, false);
        $c_wavelength = Native::measured($ffi, $wavelength, false);
        $out = $ffi->new('rm_thinfilm_measured[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_penetration_depth_u($c_incident, $c_transmitted, $c_angle, $c_wavelength, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }

    /** Call rm_thinfilm_penetration_depth_f32_u. */
    public static function penetrationDepthMeasuredF32(Measured $incident, Measured $transmitted, Measured $angle, Measured $wavelength): array
    {
        $ffi = Native::ffi();
        $c_incident = Native::measured($ffi, $incident, true);
        $c_transmitted = Native::measured($ffi, $transmitted, true);
        $c_angle = Native::measured($ffi, $angle, true);
        $c_wavelength = Native::measured($ffi, $wavelength, true);
        $out = $ffi->new('rm_thinfilm_measured_f32[1]');
        $note = $ffi->new('int32_t[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_penetration_depth_f32_u($c_incident, $c_transmitted, $c_angle, $c_wavelength, $out, $note, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredResults($out, 'single', $note);
    }
}
