package Math::RiceMath::Thinfilm;

use strict;
use warnings;

use Carp qw(croak);
use Exporter qw(import);

use Math::RiceMath::Thinfilm::Error ();
use Math::RiceMath::Thinfilm::FFI   ();

our $VERSION = '0.1.0';
our @EXPORT_OK;

my $NS = 'Math::RiceMath::Thinfilm::FFI';

# Argument codes: d number, p polarization, c complex, l layer, v three numbers, a number list.
# Result codes: D number, C complex, 2 and 3 lists of numbers.
# Row: name, argument names, argument codes, result code. The C name is rm_thinfilm_<name>.
my @TABLE = (
    [ 'brewster_angle',        'incident transmitted',       'dd',   'D' ],
    [ 'critical_angle',        'incident transmitted',       'dd',   'D' ],
    [ 'refraction_angle',      'incident transmitted angle', 'ddd',  'D' ],
    [ 'tir_phase_shifts',      'incident transmitted angle', 'ddd',  '2' ],
    [ 'tir_phase_difference',  'incident transmitted angle', 'ddd',  'D' ],
    [ 'penetration_depth',     'incident transmitted angle wavelength', 'dddd', 'D' ],
    [ 'tristimulus',           'spectrum x_weights y_weights z_weights', 'aaaa', '3' ],
    [ 'chromaticity',          'xyz',                        'v',    '2' ],
    [ 'cielab',                'xyz white',                  'vv',   '3' ],
    [ 'xyz_from_cielab',       'lab white',                  'vv',   '3' ],
    [ 'cielch',                'lab',                        'v',    '3' ],
    [ 'delta_e76',             'lab1 lab2',                  'vv',   'D' ],
    [ 'delta_e2000',           'lab1 lab2',                  'vv',   'D' ],
    [ 'normal_index',          'index tangential_index',     'cd',   'C' ],
    [ 'fresnel_reflection',    'polarization incident transmitted tangential_index', 'pccd', 'C' ],
    [ 'fresnel_transmission',  'polarization incident transmitted tangential_index', 'pccd', 'C' ],
    [ 'interface_reflectance', 'polarization incident transmitted tangential_index', 'pccd', 'D' ],
    [ 'interface_transmittance', 'polarization incident transmitted tangential_index', 'pccd', 'D' ],
    [   'rough_reflection',
        'polarization incident transmitted tangential_index wavelength roughness',
        'pccddd', 'C'
    ],
    [   'debye_waller_reflection',
        'polarization incident transmitted tangential_index wavelength roughness',
        'pccddd', 'C'
    ],
    [   'rough_transmission',
        'polarization incident transmitted tangential_index wavelength roughness',
        'pccddd', 'C'
    ],
    [   'rough_interface_reflectance',
        'polarization incident transmitted tangential_index wavelength roughness',
        'pccddd', 'D'
    ],
    [ 'film_reflection',   'polarization ambient film substrate wavelength angle', 'pdlcdd', 'C' ],
    [ 'film_transmission', 'polarization ambient film substrate wavelength angle', 'pdlcdd', 'C' ],
    [ 'film_reflectance',  'polarization ambient film substrate wavelength angle', 'pdlcdd', 'D' ],
    [ 'film_transmittance', 'polarization ambient film substrate wavelength angle', 'pdlcdd', 'D' ],
    [ 'film_phase_thickness', 'ambient film wavelength angle', 'dldd', 'C' ],
    [ 'film_extremum_wavelength', 'ambient film_index thickness angle order', 'ddddd', 'D' ],
    [   'film_thickness_from_fringes',
        'ambient film_index angle wavelength_1 wavelength_2',
        'ddddd', 'D'
    ],
);

# The FFI::Platypus type of one code, for f64 or f32.
sub _type {
    my ( $code, $single ) = @_;
    my ( $scalar, $suffix ) = $single ? ( 'float', '32' ) : ( 'double', q{} );
    my %type = (
        d   => $scalar,
        p   => 'sint32',
        c   => "record(${NS}::Complex$suffix)",
        l   => "record(${NS}::Layer$suffix)",
        v   => "${scalar}[3]",
        a   => "${scalar}[]",
        D   => "$scalar*",
        '2' => "${scalar}[2]",
        '3' => "${scalar}[3]",
    );
    $type{C} = $type{c};
    return $type{$code};
}

sub _signature {
    my ( $in, $out, $single ) = @_;
    my @types = map { _type( $_, $single ) } @{$in};
    push @types, 'size_t' if $in->[0] eq 'a';
    return [ @types, _type( $out, $single ), "record(${NS}::Detail)" ];
}

