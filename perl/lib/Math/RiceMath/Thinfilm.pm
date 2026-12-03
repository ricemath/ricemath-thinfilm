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
# Result codes: D number, C complex, 2 and 3 lists of numbers. The C name is rm_thinfilm_<name>.
# Row: argument names, argument codes, result code, then the function names.
my $IT = 'incident transmitted';
my $PI = "polarization $IT tangential_index";
my $PR = "$PI wavelength roughness";
my $PF = 'polarization ambient film substrate wavelength angle';
my @TABLE = (
    [ $IT, 'dd', 'D', qw(brewster_angle critical_angle) ],
    [ "$IT angle", 'ddd', 'D', qw(refraction_angle tir_phase_difference) ],
    [ "$IT angle", 'ddd', '2', 'tir_phase_shifts' ],
    [ "$IT angle wavelength", 'dddd', 'D', 'penetration_depth' ],
    [ 'spectrum x_weights y_weights z_weights', 'aaaa', '3', 'tristimulus' ],
    [ 'xyz', 'v', '2', 'chromaticity' ],
    [ 'xyz_or_lab white', 'vv', '3', qw(cielab xyz_from_cielab) ],
    [ 'lab', 'v', '3', 'cielch' ],
    [ 'lab1 lab2', 'vv', 'D', qw(delta_e76 delta_e2000) ],
    [ 'index tangential_index', 'cd', 'C', 'normal_index' ],
    [ $PI, 'pccd', 'C', qw(fresnel_reflection fresnel_transmission) ],
    [ $PI, 'pccd', 'D', qw(interface_reflectance interface_transmittance) ],
    [ $PR, 'pccddd', 'C', qw(rough_reflection debye_waller_reflection rough_transmission) ],
    [ $PR, 'pccddd', 'D', 'rough_interface_reflectance' ],
    [ $PF, 'pdlcdd', 'C', qw(film_reflection film_transmission) ],
    [ $PF, 'pdlcdd', 'D', qw(film_reflectance film_transmittance) ],
    [ 'ambient film wavelength angle', 'dldd', 'C', 'film_phase_thickness' ],
    [ 'ambient film_index thickness angle order', 'ddddd', 'D', 'film_extremum_wavelength' ],
    [ 'ambient film_index angle wavelength_1 wavelength_2', 'ddddd', 'D', 'film_thickness_from_fringes' ],
);

# The FFI::Platypus type of one code, for f64 or f32.
sub _type {
    my ( $code, $single ) = @_;
    my ( $scalar, $suffix ) = $single ? ( 'float', '32' ) : ( 'double', q{} );
    my %type = (
        d => $scalar, p => 'sint32', D => "$scalar*", a => "${scalar}[]", v => "${scalar}[3]",
        c => "record(${NS}::Complex$suffix)", l => "record(${NS}::Layer$suffix)",
        '2' => "${scalar}[2]", '3' => "${scalar}[3]",
    );
    return $code eq 'C' ? $type{c} : $type{$code};
}

sub _parts {
    my ($value) = @_;
    return ref $value eq 'HASH' ? @{$value}{qw(re im)} : ref $value ? @{$value}[ 0, 1 ] : ( $value, 0 );
}

sub _convert {
    my ( $code, $value, $suffix ) = @_;
    return "${NS}::Complex$suffix"->new( re => ( _parts($value) )[0], im => ( _parts($value) )[1] ) if $code eq 'c';
    if ( $code eq 'l' ) {
        my @index = _parts( $value->{index} );
        return "${NS}::Layer$suffix"->new( re => $index[0], im => $index[1], thickness => $value->{thickness} );
    }
    return [ @{$value} ] if $code eq 'v' || $code eq 'a';
    return $value =~ m{\A[sS]\z}xms ? 0 : $value =~ m{\A[pP]\z}xms ? 1 : $value if $code eq 'p';
    return $value;
}

sub _call {
    my ( $function, $in, $out_code, $suffix, @values ) = @_;
    my @args = map { _convert( $in->[$_], $values[$_], $suffix ) } 0 .. $#{$in};
    if ( $in->[0] eq 'a' ) {
        my $length = @{ $args[0] };
        croak 'the lists must have one length' if grep { @{$_} != $length } @args;
        push @args, $length;
    }
    my $slot;
    my $out = $out_code eq 'D' ? \$slot : $out_code eq 'C' ? "${NS}::Complex$suffix"->new : [ (0) x $out_code ];
    my $detail = "${NS}::Detail"->new;
    my $status = $function->( @args, $out, $detail );
    if ($status) {
        my $fields = Math::RiceMath::Thinfilm::FFI->detail_hash($detail);
        Math::RiceMath::Thinfilm::Error->from_detail( { %{$fields}, code => $status } );
    }
    return { re => $out->re, im => $out->im } if $out_code eq 'C';
    return $out_code eq 'D' ? $slot : $out;
}

sub _install {
    my ( $names, $codes, $out, $name, $single ) = @_;
    my $public = $single ? "${name}_f32" : $name;
    my @in     = split m{}xms, $codes;
    my $count  = () = split q{ }, $names;
    my $function;
    my $sub = sub {
        croak "$public takes $count arguments ($names)" if @_ != $count;
        $function //= Math::RiceMath::Thinfilm::FFI->function(
            "rm_thinfilm_$public",
            [ ( map { _type( $_, $single ) } @in ), ( $in[0] eq 'a' ? 'size_t' : () ), _type( $out, $single ), "record(${NS}::Detail)" ]
        );
        return _call( $function, \@in, $out, $single ? '32' : q{}, @_ );
    };
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table install
    *{$public} = $sub;
    push @EXPORT_OK, $public;
    return;
}

