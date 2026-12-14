package Math::RiceMath::Thinfilm;

use strict;
use warnings;

use Carp                  qw(croak);
use Exporter              qw(import);
use File::Basename        qw(dirname);
use File::Spec            ();
use FFI::Platypus::Buffer qw(scalar_to_buffer);

use Math::RiceMath::Thinfilm::Error ();
use Math::RiceMath::Thinfilm::FFI   ();

our $VERSION = 'v0.1.1';
our ( @EXPORT_OK, %CODES );

my $NS = 'Math::RiceMath::Thinfilm::FFI';

# Argument codes: d number, p polarization, c complex, l layer, v three numbers, a number list,
# L layer list (C pointer and length), u count (uint32), z index (size_t).
# Result codes: D number, C complex, 2 and 3 lists of numbers, N one number for each layer.
# The C name is rm_thinfilm_<name>.
# Row: argument names, argument codes, result code, then the function names.
my $IT    = 'incident transmitted';
my $PI    = "polarization $IT tangential_index";
my $PR    = "$PI wavelength roughness";
my $PF    = 'polarization ambient film substrate wavelength angle';
my $PL    = 'polarization ambient layers substrate wavelength angle';
my @TABLE = (
    [ $IT,                    'dd',   'D', qw(brewster_angle critical_angle) ],
    [ "$IT angle",            'ddd',  'D', qw(refraction_angle tir_phase_difference) ],
    [ "$IT angle",            'ddd',  '2', 'tir_phase_shifts' ],
    [ "$IT angle wavelength", 'dddd', 'D', 'penetration_depth' ],
    [ 'spectrum x_weights y_weights z_weights', 'aaaa', '3', 'tristimulus' ],
    [ 'xyz',                                    'v',    '2', 'chromaticity' ],
    [ 'xyz white',                              'vv',   '3', 'cielab' ],
    [ 'lab white',                              'vv',   '3', 'xyz_from_cielab' ],
    [ 'lab',                                    'v',    '3', 'cielch' ],
    [ 'lab1 lab2',                              'vv',   'D', qw(delta_e76 delta_e2000) ],
    [ 'index tangential_index',                 'cd',   'C', 'normal_index' ],
    [ $PI, 'pccd',   'C', qw(fresnel_reflection fresnel_transmission) ],
    [ $PI, 'pccd',   'D', qw(interface_reflectance interface_transmittance) ],
    [ $PR, 'pccddd', 'C', qw(rough_reflection debye_waller_reflection rough_transmission) ],
    [ $PR, 'pccddd', 'D', 'rough_interface_reflectance' ],
    [ $PF, 'pdlcdd', 'C', qw(film_reflection film_transmission) ],
    [ $PF, 'pdlcdd', 'D', qw(film_reflectance film_transmittance) ],
    [ 'ambient film wavelength angle',            'dldd',  'C', 'film_phase_thickness' ],
    [ 'ambient film_index thickness angle order', 'ddddd', 'D', 'film_extremum_wavelength' ],
    [   'ambient film_index angle wavelength_1 wavelength_2',
        'ddddd', 'D', 'film_thickness_from_fringes'
    ],
    [ 'layer tangential_index wavelength', 'ldd', 'D', 'internal_transmittance' ],
    [   'front_reflectance front_transmittance front_reflectance_back '
            . 'front_transmittance_back back_reflectance internal',
        'dddddd',
        'D',
        'cascade_reflectance'
    ],
    [   'front_transmittance front_reflectance_back back_reflectance back_transmittance internal',
        'ddddd', 'D', 'cascade_transmittance'
    ],
    [   'polarization ambient slab exit wavelength angle',
        'pdlddd', 'D', qw(slab_reflectance slab_transmittance)
    ],
    [   'polarization ambient layers exit wavelength angle',
        'pdLddd',
        'D',
        qw(incoherent_stack_reflectance incoherent_stack_transmittance incoherent_stack_absorptance)
    ],
    [ 'index wavelength tangential_index',        'ddd',   'D', 'quarter_wave_thickness' ],
    [ 'high low pairs ambient substrate',         'ddudd', 'D', 'bragg_reflectance' ],
    [ 'ambient substrate',                        'dd',    'D', 'ideal_ar_index' ],
    [ 'ambient film substrate',                   'ddd',   'D', 'quarter_wave_ar_reflectance' ],
    [ 'ambient outer inner substrate wavelength', 'ddddd', '2', 'v_coat_thicknesses' ],
    [ 'high low',                                 'dd',    'D', 'bragg_bandwidth' ],
    [ $PL,         'pdLcdd',  'C', qw(stack_reflection stack_transmission) ],
    [ $PL,         'pdLcdd',  'D', qw(stack_reflectance stack_transmittance stack_absorptance) ],
    [ "$PL layer", 'pdLcddz', 'D', 'stack_layer_absorptance' ],
    [ $PL,         'pdLcdd',  'N', 'stack_layer_absorptances' ],
    [ "$PL layer depth",       'pdLcddzd', 'D', qw(stack_flux_at stack_absorption_density) ],
    [ 'r_p r_s',               'cc',       '2', 'ellipsometric_angles' ],
    [ 'r_p r_s ambient angle', 'ccdd',     'C', 'pseudo_dielectric' ],
    [ 'ambient layers substrate wavelength angle', 'dLcdd', '2', 'stack_ellipsometric_angles' ],
    [ 'psi delta',                                 'dd',    'C', 'rho_from_angles' ],
    [ 'psi delta',                                 'dd',    '3', 'ellipsometric_nsc' ],
    [ 'psi delta ambient angle',                   'dddd',  'C', 'pseudo_dielectric_from_angles' ],
);