sub _parts {
    my ($value) = @_;
    return @{$value}{qw(re im)} if ref $value eq 'HASH';
    return @{$value}[ 0, 1 ] if ref $value eq 'ARRAY';
    return ( $value, 0 );
}

sub _convert {
    my ( $code, $value, $single ) = @_;
    my $suffix = $single ? '32' : q{};
    if ( $code eq 'c' ) {
        my ( $re, $im ) = _parts($value);
        return "${NS}::Complex$suffix"->new( re => $re, im => $im );
    }
    if ( $code eq 'l' ) {
        my ( $re, $im ) = _parts( $value->{index} );
        return "${NS}::Layer$suffix"->new( re => $re, im => $im, thickness => $value->{thickness} );
    }
    return [ @{$value} ] if $code eq 'v' || $code eq 'a';
    return $value =~ m{\A[sS]\z}xms ? 0 : $value =~ m{\A[pP]\z}xms ? 1 : $value if $code eq 'p';
    return $value;
}

sub _new_out {
    my ( $code, $single ) = @_;
    return "${NS}::Complex" . ( $single ? '32' : q{} ) if $code eq 'C';
    return $code eq 'D' ? \my $slot : [ (0) x $code ];
}

sub _result {
    my ( $code, $out ) = @_;
    return { re => $out->re, im => $out->im } if $code eq 'C';
    return ${$out} if $code eq 'D';
    return $out;
}

sub _call {
    my ( $function, $in, $out_code, $single, @values ) = @_;
    my @args = map { _convert( $in->[$_], $values[$_], $single ) } 0 .. $#{$in};
    if ( $in->[0] eq 'a' ) {
        my $length = @{ $args[0] };
        croak 'the lists must have one length' if grep { @{$_} != $length } @args;
        push @args, $length;
    }
    my $out    = _new_out( $out_code, $single );
    $out = $out->new if !ref $out;
    my $detail = "${NS}::Detail"->new;
    my $status = $function->( @args, $out, $detail );
    if ($status) {
        my $fields = Math::RiceMath::Thinfilm::FFI->detail_hash($detail);
        $fields->{code} = $status;
        Math::RiceMath::Thinfilm::Error->from_detail($fields);
    }
    return _result( $out_code, $out );
}

sub _install {
    my ( $name, $names, $codes, $out, $single ) = @_;
    my $public = $single ? "${name}_f32" : $name;
    my @in     = split m{}xms, $codes;
    my @named  = split q{ }, $names;
    my $count  = @named;
    my $function;
    my $sub = sub {
        croak "$public takes $count arguments ($names)" if @_ != $count;
        $function //= Math::RiceMath::Thinfilm::FFI->function( "rm_thinfilm_$public",
            _signature( \@in, $out, $single ) );
        return _call( $function, \@in, $out, $single, @_ );
    };
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table install
    *{$public} = $sub;
    push @EXPORT_OK, $public;
    return;
}

for my $row (@TABLE) {
    _install( @{$row}, $_ ) for 0, 1;
}

1;

__END__

=head1 NAME

Math::RiceMath::Thinfilm - Thin-film optics through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Thinfilm qw(brewster_angle film_reflectance);

    my $angle = brewster_angle( 1.0, 1.5 );
    my $r = film_reflectance( 'p', 1.0, { index => 1.38, thickness => 100 }, 1.52, 550, 0.2 );

=head1 DESCRIPTION

Perl bindings to the RiceMath thin-film optics C library with FFI::Platypus 2.x.
Each function has an f64 form and an f32 form with the suffix C<_f32>. Both
return the same bits as the Rust core in the same precision.

A complex number is a number, an array reference C<[re, im]> or a hash reference
C<{re =E<gt> ..., im =E<gt> ...}>. A complex result is a hash reference with the keys C<re> and
C<im>. A layer is C<{ index =E<gt> complex, thickness =E<gt> number }>. A polarization is
C<s>, C<p>, 0 or 1. Three-number arguments (XYZ, Lab, white) are array references.
Results of two or three numbers are array references.

The library path is C<RICEMATH_THINFILM_LIB>, else the release build under the
repository root. The module loads without the library; the first call needs it.

=head1 FUNCTIONS

Each function is listed with its f32 twin. Arguments follow the Rust core.

=over 4

=item B<brewster_angle>(incident, transmitted), B<brewster_angle_f32>

