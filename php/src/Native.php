<?php
declare(strict_types=1);

namespace RiceMath\Thinfilm;

use FFI;
use FFI\CData;

/** Load the C library and convert values for the generated wrappers. */
final class Native
{
    private static ?FFI $ffi = null;

    /** Return the file name of the library for this operating system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_thinfilm_capi.dll',
            'Darwin' => 'libricemath_thinfilm_capi.dylib',
            default => 'libricemath_thinfilm_capi.so',
        };
    }

    /**
     * Return the places the loader tries, in order.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $found = [];
        $env = getenv('RICEMATH_THINFILM_LIB');
        if ($env !== false && $env !== '') {
            $found[] = $env;
        }
        $found[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $found[] = self::fileName();
        return $found;
    }

    /** Return the FFI object. The first call loads the library. */
    public static function ffi(): FFI
    {
        if (self::$ffi === null) {
            self::$ffi = self::load();
        }
        return self::$ffi;
    }

    /** Forget the loaded library (for tests). */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    private static function load(): FFI
    {
        if (!extension_loaded('ffi')) {
            throw new ThinfilmException(ErrorKind::LoadFailed, 'the PHP extension ffi is not loaded');
        }
        $header = file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            try {
                return FFI::cdef((string) $header, $path);
            } catch (\Throwable $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new ThinfilmException(
            ErrorKind::LoadFailed,
            'cannot load the library; tried: ' . implode('; ', $tried),
        );
    }

    /** Throw ThinfilmException when the C status code is not 0. */
    public static function check(int $code, CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        throw new ThinfilmException(
            ErrorKind::fromCode($code & 255),
            FFI::string($detail->reason),
            FFI::string($detail->field),
            $code,
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }

    private static function bad(string $text): ThinfilmException
    {
        return new ThinfilmException(ErrorKind::BadArgument, $text);
    }

    private static function suffix(bool $f32): string
    {
        return $f32 ? '_f32' : '';
    }

    public static function complex(FFI $ffi, Complex $value, bool $f32): CData
    {
        $c = $ffi->new('rm_thinfilm_complex' . self::suffix($f32));
        $c->re = $value->re;
        $c->im = $value->im;
        return $c;
    }

    public static function layer(FFI $ffi, Layer $value, bool $f32): CData
    {
        $c = $ffi->new('rm_thinfilm_layer' . self::suffix($f32));
        $c->index->re = $value->index->re;
        $c->index->im = $value->index->im;
        $c->thickness = $value->thickness;
        return $c;
    }

    /** @param list<Layer> $layers */
    public static function layers(FFI $ffi, array $layers, bool $f32): CData
    {
        $c = $ffi->new('rm_thinfilm_layer' . self::suffix($f32) . '[' . max(1, count($layers)) . ']');
        foreach (array_values($layers) as $i => $layer) {
            if (!$layer instanceof Layer) {
                throw self::bad('layers must be a list of Layer');
            }
            $c[$i]->index->re = $layer->index->re;
            $c[$i]->index->im = $layer->index->im;
            $c[$i]->thickness = $layer->thickness;
        }
        return $c;
    }

    /** @param list<float|int> $values */
    public static function reals(FFI $ffi, array $values, bool $f32): CData
    {
        $c = $ffi->new(($f32 ? 'float' : 'double') . '[' . max(1, count($values)) . ']');
        foreach (array_values($values) as $i => $v) {
            $c[$i] = (float) $v;
        }
        return $c;
    }

    /** @param list<float|int> $values */
    public static function fixed(FFI $ffi, array $values, int $size, bool $f32): CData
    {
        if (count($values) !== $size) {
            throw self::bad("expected $size numbers, got " . count($values));
        }
        return self::reals($ffi, $values, $f32);
    }

    /** Check that all arrays have the same length. */
    public static function sameLength(array ...$arrays): void
    {
        foreach ($arrays as $a) {
            if (count($a) !== count($arrays[0])) {
                throw self::bad('the arrays must have the same length');
            }
        }
    }

    /** Check the lengths of the inputs of a propagate call. */
    public static function lengths(array $values, array $stdDevs, ?array $correlation, int $count): void
    {
        if (count($values) !== $count || count($stdDevs) !== $count) {
            throw self::bad("expected $count values and $count standard deviations");
        }
        if ($correlation !== null && count($correlation) !== $count * $count) {
            throw self::bad('the correlation needs ' . ($count * $count) . ' numbers, row by row');
        }
    }

    /** @return list<float> */
    public static function items(CData $array, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = (float) $array[$i];
        }
        return $out;
    }

    public static function measured(FFI $ffi, Measured $m, bool $f32): CData
    {
        $c = $ffi->new('rm_thinfilm_measured' . self::suffix($f32));
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    private static function fill(CData $slot, Measured $m): void
    {
        $slot->value = $m->value;
        $slot->std_dev = $m->stdDev;
    }

    public static function measuredComplex(FFI $ffi, MeasuredComplex $m, bool $f32): CData
    {
        $c = $ffi->new('rm_thinfilm_measured_complex' . self::suffix($f32));
        self::fill($c->re, $m->re);
        self::fill($c->im, $m->im);
        return $c;
    }

    public static function measuredLayer(FFI $ffi, MeasuredLayer $m, bool $f32): CData
    {
        $c = $ffi->new('rm_thinfilm_measured_layer' . self::suffix($f32));
        self::fill($c->index->re, $m->index->re);
        self::fill($c->index->im, $m->index->im);
        self::fill($c->thickness, $m->thickness);
        return $c;
    }

    /**
     * Read the outputs of a measured call.
     *
     * @return list<UncertainValue>
     */
    public static function measuredResults(CData $out, string $shape, CData $note): array
    {
        if ($shape === 'complex') {
            return [
                new UncertainValue((float) $out[0]->re->value, (float) $out[0]->re->std_dev, $note[0]),
                new UncertainValue((float) $out[0]->im->value, (float) $out[0]->im->std_dev, $note[1]),
            ];
        }
        $count = $shape === 'single' ? 1 : count($out);
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = new UncertainValue((float) $out[$i]->value, (float) $out[$i]->std_dev, $note[$i]);
        }
        return $list;
    }

    /**
     * Read the outputs of a propagate call.
     *
     * @return list<UncertainValue>
     */
    public static function propagated(CData $value, CData $stdDev, CData $note, CData $gradient, int $inputs): array
    {
        $list = [];
        for ($i = 0, $n = count($value); $i < $n; $i++) {
            $row = [];
            for ($j = 0; $j < $inputs; $j++) {
                $row[] = (float) $gradient[$i * $inputs + $j];
            }
            $list[] = new UncertainValue((float) $value[$i], (float) $stdDev[$i], $note[$i], $row);
        }
        return $list;
    }
}