# Discovery is separate from loading so an installed dist needs no native library at import.
sub platform_libraries {
    my ($platform) = @_;
    return qw(ricemath_thinfilm_capi.dll libricemath_thinfilm_capi.dll) if $platform eq 'MSWin32';
    return 'libricemath_thinfilm_capi.dylib'                            if $platform eq 'darwin';
    return 'libricemath_thinfilm_capi.so';
}

sub alien_libraries {
    my @libraries = eval {
        require Alien::RiceMath;
        Alien::RiceMath->dynamic_libs;
    };
    return @libraries;
}

sub check_libraries {
    my @libraries = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_thinfilm_capi' );
    };
    return @libraries;
}

sub library_directories {
    my ($platform)  = @_;
    my @variables   = $platform eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    my $separator   = $platform eq 'MSWin32' ? qr/;/xms : qr/:/xms;
    my @directories = map { split $separator, $ENV{$_} // q{} } @variables;
    return ( ( grep {length} @directories ), qw(/usr/local/lib /usr/lib /opt/homebrew/lib) );
}

sub repository_directory {
    return File::Spec->catdir( dirname(__FILE__), ('..') x 4, 'target', 'release' );
}

sub library_missing {
    my ($given) = @_;
    return Math::RiceMath::Thinfilm::Error::LibraryNotFound->throw(
        message => 'C library not found: RICEMATH_THINFILM_LIB='
            . ( $given // q{(unset)} ) . '; '
            . join( q{, }, platform_libraries($^O) )
            . '; get a prebuilt C archive from https://github.com/ricemath/ricemath-thinfilm/releases',
        reason => 'library not found',
        field  => q{},
    );
}

sub first_library {
    my @candidates = @_;
    return ( grep { defined && !ref && -f } @candidates )[0];
}

sub scan_libraries {
    my ( $names, @directories ) = @_;
    for my $directory (@directories) {
        next if ref $directory;
        my $found = first_library( map { File::Spec->catfile( $directory, $_ ) } @{$names} );
        return $found if defined $found;
    }
    return;
}

sub library_path {
    my $given = $ENV{RICEMATH_THINFILM_LIB};
    if ( defined $given && length $given ) {
        return $given if -f $given;
        return library_missing($given);
    }
    my @names = platform_libraries($^O);
    my $found = first_library( alien_libraries() );
    return $found if defined $found;
    $found = scan_libraries( \@names,
        map { ref ? () : File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-Thinfilm) ) }
            @INC );
    return $found if defined $found;
    $found = first_library( check_libraries() );
    return $found if defined $found;
    $found = scan_libraries( \@names, library_directories($^O), repository_directory() );
    return $found if defined $found;
    return library_missing($given);
}

my $KEEP;    # the packed layers stay alive while C reads them

# The FFI::Platypus type of one code, for f64 or f32.
sub _type {
    my ( $code,   $single ) = @_;
    my ( $scalar, $suffix ) = $single ? ( 'float', '32' ) : ( 'double', q{} );
    my %type = (
        d   => $scalar,
        p   => 'sint32',
        D   => "$scalar*",
        a   => "${scalar}[]",
        v   => "${scalar}[3]",
        c   => "record(${NS}::Complex$suffix)*",
        l   => "record(${NS}::Layer$suffix)*",
        '2' => "${scalar}[2]",
        '3' => "${scalar}[3]",
        N   => "${scalar}[64]",                    # the C library takes at most 64 layers
        u   => 'uint32',
        z   => 'size_t',
    );
    return ( 'opaque', 'size_t' ) if $code eq 'L';
    return $code eq 'C' ? $type{c} : $type{$code};
}

# The real and imaginary part of a number, pair or hash.
sub _parts {
    my ($part) = @_;
    return ref $part eq 'HASH' ? @{$part}{qw(re im)} : ref $part ? @{$part}[ 0, 1 ] : ( $part, 0 );
}

# The pointer and length of a packed layer list; $KEEP holds the bytes until the call ends.
sub _layers {
    my ( $list, $suffix ) = @_;
    my $format = $suffix ? 'f3' : 'd3';
    $KEEP = join q{}, map { pack $format, _parts( $_->{index} ), $_->{thickness} } @{$list};
    my ($pointer) = scalar_to_buffer($KEEP);
    return ( $pointer, scalar @{$list} );
}