The Brewster angle in radians.

=item B<critical_angle>(incident, transmitted), B<critical_angle_f32>

The critical angle in radians.

=item B<refraction_angle>(incident, transmitted, angle), B<refraction_angle_f32>

The refraction angle in radians.

=item B<tir_phase_shifts>(incident, transmitted, angle), B<tir_phase_shifts_f32>

The two phase shifts of total internal reflection, as an array reference.

=item B<tir_phase_difference>(incident, transmitted, angle), B<tir_phase_difference_f32>

The phase difference of total internal reflection.

=item B<penetration_depth>(incident, transmitted, angle, wavelength), B<penetration_depth_f32>

The evanescent penetration depth.

=item B<tristimulus>(spectrum, x_weights, y_weights, z_weights), B<tristimulus_f32>

The XYZ values of a spectrum, as an array reference. The four lists have one length.

=item B<chromaticity>(xyz), B<chromaticity_f32>

The chromaticity coordinates x and y.

=item B<cielab>(xyz, white), B<cielab_f32>

The CIELAB values.

=item B<xyz_from_cielab>(lab, white), B<xyz_from_cielab_f32>

The XYZ values of CIELAB values.

=item B<cielch>(lab), B<cielch_f32>

The CIELCH values of CIELAB values.

=item B<delta_e76>(lab1, lab2), B<delta_e76_f32>

The CIE 1976 colour difference.

=item B<delta_e2000>(lab1, lab2), B<delta_e2000_f32>

The CIEDE2000 colour difference.

=item B<normal_index>(index, tangential_index), B<normal_index_f32>

The normal component of a complex index, as a complex hash reference.

=item B<fresnel_reflection>(polarization, incident, transmitted, tangential_index), B<fresnel_reflection_f32>

The complex Fresnel reflection coefficient.

=item B<fresnel_transmission>(polarization, incident, transmitted, tangential_index), B<fresnel_transmission_f32>

The complex Fresnel transmission coefficient.

=item B<interface_reflectance>(polarization, incident, transmitted, tangential_index), B<interface_reflectance_f32>

The reflectance of an interface.

=item B<interface_transmittance>(polarization, incident, transmitted, tangential_index), B<interface_transmittance_f32>

The transmittance of an interface.

=item B<rough_reflection>(polarization, incident, transmitted, tangential_index, wavelength, roughness), B<rough_reflection_f32>

The complex reflection coefficient of a rough interface.

=item B<debye_waller_reflection>(polarization, incident, transmitted, tangential_index, wavelength, roughness), B<debye_waller_reflection_f32>

The complex reflection coefficient with the Debye-Waller factor.

=item B<rough_transmission>(polarization, incident, transmitted, tangential_index, wavelength, roughness), B<rough_transmission_f32>

The complex transmission coefficient of a rough interface.

=item B<rough_interface_reflectance>(polarization, incident, transmitted, tangential_index, wavelength, roughness), B<rough_interface_reflectance_f32>

The reflectance of a rough interface.

=item B<film_reflection>(polarization, ambient, film, substrate, wavelength, angle), B<film_reflection_f32>

The complex reflection coefficient of a film.

=item B<film_transmission>(polarization, ambient, film, substrate, wavelength, angle), B<film_transmission_f32>

The complex transmission coefficient of a film.

=item B<film_reflectance>(polarization, ambient, film, substrate, wavelength, angle), B<film_reflectance_f32>

The reflectance of a film.

=item B<film_transmittance>(polarization, ambient, film, substrate, wavelength, angle), B<film_transmittance_f32>

The transmittance of a film.

=item B<film_phase_thickness>(ambient, film, wavelength, angle), B<film_phase_thickness_f32>

The complex phase thickness of a film.

=item B<film_extremum_wavelength>(ambient, film_index, thickness, angle, order), B<film_extremum_wavelength_f32>

The wavelength of a reflectance extremum of the given order.

=item B<film_thickness_from_fringes>(ambient, film_index, angle, wavelength_1, wavelength_2), B<film_thickness_from_fringes_f32>

The film thickness from two adjacent fringe wavelengths.

=back

=head1 ERRORS

A call with a non-zero C status throws an object of
L<Math::RiceMath::Thinfilm::Error> or of its subclass for the kind
(C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic>, C<UnknownError>). It
holds the fields of the C error detail. A missing library throws
C<Math::RiceMath::Thinfilm::Error::LibraryNotFound>. A call with the wrong
number of arguments dies with a plain message.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
