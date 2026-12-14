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

=head1 ERRORS

A non-zero C status throws L<Math::RiceMath::Thinfilm::Error> or the subclass of its kind,
with the fields of the C error detail. A missing library throws C<LibraryNotFound>.

=cut
