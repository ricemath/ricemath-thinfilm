<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Thinfilm;

use FFI;

/** Generated static wrappers: Thinfilm. */
final class Thinfilm
{
    /** Call rm_thinfilm_normal_index. */
    public static function normalIndex(Complex $index, float $tangentialIndex): Complex
    {
        $ffi = Native::ffi();
        $c_index = Native::complex($ffi, $index, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_normal_index(FFI::addr($c_index), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_normal_index_f32. */
    public static function normalIndexF32(Complex $index, float $tangentialIndex): Complex
    {
        $ffi = Native::ffi();
        $c_index = Native::complex($ffi, $index, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_normal_index_f32(FFI::addr($c_index), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_fresnel_reflection. */
    public static function fresnelReflection(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, false);
        $c_transmitted = Native::complex($ffi, $transmitted, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_reflection($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_fresnel_reflection_f32. */
    public static function fresnelReflectionF32(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, true);
        $c_transmitted = Native::complex($ffi, $transmitted, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_reflection_f32($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_fresnel_transmission. */
    public static function fresnelTransmission(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, false);
        $c_transmitted = Native::complex($ffi, $transmitted, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_transmission($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_fresnel_transmission_f32. */
    public static function fresnelTransmissionF32(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, true);
        $c_transmitted = Native::complex($ffi, $transmitted, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_fresnel_transmission_f32($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_interface_reflectance. */
    public static function interfaceReflectance(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): float
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, false);
        $c_transmitted = Native::complex($ffi, $transmitted, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_reflectance($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_interface_reflectance_f32. */
    public static function interfaceReflectanceF32(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): float
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, true);
        $c_transmitted = Native::complex($ffi, $transmitted, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_reflectance_f32($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_interface_transmittance. */
    public static function interfaceTransmittance(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): float
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, false);
        $c_transmitted = Native::complex($ffi, $transmitted, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_transmittance($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_interface_transmittance_f32. */
    public static function interfaceTransmittanceF32(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): float
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, true);
        $c_transmitted = Native::complex($ffi, $transmitted, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_interface_transmittance_f32($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_brewster_angle. */
    public static function brewsterAngle(float $incident, float $transmitted): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_brewster_angle($incident, $transmitted, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_brewster_angle_f32. */
    public static function brewsterAngleF32(float $incident, float $transmitted): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_brewster_angle_f32($incident, $transmitted, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_critical_angle. */
    public static function criticalAngle(float $incident, float $transmitted): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_critical_angle($incident, $transmitted, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_critical_angle_f32. */
    public static function criticalAngleF32(float $incident, float $transmitted): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_critical_angle_f32($incident, $transmitted, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_refraction_angle. */
    public static function refractionAngle(float $incident, float $transmitted, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_refraction_angle($incident, $transmitted, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_refraction_angle_f32. */
    public static function refractionAngleF32(float $incident, float $transmitted, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_refraction_angle_f32($incident, $transmitted, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_film_reflection. */
    public static function filmReflection(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflection($polarization, $ambient, FFI::addr($c_film), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_film_reflection_f32. */
    public static function filmReflectionF32(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflection_f32($polarization, $ambient, FFI::addr($c_film), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_film_transmission. */
    public static function filmTransmission(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmission($polarization, $ambient, FFI::addr($c_film), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_film_transmission_f32. */
    public static function filmTransmissionF32(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmission_f32($polarization, $ambient, FFI::addr($c_film), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_film_reflectance. */
    public static function filmReflectance(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflectance($polarization, $ambient, FFI::addr($c_film), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_film_reflectance_f32. */
    public static function filmReflectanceF32(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_reflectance_f32($polarization, $ambient, FFI::addr($c_film), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_film_transmittance. */
    public static function filmTransmittance(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmittance($polarization, $ambient, FFI::addr($c_film), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_film_transmittance_f32. */
    public static function filmTransmittanceF32(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_transmittance_f32($polarization, $ambient, FFI::addr($c_film), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_internal_transmittance. */
    public static function internalTransmittance(Layer $layer, float $tangentialIndex, float $wavelength): float
    {
        $ffi = Native::ffi();
        $c_layer = Native::layer($ffi, $layer, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_internal_transmittance(FFI::addr($c_layer), $tangentialIndex, $wavelength, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_internal_transmittance_f32. */
    public static function internalTransmittanceF32(Layer $layer, float $tangentialIndex, float $wavelength): float
    {
        $ffi = Native::ffi();
        $c_layer = Native::layer($ffi, $layer, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_internal_transmittance_f32(FFI::addr($c_layer), $tangentialIndex, $wavelength, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_cascade_reflectance. */
    public static function cascadeReflectance(float $frontReflectance, float $frontTransmittance, float $frontReflectanceBack, float $frontTransmittanceBack, float $backReflectance, float $internal): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_reflectance($frontReflectance, $frontTransmittance, $frontReflectanceBack, $frontTransmittanceBack, $backReflectance, $internal, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_cascade_reflectance_f32. */
    public static function cascadeReflectanceF32(float $frontReflectance, float $frontTransmittance, float $frontReflectanceBack, float $frontTransmittanceBack, float $backReflectance, float $internal): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_reflectance_f32($frontReflectance, $frontTransmittance, $frontReflectanceBack, $frontTransmittanceBack, $backReflectance, $internal, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_cascade_transmittance. */
    public static function cascadeTransmittance(float $frontTransmittance, float $frontReflectanceBack, float $backReflectance, float $backTransmittance, float $internal): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_transmittance($frontTransmittance, $frontReflectanceBack, $backReflectance, $backTransmittance, $internal, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_cascade_transmittance_f32. */
    public static function cascadeTransmittanceF32(float $frontTransmittance, float $frontReflectanceBack, float $backReflectance, float $backTransmittance, float $internal): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cascade_transmittance_f32($frontTransmittance, $frontReflectanceBack, $backReflectance, $backTransmittance, $internal, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_slab_reflectance. */
    public static function slabReflectance(int $polarization, float $ambient, Layer $slab, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_slab = Native::layer($ffi, $slab, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_reflectance($polarization, $ambient, FFI::addr($c_slab), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_slab_reflectance_f32. */
    public static function slabReflectanceF32(int $polarization, float $ambient, Layer $slab, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_slab = Native::layer($ffi, $slab, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_reflectance_f32($polarization, $ambient, FFI::addr($c_slab), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_slab_transmittance. */
    public static function slabTransmittance(int $polarization, float $ambient, Layer $slab, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_slab = Native::layer($ffi, $slab, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_transmittance($polarization, $ambient, FFI::addr($c_slab), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_slab_transmittance_f32. */
    public static function slabTransmittanceF32(int $polarization, float $ambient, Layer $slab, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_slab = Native::layer($ffi, $slab, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_slab_transmittance_f32($polarization, $ambient, FFI::addr($c_slab), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_pseudo_dielectric. */
    public static function pseudoDielectric(Complex $rP, Complex $rS, float $ambient, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_rP = Native::complex($ffi, $rP, false);
        $c_rS = Native::complex($ffi, $rS, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric(FFI::addr($c_rP), FFI::addr($c_rS), $ambient, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_pseudo_dielectric_f32. */
    public static function pseudoDielectricF32(Complex $rP, Complex $rS, float $ambient, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_rP = Native::complex($ffi, $rP, true);
        $c_rS = Native::complex($ffi, $rS, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_f32(FFI::addr($c_rP), FFI::addr($c_rS), $ambient, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_quarter_wave_thickness. */
    public static function quarterWaveThickness(float $index, float $wavelength, float $tangentialIndex): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_thickness($index, $wavelength, $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_quarter_wave_thickness_f32. */
    public static function quarterWaveThicknessF32(float $index, float $wavelength, float $tangentialIndex): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_thickness_f32($index, $wavelength, $tangentialIndex, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_bragg_reflectance. */
    public static function braggReflectance(float $high, float $low, int $pairs, float $ambient, float $substrate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_reflectance($high, $low, $pairs, $ambient, $substrate, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_bragg_reflectance_f32. */
    public static function braggReflectanceF32(float $high, float $low, int $pairs, float $ambient, float $substrate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_reflectance_f32($high, $low, $pairs, $ambient, $substrate, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_bragg_bandwidth. */
    public static function braggBandwidth(float $high, float $low): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_bandwidth($high, $low, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_bragg_bandwidth_f32. */
    public static function braggBandwidthF32(float $high, float $low): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_bragg_bandwidth_f32($high, $low, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_ellipsometric_angles. */
    public static function ellipsometricAngles(Complex $rP, Complex $rS): array
    {
        $ffi = Native::ffi();
        $c_rP = Native::complex($ffi, $rP, false);
        $c_rS = Native::complex($ffi, $rS, false);
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_angles(FFI::addr($c_rP), FFI::addr($c_rS), $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_ellipsometric_angles_f32. */
    public static function ellipsometricAnglesF32(Complex $rP, Complex $rS): array
    {
        $ffi = Native::ffi();
        $c_rP = Native::complex($ffi, $rP, true);
        $c_rS = Native::complex($ffi, $rS, true);
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_angles_f32(FFI::addr($c_rP), FFI::addr($c_rS), $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_chromaticity. */
    public static function chromaticity(array $xyz): array
    {
        $ffi = Native::ffi();
        $c_xyz = Native::fixed($ffi, $xyz, 3, false);
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_chromaticity($c_xyz, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_chromaticity_f32. */
    public static function chromaticityF32(array $xyz): array
    {
        $ffi = Native::ffi();
        $c_xyz = Native::fixed($ffi, $xyz, 3, true);
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_chromaticity_f32($c_xyz, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_cielab. */
    public static function cielab(array $xyz, array $white): array
    {
        $ffi = Native::ffi();
        $c_xyz = Native::fixed($ffi, $xyz, 3, false);
        $c_white = Native::fixed($ffi, $white, 3, false);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cielab($c_xyz, $c_white, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_cielab_f32. */
    public static function cielabF32(array $xyz, array $white): array
    {
        $ffi = Native::ffi();
        $c_xyz = Native::fixed($ffi, $xyz, 3, true);
        $c_white = Native::fixed($ffi, $white, 3, true);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cielab_f32($c_xyz, $c_white, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_stack_reflection. */
    public static function stackReflection(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_reflection($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_stack_reflection_f32. */
    public static function stackReflectionF32(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_reflection_f32($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_stack_transmission. */
    public static function stackTransmission(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_transmission($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_stack_transmission_f32. */
    public static function stackTransmissionF32(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_transmission_f32($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_stack_reflectance. */
    public static function stackReflectance(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_reflectance($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_reflectance_f32. */
    public static function stackReflectanceF32(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_reflectance_f32($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_transmittance. */
    public static function stackTransmittance(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_transmittance($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_transmittance_f32. */
    public static function stackTransmittanceF32(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_transmittance_f32($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_absorptance. */
    public static function stackAbsorptance(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_absorptance($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_absorptance_f32. */
    public static function stackAbsorptanceF32(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_absorptance_f32($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_tristimulus. */
    public static function tristimulus(array $spectrum, array $xWeights, array $yWeights, array $zWeights): array
    {
        $ffi = Native::ffi();
        $c_spectrum = Native::reals($ffi, $spectrum, false);
        $c_xWeights = Native::reals($ffi, $xWeights, false);
        $c_yWeights = Native::reals($ffi, $yWeights, false);
        $c_zWeights = Native::reals($ffi, $zWeights, false);
        Native::sameLength($spectrum, $xWeights, $yWeights, $zWeights);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tristimulus($c_spectrum, $c_xWeights, $c_yWeights, $c_zWeights, count($zWeights), $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_tristimulus_f32. */
    public static function tristimulusF32(array $spectrum, array $xWeights, array $yWeights, array $zWeights): array
    {
        $ffi = Native::ffi();
        $c_spectrum = Native::reals($ffi, $spectrum, true);
        $c_xWeights = Native::reals($ffi, $xWeights, true);
        $c_yWeights = Native::reals($ffi, $yWeights, true);
        $c_zWeights = Native::reals($ffi, $zWeights, true);
        Native::sameLength($spectrum, $xWeights, $yWeights, $zWeights);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tristimulus_f32($c_spectrum, $c_xWeights, $c_yWeights, $c_zWeights, count($zWeights), $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_ideal_ar_index. */
    public static function idealArIndex(float $ambient, float $substrate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ideal_ar_index($ambient, $substrate, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_ideal_ar_index_f32. */
    public static function idealArIndexF32(float $ambient, float $substrate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ideal_ar_index_f32($ambient, $substrate, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_quarter_wave_ar_reflectance. */
    public static function quarterWaveArReflectance(float $ambient, float $film, float $substrate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_ar_reflectance($ambient, $film, $substrate, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_quarter_wave_ar_reflectance_f32. */
    public static function quarterWaveArReflectanceF32(float $ambient, float $film, float $substrate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_quarter_wave_ar_reflectance_f32($ambient, $film, $substrate, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_v_coat_thicknesses. */
    public static function vCoatThicknesses(float $ambient, float $outer, float $inner, float $substrate, float $wavelength): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_v_coat_thicknesses($ambient, $outer, $inner, $substrate, $wavelength, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_v_coat_thicknesses_f32. */
    public static function vCoatThicknessesF32(float $ambient, float $outer, float $inner, float $substrate, float $wavelength): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_v_coat_thicknesses_f32($ambient, $outer, $inner, $substrate, $wavelength, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_rho_from_angles. */
    public static function rhoFromAngles(float $psi, float $delta): Complex
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rho_from_angles($psi, $delta, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_rho_from_angles_f32. */
    public static function rhoFromAnglesF32(float $psi, float $delta): Complex
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rho_from_angles_f32($psi, $delta, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_ellipsometric_nsc. */
    public static function ellipsometricNsc(float $psi, float $delta): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_nsc($psi, $delta, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_ellipsometric_nsc_f32. */
    public static function ellipsometricNscF32(float $psi, float $delta): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_ellipsometric_nsc_f32($psi, $delta, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_pseudo_dielectric_from_angles. */
    public static function pseudoDielectricFromAngles(float $psi, float $delta, float $ambient, float $angle): Complex
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_from_angles($psi, $delta, $ambient, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_pseudo_dielectric_from_angles_f32. */
    public static function pseudoDielectricFromAnglesF32(float $psi, float $delta, float $ambient, float $angle): Complex
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_pseudo_dielectric_from_angles_f32($psi, $delta, $ambient, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_incoherent_stack_reflectance. */
    public static function incoherentStackReflectance(int $polarization, float $ambient, array $layers, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_incoherent_stack_reflectance($polarization, $ambient, $c_layers, count($layers), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_incoherent_stack_reflectance_f32. */
    public static function incoherentStackReflectanceF32(int $polarization, float $ambient, array $layers, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_incoherent_stack_reflectance_f32($polarization, $ambient, $c_layers, count($layers), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_incoherent_stack_transmittance. */
    public static function incoherentStackTransmittance(int $polarization, float $ambient, array $layers, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_incoherent_stack_transmittance($polarization, $ambient, $c_layers, count($layers), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_incoherent_stack_transmittance_f32. */
    public static function incoherentStackTransmittanceF32(int $polarization, float $ambient, array $layers, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_incoherent_stack_transmittance_f32($polarization, $ambient, $c_layers, count($layers), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_incoherent_stack_absorptance. */
    public static function incoherentStackAbsorptance(int $polarization, float $ambient, array $layers, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_incoherent_stack_absorptance($polarization, $ambient, $c_layers, count($layers), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_incoherent_stack_absorptance_f32. */
    public static function incoherentStackAbsorptanceF32(int $polarization, float $ambient, array $layers, float $exit, float $wavelength, float $angle): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_incoherent_stack_absorptance_f32($polarization, $ambient, $c_layers, count($layers), $exit, $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_layer_absorptance. */
    public static function stackLayerAbsorptance(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle, int $layer): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_layer_absorptance($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $layer, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_layer_absorptance_f32. */
    public static function stackLayerAbsorptanceF32(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle, int $layer): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_layer_absorptance_f32($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $layer, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_flux_at. */
    public static function stackFluxAt(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle, int $layer, float $depth): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_flux_at($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $layer, $depth, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_flux_at_f32. */
    public static function stackFluxAtF32(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle, int $layer, float $depth): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_flux_at_f32($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $layer, $depth, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_absorption_density. */
    public static function stackAbsorptionDensity(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle, int $layer, float $depth): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_absorption_density($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $layer, $depth, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_absorption_density_f32. */
    public static function stackAbsorptionDensityF32(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle, int $layer, float $depth): float
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_absorption_density_f32($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $layer, $depth, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_stack_layer_absorptances. */
    public static function stackLayerAbsorptances(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): array
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double[' . count($layers) . ']');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_layer_absorptances($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, count($layers));
    }

    /** Call rm_thinfilm_stack_layer_absorptances_f32. */
    public static function stackLayerAbsorptancesF32(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): array
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float[' . count($layers) . ']');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_layer_absorptances_f32($polarization, $ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, count($layers));
    }

    /** Call rm_thinfilm_stack_ellipsometric_angles. */
    public static function stackEllipsometricAngles(float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): array
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, false);
        $c_substrate = Native::complex($ffi, $substrate, false);
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_ellipsometric_angles($ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_stack_ellipsometric_angles_f32. */
    public static function stackEllipsometricAnglesF32(float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): array
    {
        $ffi = Native::ffi();
        $c_layers = Native::layers($ffi, $layers, true);
        $c_substrate = Native::complex($ffi, $substrate, true);
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_stack_ellipsometric_angles_f32($ambient, $c_layers, count($layers), FFI::addr($c_substrate), $wavelength, $angle, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_tir_phase_shifts. */
    public static function tirPhaseShifts(float $incident, float $transmitted, float $angle): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_shifts($incident, $transmitted, $angle, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_tir_phase_shifts_f32. */
    public static function tirPhaseShiftsF32(float $incident, float $transmitted, float $angle): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_shifts_f32($incident, $transmitted, $angle, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 2);
    }

    /** Call rm_thinfilm_tir_phase_difference. */
    public static function tirPhaseDifference(float $incident, float $transmitted, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_difference($incident, $transmitted, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_tir_phase_difference_f32. */
    public static function tirPhaseDifferenceF32(float $incident, float $transmitted, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_tir_phase_difference_f32($incident, $transmitted, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_penetration_depth. */
    public static function penetrationDepth(float $incident, float $transmitted, float $angle, float $wavelength): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_penetration_depth($incident, $transmitted, $angle, $wavelength, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_penetration_depth_f32. */
    public static function penetrationDepthF32(float $incident, float $transmitted, float $angle, float $wavelength): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_penetration_depth_f32($incident, $transmitted, $angle, $wavelength, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_xyz_from_cielab. */
    public static function xyzFromCielab(array $lab, array $white): array
    {
        $ffi = Native::ffi();
        $c_lab = Native::fixed($ffi, $lab, 3, false);
        $c_white = Native::fixed($ffi, $white, 3, false);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_xyz_from_cielab($c_lab, $c_white, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_xyz_from_cielab_f32. */
    public static function xyzFromCielabF32(array $lab, array $white): array
    {
        $ffi = Native::ffi();
        $c_lab = Native::fixed($ffi, $lab, 3, true);
        $c_white = Native::fixed($ffi, $white, 3, true);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_xyz_from_cielab_f32($c_lab, $c_white, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_cielch. */
    public static function cielch(array $lab): array
    {
        $ffi = Native::ffi();
        $c_lab = Native::fixed($ffi, $lab, 3, false);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cielch($c_lab, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_cielch_f32. */
    public static function cielchF32(array $lab): array
    {
        $ffi = Native::ffi();
        $c_lab = Native::fixed($ffi, $lab, 3, true);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_cielch_f32($c_lab, $out, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::items($out, 3);
    }

    /** Call rm_thinfilm_delta_e76. */
    public static function deltaE76(array $lab1, array $lab2): float
    {
        $ffi = Native::ffi();
        $c_lab1 = Native::fixed($ffi, $lab1, 3, false);
        $c_lab2 = Native::fixed($ffi, $lab2, 3, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_delta_e76($c_lab1, $c_lab2, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_delta_e76_f32. */
    public static function deltaE76F32(array $lab1, array $lab2): float
    {
        $ffi = Native::ffi();
        $c_lab1 = Native::fixed($ffi, $lab1, 3, true);
        $c_lab2 = Native::fixed($ffi, $lab2, 3, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_delta_e76_f32($c_lab1, $c_lab2, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_delta_e2000. */
    public static function deltaE2000(array $lab1, array $lab2): float
    {
        $ffi = Native::ffi();
        $c_lab1 = Native::fixed($ffi, $lab1, 3, false);
        $c_lab2 = Native::fixed($ffi, $lab2, 3, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_delta_e2000($c_lab1, $c_lab2, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_delta_e2000_f32. */
    public static function deltaE2000F32(array $lab1, array $lab2): float
    {
        $ffi = Native::ffi();
        $c_lab1 = Native::fixed($ffi, $lab1, 3, true);
        $c_lab2 = Native::fixed($ffi, $lab2, 3, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_delta_e2000_f32($c_lab1, $c_lab2, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_rough_reflection. */
    public static function roughReflection(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex, float $wavelength, float $roughness): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, false);
        $c_transmitted = Native::complex($ffi, $transmitted, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_reflection($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, $wavelength, $roughness, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_rough_reflection_f32. */
    public static function roughReflectionF32(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex, float $wavelength, float $roughness): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, true);
        $c_transmitted = Native::complex($ffi, $transmitted, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_reflection_f32($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, $wavelength, $roughness, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_debye_waller_reflection. */
    public static function debyeWallerReflection(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex, float $wavelength, float $roughness): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, false);
        $c_transmitted = Native::complex($ffi, $transmitted, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_debye_waller_reflection($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, $wavelength, $roughness, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_debye_waller_reflection_f32. */
    public static function debyeWallerReflectionF32(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex, float $wavelength, float $roughness): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, true);
        $c_transmitted = Native::complex($ffi, $transmitted, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_debye_waller_reflection_f32($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, $wavelength, $roughness, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_rough_transmission. */
    public static function roughTransmission(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex, float $wavelength, float $roughness): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, false);
        $c_transmitted = Native::complex($ffi, $transmitted, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_transmission($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, $wavelength, $roughness, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_rough_transmission_f32. */
    public static function roughTransmissionF32(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex, float $wavelength, float $roughness): Complex
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, true);
        $c_transmitted = Native::complex($ffi, $transmitted, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_transmission_f32($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, $wavelength, $roughness, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_rough_interface_reflectance. */
    public static function roughInterfaceReflectance(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex, float $wavelength, float $roughness): float
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, false);
        $c_transmitted = Native::complex($ffi, $transmitted, false);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_interface_reflectance($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, $wavelength, $roughness, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_rough_interface_reflectance_f32. */
    public static function roughInterfaceReflectanceF32(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex, float $wavelength, float $roughness): float
    {
        $ffi = Native::ffi();
        $c_incident = Native::complex($ffi, $incident, true);
        $c_transmitted = Native::complex($ffi, $transmitted, true);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_rough_interface_reflectance_f32($polarization, FFI::addr($c_incident), FFI::addr($c_transmitted), $tangentialIndex, $wavelength, $roughness, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_film_phase_thickness. */
    public static function filmPhaseThickness(float $ambient, Layer $film, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, false);
        $out = $ffi->new('rm_thinfilm_complex');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_phase_thickness($ambient, FFI::addr($c_film), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_film_phase_thickness_f32. */
    public static function filmPhaseThicknessF32(float $ambient, Layer $film, float $wavelength, float $angle): Complex
    {
        $ffi = Native::ffi();
        $c_film = Native::layer($ffi, $film, true);
        $out = $ffi->new('rm_thinfilm_complex_f32');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_phase_thickness_f32($ambient, FFI::addr($c_film), $wavelength, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Complex($out->re, $out->im);
    }

    /** Call rm_thinfilm_film_extremum_wavelength. */
    public static function filmExtremumWavelength(float $ambient, float $filmIndex, float $thickness, float $angle, float $order): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_extremum_wavelength($ambient, $filmIndex, $thickness, $angle, $order, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_film_extremum_wavelength_f32. */
    public static function filmExtremumWavelengthF32(float $ambient, float $filmIndex, float $thickness, float $angle, float $order): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_extremum_wavelength_f32($ambient, $filmIndex, $thickness, $angle, $order, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_film_thickness_from_fringes. */
    public static function filmThicknessFromFringes(float $ambient, float $filmIndex, float $angle, float $wavelength1, float $wavelength2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_thickness_from_fringes($ambient, $filmIndex, $angle, $wavelength1, $wavelength2, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_film_thickness_from_fringes_f32. */
    public static function filmThicknessFromFringesF32(float $ambient, float $filmIndex, float $angle, float $wavelength1, float $wavelength2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_thinfilm_error_detail');
        $code = $ffi->rm_thinfilm_film_thickness_from_fringes_f32($ambient, $filmIndex, $angle, $wavelength1, $wavelength2, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /** Call rm_thinfilm_error_kind. */
    public static function errorKind(int $code): int
    {
        $ffi = Native::ffi();
        return $ffi->rm_thinfilm_error_kind($code);
    }

    /** Call rm_thinfilm_error_kind_name. */
    public static function errorKindName(int $code): string
    {
        $ffi = Native::ffi();
        return \FFI::string($ffi->rm_thinfilm_error_kind_name($code));
    }

    /** Call rm_thinfilm_version. */
    public static function version(): string
    {
        $ffi = Native::ffi();
        return \FFI::string($ffi->rm_thinfilm_version());
    }

    /** Call rm_thinfilm_uncertain_note_text. */
    public static function uncertainNoteText(int $note): string
    {
        $ffi = Native::ffi();
        return \FFI::string($ffi->rm_thinfilm_uncertain_note_text($note));
    }
}