sub _convert {
    my ( $code, $value, $suffix ) = @_;
    return _layers( $value, $suffix ) if $code eq 'L';
    my @index = _parts( $code eq 'l' ? $value->{index} : $value );
    return "${NS}::Complex$suffix"->new( re => $index[0], im => $index[1] ) if $code eq 'c';
    return "${NS}::Layer$suffix"->new(
        re        => $index[0],
        im        => $index[1],
        thickness => $value->{thickness}
    ) if $code eq 'l';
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
    my $out
        = $out_code eq 'D' ? \$slot
        : $out_code eq 'C' ? "${NS}::Complex$suffix"->new
        : $out_code eq 'N' ? [ (0) x 64 ]
        :                    [ (0) x $out_code ];
    my $detail = "${NS}::Detail"->new;
    my $status = $function->( @args, $out, $detail );
    if ($status) {
        my $fields = Math::RiceMath::Thinfilm::FFI->detail_hash($detail);
        Math::RiceMath::Thinfilm::Error->from_detail( { %{$fields}, code => $status } );
    }
    return { re => $out->re, im => $out->im } if $out_code eq 'C';
    if ( $out_code eq 'N' ) {
        my ($position) = grep { $in->[$_] eq 'L' } 0 .. $#{$in};
        return [ @{$out}[ 0 .. @{ $values[$position] } - 1 ] ];
    }
    return $out_code eq 'D' ? $slot : $out;
}

sub _install {
    my ( $names, $codes, $out, $name, $single ) = @_;
    my $public         = $single ? "${name}_f32" : $name;
    my @in             = split m{}xms,   $codes;
    my @argument_names = split /\s+/xms, $names;
    my $count          = scalar @argument_names;
    my $function;
    my $sub = sub {
        croak "$public takes $count arguments ($names)" if @_ != $count;
        my @types = ( ( map { _type( $_, $single ) } @in ), ( $in[0] eq 'a' ? 'size_t' : () ) );
        $function //= Math::RiceMath::Thinfilm::FFI->function( "rm_thinfilm_$public",
            [ @types, _type( $out, $single ), "record(${NS}::Detail)*" ] );
        return _call( $function, \@in, $out, $single ? '32' : q{}, @_ );
    };
    {
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbols
        *{$public} = $sub;
    }
    push @EXPORT_OK, $public;
    $CODES{$public} = $codes;    # read by the tests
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

Math::RiceMath::Thinfilm - Thin-film optics, colour and ellipsometry calculations from a verified Rust core

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Thinfilm qw(film_reflectance brewster_angle quarter_wave_thickness);

    # Lengths are nanometres. Angles are radians.
    my $film = { index => 1.38, thickness => 100 };
    printf "film S: %.6f\n",      film_reflectance( 's', 1, $film, 1.52, 550, 0 );
    printf "Brewster: %.6f rad\n", brewster_angle( 1, 1.5 );
    printf "quarter wave: %.6f nm\n", quarter_wave_thickness( 1.5, 550, 0 );

This program prints C<film S: 0.012602>, C<Brewster: 0.982794 rad>
and C<quarter wave: 91.666667 nm>.

=head1 DESCRIPTION

This module calculates thin-film optics. It covers boundaries (Fresnel), single films,
multilayer stacks, thick layers, quarter-wave designs, colour and ellipsometry.
It calls the verified Rust core through the C<ricemath-thinfilm-capi> C shared library
with L<FFI::Platypus>. Get prebuilt binaries from
L<https://github.com/ricemath/ricemath-thinfilm/releases>,
or set C<RICEMATH_THINFILM_LIB> to the library file.

Each function has an f64 form and an f32 form with the suffix C<_f32>. Arguments follow the Rust core.
A complex number is a number, C<[re, im]> or C<{re =E<gt> ..., im =E<gt> ...}>; a complex result is
a hash reference. A layer is C<{ index =E<gt> complex, thickness =E<gt> number }>. A polarization is
C<s>, C<p>, 0 or 1. Triples and lists are array references.
Set C<RICEMATH_THINFILM_LIB> to the C library file to select it explicitly.
A missing explicit path throws C<LibraryNotFound>.
Otherwise the search checks optional Alien::RiceMath, installed share directories,
optional FFI::CheckLib, system library paths, and the repository release build, in that order.
Linux uses C<.so>, macOS uses C<.dylib>, and Windows uses C<.dll>.
Get prebuilt C archives from L<https://github.com/ricemath/ricemath-thinfilm/releases>.
Alien::RiceMath and FFI::CheckLib are optional. They are not required dependencies.

=head1 INSTALLATION

First install the prebuilt C<ricemath-thinfilm-capi> shared library from
L<https://github.com/ricemath/ricemath-thinfilm/releases>.
Alternatively set C<RICEMATH_THINFILM_LIB> to the path of the library file.
Then run this command:

    cpanm Math::RiceMath::Thinfilm

The module needs Perl 5.20 or later and L<FFI::Platypus> 2.00 or later.

=head1 EXPORTS

The module exports nothing by default. Name each function that you need in the C<use> line.
Every public function is in C<@EXPORT_OK>:

    use Math::RiceMath::Thinfilm qw(film_reflectance film_reflectance_f32);

Each function has an f64 form and an f32 form with the suffix C<_f32>.

=head1 FUNCTIONS

All lengths are in nanometres. All angles are in radians. Indices and power fractions have no unit.
Each function takes exactly the number of arguments shown, or it croaks.
A call dies with an error object when the core rejects the arguments
(see L</ERRORS>). An invalid domain throws C<InvalidInput>.
A valid input with no finite answer throws C<NoValue>.
A complex input is a number, C<[re, im]> or C<{ re =E<gt> ..., im =E<gt> ... }>.
A layer is C<{ index =E<gt> complex, thickness =E<gt> number }>.
A polarization is C<s>, C<p>, 0 or 1.

The groups are:

=over 4