for my $row (@TABLE) {
    my ( $names, $codes, $out, @functions ) = @{$row};
    for my $name (@functions) {
        _install( $names, $codes, $out, $name, $_ ) for 0, 1;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Thinfilm - Thin-film optics through the RiceMath C library

=head1 DESCRIPTION

Perl bindings to the RiceMath thin-film optics C library with FFI::Platypus 2.x.
Each function has an f64 form and an f32 form with the suffix C<_f32>; both
return the same bits as the Rust core in the same precision. Arguments follow the Rust core.
A complex number is a number, C<[re, im]> or C<{re =E<gt> ..., im =E<gt> ...}>; a complex result is
a hash reference. A layer is C<{ index =E<gt> complex, thickness =E<gt> number }>. A polarization is
C<s>, C<p>, 0 or 1. XYZ, Lab and white are array references, as are results of two or three numbers.
The library path is C<RICEMATH_THINFILM_LIB>, else the release build under the
repository root; the first call needs it.

=head1 FUNCTIONS

=over 4

=item B<brewster_angle>(incident, transmitted), B<brewster_angle_f32> - The Brewster angle.

=item B<critical_angle>(incident, transmitted), B<critical_angle_f32> - The critical angle.

=item B<refraction_angle>(incident, transmitted, angle), B<refraction_angle_f32> - The refraction angle.

=item B<tir_phase_shifts>(incident, transmitted, angle), B<tir_phase_shifts_f32> - The two phase shifts of total internal reflection.

=item B<tir_phase_difference>(incident, transmitted, angle), B<tir_phase_difference_f32> - Their difference.

=item B<penetration_depth>(incident, transmitted, angle, wavelength), B<penetration_depth_f32> - The evanescent penetration depth.

=item B<tristimulus>(spectrum, x_weights, y_weights, z_weights), B<tristimulus_f32> - The XYZ values of a spectrum.

=item B<chromaticity>(xyz), B<chromaticity_f32> - The chromaticity x and y.

=item B<cielab>(xyz, white), B<cielab_f32> - The CIELAB values.

=item B<xyz_from_cielab>(lab, white), B<xyz_from_cielab_f32> - The XYZ values of CIELAB values.

=item B<cielch>(lab), B<cielch_f32> - The CIELCH values.

=item B<delta_e76>(lab1, lab2), B<delta_e76_f32> - The CIE 1976 colour difference.

=item B<delta_e2000>(lab1, lab2), B<delta_e2000_f32> - The CIEDE2000 colour difference.

=item B<normal_index>(index, tangential_index), B<normal_index_f32> - The normal component of a complex index.

=item B<fresnel_reflection>(polarization, incident, transmitted, tangential_index), B<fresnel_reflection_f32> - The complex Fresnel reflection.

=item B<fresnel_transmission>(polarization, incident, transmitted, tangential_index), B<fresnel_transmission_f32> - The complex Fresnel transmission.

=item B<interface_reflectance>(polarization, incident, transmitted, tangential_index), B<interface_reflectance_f32> - The reflectance of an interface.

=item B<interface_transmittance>(polarization, incident, transmitted, tangential_index), B<interface_transmittance_f32> - The transmittance of an interface.

=item B<rough_reflection>(polarization, incident, transmitted, tangential_index, wavelength, roughness), B<rough_reflection_f32> - The complex reflection of a rough interface.

=item B<debye_waller_reflection>(polarization, incident, transmitted, tangential_index, wavelength, roughness), B<debye_waller_reflection_f32> - The same with the Debye-Waller factor.

=item B<rough_transmission>(polarization, incident, transmitted, tangential_index, wavelength, roughness), B<rough_transmission_f32> - The complex transmission of a rough interface.

=item B<rough_interface_reflectance>(polarization, incident, transmitted, tangential_index, wavelength, roughness), B<rough_interface_reflectance_f32> - The reflectance of a rough interface.

=item B<film_reflection>(polarization, ambient, film, substrate, wavelength, angle), B<film_reflection_f32> - The complex reflection of a film.

=item B<film_transmission>(polarization, ambient, film, substrate, wavelength, angle), B<film_transmission_f32> - The complex transmission of a film.

=item B<film_reflectance>(polarization, ambient, film, substrate, wavelength, angle), B<film_reflectance_f32> - The reflectance of a film.

=item B<film_transmittance>(polarization, ambient, film, substrate, wavelength, angle), B<film_transmittance_f32> - The transmittance of a film.

=item B<film_phase_thickness>(ambient, film, wavelength, angle), B<film_phase_thickness_f32> - The complex phase thickness.

=item B<film_extremum_wavelength>(ambient, film_index, thickness, angle, order), B<film_extremum_wavelength_f32> - The wavelength of an extremum.

=item B<film_thickness_from_fringes>(ambient, film_index, angle, wavelength_1, wavelength_2), B<film_thickness_from_fringes_f32> - The thickness from two fringes.

=back

=head1 ERRORS

A non-zero C status throws L<Math::RiceMath::Thinfilm::Error> or its subclass for the kind
(C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic>, C<UnknownError>) with the fields of the
C error detail. A missing library throws C<Math::RiceMath::Thinfilm::Error::LibraryNotFound>.
A wrong number of arguments dies with a plain message.

=head1 LICENSE

MIT OR Apache-2.0, Kevin J. Rice.

=cut