=item angles: B<brewster_angle> B<critical_angle> (incident, transmitted); B<refraction_angle> B<tir_phase_shifts> B<tir_phase_difference> (incident, transmitted, angle); B<penetration_depth> (incident, transmitted, angle, wavelength)

=item color: B<tristimulus> (spectrum, x_weights, y_weights, z_weights); B<chromaticity> B<cielch> (one triple); B<cielab> B<xyz_from_cielab> (triple, white); B<delta_e76> B<delta_e2000> (lab1, lab2)

=item interface: B<normal_index> (index, tangential_index); B<fresnel_reflection> B<fresnel_transmission> B<interface_reflectance> B<interface_transmittance> (polarization, incident, transmitted, tangential_index); B<rough_reflection> B<debye_waller_reflection> B<rough_transmission> B<rough_interface_reflectance> (the same, wavelength, roughness)

=item film: B<film_reflection> B<film_transmission> B<film_reflectance> B<film_transmittance> (polarization, ambient, film, substrate, wavelength, angle); B<film_phase_thickness> (ambient, film, wavelength, angle); B<film_extremum_wavelength> (ambient, film_index, thickness, angle, order); B<film_thickness_from_fringes> (ambient, film_index, angle, wavelength_1, wavelength_2)

=item incoherent: B<internal_transmittance> (layer, tangential_index, wavelength); B<cascade_reflectance> (front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal); B<cascade_transmittance> (front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal); B<slab_reflectance> B<slab_transmittance> (polarization, ambient, slab, exit, wavelength, angle); B<incoherent_stack_reflectance> B<incoherent_stack_transmittance> B<incoherent_stack_absorptance> (polarization, ambient, layers, exit, wavelength, angle)

=item quarterwave: B<quarter_wave_thickness> (index, wavelength, tangential_index); B<bragg_reflectance> (high, low, pairs, ambient, substrate); B<ideal_ar_index> (ambient, substrate); B<quarter_wave_ar_reflectance> (ambient, film, substrate); B<v_coat_thicknesses> (ambient, outer, inner, substrate, wavelength; a pair); B<bragg_bandwidth> (high, low)

=item stack: B<stack_reflection> B<stack_transmission> B<stack_reflectance> B<stack_transmittance> B<stack_absorptance> B<stack_layer_absorptances> (polarization, ambient, layers, substrate, wavelength, angle); B<stack_layer_absorptance> (the same, layer); B<stack_flux_at> B<stack_absorption_density> (the same, layer, depth). C<layers> is an array reference of layers. C<stack_layer_absorptances> has no C<out> argument: it returns an array reference with one number for each layer

=item ellipsometry: B<ellipsometric_angles> (r_p, r_s; psi and delta); B<pseudo_dielectric> (r_p, r_s, ambient, angle); B<stack_ellipsometric_angles> (ambient, layers, substrate, wavelength, angle); B<rho_from_angles> (psi, delta); B<ellipsometric_nsc> (psi, delta); B<pseudo_dielectric_from_angles> (psi, delta, ambient, angle)

=back

Each name also exists with the suffix C<_f32>.

=head2 brewster_angle

Gives the angle at which light of the p polarization is not reflected.

    my $angle = brewster_angle( $incident, $transmitted );

Inputs are the two refractive indices. Returns a number (radians).
Throws C<InvalidInput> or C<NoValue>. Example: C<brewster_angle( 1, 1.5 )> gives 0.982794.

=head2 critical_angle

Gives the smallest angle of total internal reflection.

    my $angle = critical_angle( $incident, $transmitted );

Returns a number (radians). It throws C<NoValue> when light goes from a thin medium into a dense one:
C<critical_angle( 1, 1.5 )> throws C<NoValue> with the reason C<no total internal reflection>.

=head2 refraction_angle

Gives the angle of the refracted ray (Snell's law).

    my $angle = refraction_angle( $incident, $transmitted, $angle );

Returns a number (radians). Throws C<InvalidInput> or C<NoValue>.

=head2 tir_phase_shifts

Gives the s and p phase shifts of total internal reflection.

    my ( $s, $p ) = @{ tir_phase_shifts( $incident, $transmitted, $angle ) };

Returns an array reference of two numbers. Throws C<InvalidInput> or C<NoValue>.

=head2 tir_phase_difference

Gives the phase difference between the p and s polarizations in total internal reflection.

    my $difference = tir_phase_difference( $incident, $transmitted, $angle );

Returns a number. Throws C<InvalidInput> or C<NoValue>.

=head2 penetration_depth

Gives the depth that the evanescent wave reaches in total internal reflection.

    my $depth = penetration_depth( $incident, $transmitted, $angle, $wavelength );

Returns a number (nanometres). Throws C<InvalidInput> or C<NoValue>.

=head2 tristimulus

Integrates a spectrum with three weight lists to give the tristimulus values.

    my ( $x, $y, $z ) = @{ tristimulus( \@spectrum, \@x_weights, \@y_weights, \@z_weights ) };

The four lists must have one length, or the call croaks. Returns an array reference of three numbers.

=head2 chromaticity

Gives the chromaticity coordinates of an XYZ triple.

    my ( $x, $y ) = @{ chromaticity( [ 20, 30, 50 ] ) };

Returns an array reference of two numbers. The example gives 0.2 and 0.3.

=head2 cielab

Converts an XYZ triple to CIELAB for a white point.

    my ( $l, $a, $b ) = @{ cielab( \@xyz, \@white ) };

Returns an array reference of three numbers. Throws C<InvalidInput> or C<NoValue>.

=head2 xyz_from_cielab

Converts a CIELAB triple back to XYZ for a white point.

    my ( $x, $y, $z ) = @{ xyz_from_cielab( \@lab, \@white ) };

Returns an array reference of three numbers.

=head2 cielch

Converts a CIELAB triple to lightness, chroma and hue.

    my ( $l, $c, $h ) = @{ cielch( \@lab ) };

Returns an array reference of three numbers.

=head2 delta_e76

Gives the CIE 1976 colour difference of two CIELAB triples.

    my $delta = delta_e76( \@lab1, \@lab2 );

Returns a number.

=head2 delta_e2000

Gives the CIEDE2000 colour difference of two CIELAB triples.

    my $delta = delta_e2000( \@lab1, \@lab2 );

Returns a number.

=head2 normal_index

Gives the index of a medium for the normal direction of the light.

    my $n = normal_index( [ 1.5, 0 ], 0 );

Inputs are a complex index and the tangential index. Returns a hash reference with C<re> and C<im>.

=head2 fresnel_reflection

Gives the complex Fresnel reflection coefficient of one boundary.

    my $r = fresnel_reflection( $polarization, $incident, $transmitted, $tangential_index );

Returns a hash reference with C<re> and C<im>. Throws C<InvalidInput> or C<NoValue>.

=head2 fresnel_transmission

Gives the complex Fresnel transmission coefficient of one boundary.

    my $t = fresnel_transmission( $polarization, $incident, $transmitted, $tangential_index );

Returns a hash reference with C<re> and C<im>.

=head2 interface_reflectance

Gives the power fraction that one boundary reflects.

    my $R = interface_reflectance( $polarization, $incident, $transmitted, $tangential_index );

Returns a number.

=head2 interface_transmittance

Gives the power fraction that one boundary transmits.

    my $T = interface_transmittance( $polarization, $incident, $transmitted, $tangential_index );

Returns a number.

=head2 rough_reflection

Gives the complex reflection coefficient of a rough boundary.

    my $r = rough_reflection( $pol, $incident, $transmitted, $tangential_index, $wavelength, $roughness );

Returns a hash reference with C<re> and C<im>.

=head2 debye_waller_reflection

Gives the complex reflection coefficient of a rough boundary with the Debye-Waller factor.

    my $r = debye_waller_reflection( $pol, $incident, $transmitted, $tangential_index, $wavelength, $roughness );

Returns a hash reference with C<re> and C<im>.

=head2 rough_transmission

Gives the complex transmission coefficient of a rough boundary.

    my $t = rough_transmission( $pol, $incident, $transmitted, $tangential_index, $wavelength, $roughness );

Returns a hash reference with C<re> and C<im>.

=head2 rough_interface_reflectance

Gives the power fraction that a rough boundary reflects.

    my $R = rough_interface_reflectance( $pol, $incident, $transmitted, $tangential_index, $wavelength, $roughness );

Returns a number.

=head2 film_reflection

Gives the complex reflection coefficient of one film on a substrate.

    my $r = film_reflection( $polarization, $ambient, $film, $substrate, $wavelength, $angle );

The film is a layer hash reference. Returns a hash reference with C<re> and C<im>.

=head2 film_transmission

Gives the complex transmission coefficient of one film on a substrate.

    my $t = film_transmission( $polarization, $ambient, $film, $substrate, $wavelength, $angle );

Returns a hash reference with C<re> and C<im>.

=head2 film_reflectance

Gives the power fraction that one film on a substrate reflects.

    my $film = { index => 1.38, thickness => 100 };
    my $R = film_reflectance( 's', 1, $film, 1.52, 550, 0 );

Returns a number. The example gives 0.012602.

=head2 film_transmittance

Gives the power fraction that one film on a substrate transmits.

    my $T = film_transmittance( $polarization, $ambient, $film, $substrate, $wavelength, $angle );

Returns a number.

=head2 film_phase_thickness

Gives the complex phase thickness of a film.

    my $phase = film_phase_thickness( $ambient, $film, $wavelength, $angle );

Returns a hash reference with C<re> and C<im>.

=head2 film_extremum_wavelength

Gives the wavelength of an extremum of the film reflectance for an order.

    my $wavelength = film_extremum_wavelength( $ambient, $film_index, $thickness, $angle, $order );

Returns a number (nanometres).

=head2 film_thickness_from_fringes

Gives the film thickness from the wavelengths of two neighbouring fringes.

    my $thickness = film_thickness_from_fringes( $ambient, $film_index, $angle, $wavelength_1, $wavelength_2 );

Returns a number (nanometres).

=head2 internal_transmittance

Gives the fraction of power that one thick layer lets through on one pass, after absorption.

    my $T = internal_transmittance( $layer, $tangential_index, $wavelength );

Returns a number.

=head2 cascade_reflectance

Combines the front and back reflectances of a thick layer with its internal transmittance.

    my $R = cascade_reflectance( $fr, $ft, $frb, $ftb, $br, $internal );

The names are front_reflectance, front_transmittance, front_reflectance_back,
front_transmittance_back, back_reflectance and internal. Returns a number.

=head2 cascade_transmittance

Combines the front and back values of a thick layer to give its transmittance.

    my $T = cascade_transmittance( $ft, $frb, $br, $bt, $internal );

Returns a number.

=head2 slab_reflectance

Gives the incoherent reflectance of a thick slab.

    my $R = slab_reflectance( $polarization, $ambient, $slab, $exit, $wavelength, $angle );

Returns a number.

=head2 slab_transmittance

Gives the incoherent transmittance of a thick slab.

    my $T = slab_transmittance( $polarization, $ambient, $slab, $exit, $wavelength, $angle );

Returns a number.

=head2 incoherent_stack_reflectance

Gives the reflectance of a stack of thick layers.

    my $R = incoherent_stack_reflectance( $polarization, $ambient, \@layers, $exit, $wavelength, $angle );

Returns a number.

=head2 incoherent_stack_transmittance

Gives the transmittance of a stack of thick layers.

    my $T = incoherent_stack_transmittance( $polarization, $ambient, \@layers, $exit, $wavelength, $angle );

Returns a number.

=head2 incoherent_stack_absorptance

Gives the absorptance of a stack of thick layers.

    my $A = incoherent_stack_absorptance( $polarization, $ambient, \@layers, $exit, $wavelength, $angle );

Returns a number.

=head2 quarter_wave_thickness

Gives the thickness of a quarter-wave layer.

    my $thickness = quarter_wave_thickness( 1.5, 550, 0 );

Inputs are the index, the wavelength and the tangential index. Returns a number (nanometres).
The example gives 91.666667.

=head2 bragg_reflectance

Gives the reflectance of a Bragg mirror.

    my $R = bragg_reflectance( $high, $low, $pairs, $ambient, $substrate );

C<pairs> must be a non-negative integer. Returns a number.

=head2 ideal_ar_index

Gives the index of an ideal single-layer anti-reflection coating.

    my $n = ideal_ar_index( $ambient, $substrate );

Returns a number.

=head2 quarter_wave_ar_reflectance

Gives the reflectance of a quarter-wave anti-reflection coating.

    my $R = quarter_wave_ar_reflectance( $ambient, $film, $substrate );

Returns a number.

=head2 v_coat_thicknesses

Gives the two layer thicknesses of a V-coat.

    my ( $outer_nm, $inner_nm ) = @{ v_coat_thicknesses( $ambient, $outer, $inner, $substrate, $wavelength ) };

Returns an array reference of two numbers (nanometres).

=head2 bragg_bandwidth

Gives the bandwidth of a Bragg mirror.

    my $width = bragg_bandwidth( $high, $low );

Returns a number.

=head2 stack_reflection

Gives the complex reflection coefficient of a multilayer stack.

    my $r = stack_reflection( $polarization, $ambient, \@layers, $substrate, $wavelength, $angle );

C<layers> is an array reference of layers. Returns a hash reference with C<re> and C<im>.

=head2 stack_transmission

Gives the complex transmission coefficient of a multilayer stack.

    my $t = stack_transmission( $polarization, $ambient, \@layers, $substrate, $wavelength, $angle );

Returns a hash reference with C<re> and C<im>.

=head2 stack_reflectance

Gives the power fraction that a multilayer stack reflects.

    my $R = stack_reflectance( $polarization, $ambient, \@layers, $substrate, $wavelength, $angle );

Returns a number.

=head2 stack_transmittance

Gives the power fraction that a multilayer stack transmits.

    my $T = stack_transmittance( $polarization, $ambient, \@layers, $substrate, $wavelength, $angle );

Returns a number.

=head2 stack_absorptance

Gives the power fraction that a multilayer stack absorbs.

    my $A = stack_absorptance( $polarization, $ambient, \@layers, $substrate, $wavelength, $angle );

Returns a number.

=head2 stack_layer_absorptance

Gives the power fraction that one layer of a stack absorbs.

    my $A = stack_layer_absorptance( $polarization, $ambient, \@layers, $substrate, $wavelength, $angle, $layer );

C<layer> is the zero-based position of the layer. Returns a number.

=head2 stack_layer_absorptances

Gives the absorptance of each layer of a stack.

    my $list = stack_layer_absorptances( $polarization, $ambient, \@layers, $substrate, $wavelength, $angle );

Returns an array reference with one number for each layer. The C library takes at most 64 layers.

=head2 stack_flux_at

Gives the power flux at a depth inside one layer of a stack.

    my $flux = stack_flux_at( $polarization, $ambient, \@layers, $substrate, $wavelength, $angle, $layer, $depth );

Returns a number.

=head2 stack_absorption_density

Gives the absorbed power density at a depth inside one layer of a stack.

    my $density = stack_absorption_density( $polarization, $ambient, \@layers, $substrate, $wavelength, $angle, $layer, $depth );

Returns a number.

=head2 ellipsometric_angles

Gives psi and delta from the complex reflection coefficients for p and s.

    my ( $psi, $delta ) = @{ ellipsometric_angles( $r_p, $r_s ) };

Returns an array reference of two numbers.

=head2 pseudo_dielectric

Gives the pseudo dielectric function from the reflection coefficients.

    my $epsilon = pseudo_dielectric( $r_p, $r_s, $ambient, $angle );

Returns a hash reference with C<re> and C<im>.

=head2 stack_ellipsometric_angles

Gives psi and delta of a multilayer stack.

    my ( $psi, $delta ) = @{ stack_ellipsometric_angles( $ambient, \@layers, $substrate, $wavelength, $angle ) };

Returns an array reference of two numbers.

=head2 rho_from_angles

Gives the complex ratio rho from psi and delta.

    my $rho = rho_from_angles( $psi, $delta );

Returns a hash reference with C<re> and C<im>.

=head2 ellipsometric_nsc

Gives the three values N, S and C from psi and delta.

    my ( $n, $s, $c ) = @{ ellipsometric_nsc( $psi, $delta ) };

Returns an array reference of three numbers.

=head2 pseudo_dielectric_from_angles

Gives the pseudo dielectric function from psi and delta.

    my $epsilon = pseudo_dielectric_from_angles( $psi, $delta, $ambient, $angle );

Returns a hash reference with C<re> and C<im>.

=head2 brewster_angle_f32

The f32 form of L</brewster_angle>. It has the same arguments and the same result type.

=head2 critical_angle_f32

The f32 form of L</critical_angle>. It has the same arguments and the same result type.

=head2 refraction_angle_f32

The f32 form of L</refraction_angle>. It has the same arguments and the same result type.

=head2 tir_phase_shifts_f32

The f32 form of L</tir_phase_shifts>. It has the same arguments and the same result type.

=head2 tir_phase_difference_f32

The f32 form of L</tir_phase_difference>. It has the same arguments and the same result type.

=head2 penetration_depth_f32

The f32 form of L</penetration_depth>. It has the same arguments and the same result type.

=head2 tristimulus_f32

The f32 form of L</tristimulus>. It has the same arguments and the same result type.

=head2 chromaticity_f32

The f32 form of L</chromaticity>. It has the same arguments and the same result type.

=head2 cielab_f32

The f32 form of L</cielab>. It has the same arguments and the same result type.

=head2 xyz_from_cielab_f32

The f32 form of L</xyz_from_cielab>. It has the same arguments and the same result type.

=head2 cielch_f32

The f32 form of L</cielch>. It has the same arguments and the same result type.

=head2 delta_e76_f32

The f32 form of L</delta_e76>. It has the same arguments and the same result type.

=head2 delta_e2000_f32

The f32 form of L</delta_e2000>. It has the same arguments and the same result type.

=head2 normal_index_f32

The f32 form of L</normal_index>. It has the same arguments and the same result type.

=head2 fresnel_reflection_f32

The f32 form of L</fresnel_reflection>. It has the same arguments and the same result type.

=head2 fresnel_transmission_f32

The f32 form of L</fresnel_transmission>. It has the same arguments and the same result type.

=head2 interface_reflectance_f32

The f32 form of L</interface_reflectance>. It has the same arguments and the same result type.

=head2 interface_transmittance_f32

The f32 form of L</interface_transmittance>. It has the same arguments and the same result type.

=head2 rough_reflection_f32

The f32 form of L</rough_reflection>. It has the same arguments and the same result type.

=head2 debye_waller_reflection_f32

The f32 form of L</debye_waller_reflection>. It has the same arguments and the same result type.

=head2 rough_transmission_f32

The f32 form of L</rough_transmission>. It has the same arguments and the same result type.

=head2 rough_interface_reflectance_f32

The f32 form of L</rough_interface_reflectance>. It has the same arguments and the same result type.

=head2 film_reflection_f32

The f32 form of L</film_reflection>. It has the same arguments and the same result type.

=head2 film_transmission_f32

The f32 form of L</film_transmission>. It has the same arguments and the same result type.

=head2 film_reflectance_f32

The f32 form of L</film_reflectance>. It has the same arguments and the same result type.

=head2 film_transmittance_f32

The f32 form of L</film_transmittance>. It has the same arguments and the same result type.

=head2 film_phase_thickness_f32

The f32 form of L</film_phase_thickness>. It has the same arguments and the same result type.

=head2 film_extremum_wavelength_f32

The f32 form of L</film_extremum_wavelength>. It has the same arguments and the same result type.

=head2 film_thickness_from_fringes_f32

The f32 form of L</film_thickness_from_fringes>. It has the same arguments and the same result type.

=head2 internal_transmittance_f32

The f32 form of L</internal_transmittance>. It has the same arguments and the same result type.

=head2 cascade_reflectance_f32

The f32 form of L</cascade_reflectance>. It has the same arguments and the same result type.

=head2 cascade_transmittance_f32

The f32 form of L</cascade_transmittance>. It has the same arguments and the same result type.

=head2 slab_reflectance_f32

The f32 form of L</slab_reflectance>. It has the same arguments and the same result type.

=head2 slab_transmittance_f32

The f32 form of L</slab_transmittance>. It has the same arguments and the same result type.

=head2 incoherent_stack_reflectance_f32

The f32 form of L</incoherent_stack_reflectance>. It has the same arguments and the same result type.

=head2 incoherent_stack_transmittance_f32

The f32 form of L</incoherent_stack_transmittance>. It has the same arguments and the same result type.

=head2 incoherent_stack_absorptance_f32

The f32 form of L</incoherent_stack_absorptance>. It has the same arguments and the same result type.

=head2 quarter_wave_thickness_f32

The f32 form of L</quarter_wave_thickness>. It has the same arguments and the same result type.

=head2 bragg_reflectance_f32

The f32 form of L</bragg_reflectance>. It has the same arguments and the same result type.

=head2 ideal_ar_index_f32

The f32 form of L</ideal_ar_index>. It has the same arguments and the same result type.

=head2 quarter_wave_ar_reflectance_f32

The f32 form of L</quarter_wave_ar_reflectance>. It has the same arguments and the same result type.

=head2 v_coat_thicknesses_f32

The f32 form of L</v_coat_thicknesses>. It has the same arguments and the same result type.

=head2 bragg_bandwidth_f32

The f32 form of L</bragg_bandwidth>. It has the same arguments and the same result type.

=head2 stack_reflection_f32

The f32 form of L</stack_reflection>. It has the same arguments and the same result type.

=head2 stack_transmission_f32

The f32 form of L</stack_transmission>. It has the same arguments and the same result type.

=head2 stack_reflectance_f32

The f32 form of L</stack_reflectance>. It has the same arguments and the same result type.

=head2 stack_transmittance_f32

The f32 form of L</stack_transmittance>. It has the same arguments and the same result type.

=head2 stack_absorptance_f32

The f32 form of L</stack_absorptance>. It has the same arguments and the same result type.

=head2 stack_layer_absorptance_f32

The f32 form of L</stack_layer_absorptance>. It has the same arguments and the same result type.

=head2 stack_layer_absorptances_f32

The f32 form of L</stack_layer_absorptances>. It has the same arguments and the same result type.

=head2 stack_flux_at_f32

The f32 form of L</stack_flux_at>. It has the same arguments and the same result type.

=head2 stack_absorption_density_f32

The f32 form of L</stack_absorption_density>. It has the same arguments and the same result type.

=head2 ellipsometric_angles_f32

The f32 form of L</ellipsometric_angles>. It has the same arguments and the same result type.

=head2 pseudo_dielectric_f32

The f32 form of L</pseudo_dielectric>. It has the same arguments and the same result type.

=head2 stack_ellipsometric_angles_f32

The f32 form of L</stack_ellipsometric_angles>. It has the same arguments and the same result type.

=head2 rho_from_angles_f32

The f32 form of L</rho_from_angles>. It has the same arguments and the same result type.

=head2 ellipsometric_nsc_f32

The f32 form of L</ellipsometric_nsc>. It has the same arguments and the same result type.

=head2 pseudo_dielectric_from_angles_f32

The f32 form of L</pseudo_dielectric_from_angles>. It has the same arguments and the same result type.

=head1 ERRORS

A non-zero C status throws L<Math::RiceMath::Thinfilm::Error> or the subclass of its kind,
with the fields of the C error detail. The classes are:

=over 4

=item C<Math::RiceMath::Thinfilm::Error::InvalidInput>

An argument is outside its domain.

=item C<Math::RiceMath::Thinfilm::Error::NoValue>

The inputs are valid, but no finite defined answer exists.

=item C<Math::RiceMath::Thinfilm::Error::NullPointer>

The C library got a null pointer.

=item C<Math::RiceMath::Thinfilm::Error::Panic>

The Rust core panicked.

=item C<Math::RiceMath::Thinfilm::Error::UnknownError>

The C library gave a status that has no known kind.

=item C<Math::RiceMath::Thinfilm::Error::LibraryNotFound>

The C library file is missing. This error has a message, a reason and an empty field.

=back

Each error object stringifies to its message. It has these methods: C<message>, C<status>,
C<kind>, C<kind_name>, C<field>, C<reason>, C<position>, C<set>, C<expected>, C<found>,
C<index>, C<expected_value> and C<found_value>. The last five return undef when their bit
is not set in C<set>. A wrong count of arguments, or lists of unequal length, croak with plain text
before the C call. Catch an error with C<eval>, save C<$@> at once, and test it with C<isa>:

    use Math::RiceMath::Thinfilm qw(critical_angle);
    my $ok = eval { critical_angle( 1, 1.5 ); 1 };
    if ( !$ok ) {
        my $error = $@;
        printf "%s: %s\n", $error->kind_name, $error->reason;
    }

=head1 NUMBER TYPES AND ACCURACY

A Perl number is a double. A name without a suffix calculates in double precision (f64).
A name with the suffix C<_f32> rounds the inputs to single precision, calculates in single
precision, and gives the result as a Perl number. Single precision has about 7 decimal digits.
Double precision has about 15. A complex input is a real number, C<[re, im]> or
C<{ re =E<gt> ..., im =E<gt> ... }>. A complex result is a hash reference with C<re> and C<im>.
A whole-number argument, such as C<pairs>, must be a non-negative integer.

The tests compare the results with mpmath at 60 digits and with numpy.
Each function has a bound from 16 to 256 units of machine epsilon times a scale of the case.
The largest measured error is 46.499 units, for C<film_transmittance> in f64.
This module adds no error: its results have the same bits as the C library.

=head1 SEE ALSO

L<Math::RiceMath::Thinfilm::Error>, L<Math::RiceMath::Thinfilm::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-thinfilm/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report bugs at L<https://github.com/ricemath/ricemath-thinfilm/issues>.
Read this documentation at L<https://metacpan.org/pod/Math::RiceMath::Thinfilm>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice. All rights reserved.
This software is licensed under MIT OR Apache-2.0.
See L<https://justanyone.com>.

=cut
