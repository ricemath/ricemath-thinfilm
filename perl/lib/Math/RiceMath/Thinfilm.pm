package Math::RiceMath::Thinfilm;

use strict;
use warnings;

use Carp     qw(croak);
use Exporter qw(import);

use Math::RiceMath::Thinfilm::Error ();
use Math::RiceMath::Thinfilm::FFI   ();

our $VERSION = '0.1.0';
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
        'dddddd', 'D', 'cascade_reflectance'
    ],
    [   'front_transmittance front_reflectance_back back_reflectance back_transmittance internal',
        'ddddd', 'D', 'cascade_transmittance'
    ],
    [ 'polarization ambient slab exit wavelength angle', 'pdlddd', 'D', qw(slab_reflectance slab_transmittance) ],
    [   'polarization ambient layers exit wavelength angle',
        'pdLddd', 'D',
        qw(incoherent_stack_reflectance incoherent_stack_transmittance incoherent_stack_absorptance)
    ],
    [ 'index wavelength tangential_index', 'ddd', 'D', 'quarter_wave_thickness' ],
    [ 'high low pairs ambient substrate',  'ddudd', 'D', 'bragg_reflectance' ],
    [ 'ambient substrate',                 'dd',    'D', 'ideal_ar_index' ],
    [ 'ambient film substrate',            'ddd',   'D', 'quarter_wave_ar_reflectance' ],
    [ 'ambient outer inner substrate wavelength', 'ddddd', '2', 'v_coat_thicknesses' ],
    [ 'high low',                                 'dd',    'D', 'bragg_bandwidth' ],
    [ $PL, 'pdLcdd', 'C', qw(stack_reflection stack_transmission) ],
    [ $PL, 'pdLcdd', 'D', qw(stack_reflectance stack_transmittance stack_absorptance) ],
    [ "$PL layer",       'pdLcddz',  'D', 'stack_layer_absorptance' ],
    [ $PL,               'pdLcdd',   'N', 'stack_layer_absorptances' ],
    [ "$PL layer depth", 'pdLcddzd', 'D', qw(stack_flux_at stack_absorption_density) ],
    [ 'r_p r_s',         'cc',       '2', 'ellipsometric_angles' ],
    [ 'r_p r_s ambient angle', 'ccdd', 'C', 'pseudo_dielectric' ],
    [ 'ambient layers substrate wavelength angle', 'dLcdd', '2', 'stack_ellipsometric_angles' ],
    [ 'psi delta',                                 'dd',    'C', 'rho_from_angles' ],
    [ 'psi delta',                                 'dd',    '3', 'ellipsometric_nsc' ],
    [ 'psi delta ambient angle',                   'dddd',  'C', 'pseudo_dielectric_from_angles' ],
);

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
    );
    return $code eq 'C' ? $type{c} : $type{$code};
}

sub _convert {
    my ( $code, $value, $suffix ) = @_;
    my $part = $code eq 'l' ? $value->{index} : $value;
    my @index
        = ref $part eq 'HASH' ? @{$part}{qw(re im)} : ref $part ? @{$part}[ 0, 1 ] : ( $part, 0 );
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
        :                    [ (0) x $out_code ];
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
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table install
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

Math::RiceMath::Thinfilm - Thin-film optics through the RiceMath C library

=head1 DESCRIPTION

Perl bindings to the RiceMath thin-film optics C library with FFI::Platypus.
Each function has an f64 form and an f32 form with the suffix C<_f32>. Arguments follow the Rust core.
A complex number is a number, C<[re, im]> or C<{re =E<gt> ..., im =E<gt> ...}>; a complex result is
a hash reference. A layer is C<{ index =E<gt> complex, thickness =E<gt> number }>. A polarization is
C<s>, C<p>, 0 or 1. Triples and lists are array references.
The library is C<RICEMATH_THINFILM_LIB>, else the release build under the repository root.

=head1 FUNCTIONS

=over 4

=item angles: B<brewster_angle> B<critical_angle> (incident, transmitted); B<refraction_angle> B<tir_phase_shifts> B<tir_phase_difference> (incident, transmitted, angle); B<penetration_depth> (incident, transmitted, angle, wavelength)

=item color: B<tristimulus> (spectrum, x_weights, y_weights, z_weights); B<chromaticity> B<cielch> (one triple); B<cielab> B<xyz_from_cielab> (triple, white); B<delta_e76> B<delta_e2000> (lab1, lab2)

=item interface: B<normal_index> (index, tangential_index); B<fresnel_reflection> B<fresnel_transmission> B<interface_reflectance> B<interface_transmittance> (polarization, incident, transmitted, tangential_index); B<rough_reflection> B<debye_waller_reflection> B<rough_transmission> B<rough_interface_reflectance> (the same, wavelength, roughness)

=item film: B<film_reflection> B<film_transmission> B<film_reflectance> B<film_transmittance> (polarization, ambient, film, substrate, wavelength, angle); B<film_phase_thickness> (ambient, film, wavelength, angle); B<film_extremum_wavelength> (ambient, film_index, thickness, angle, order); B<film_thickness_from_fringes> (ambient, film_index, angle, wavelength_1, wavelength_2)

=back

Each name also exists with the suffix C<_f32>.

=head1 ERRORS

A non-zero C status throws L<Math::RiceMath::Thinfilm::Error> or the subclass of its kind,
with the fields of the C error detail. A missing library throws C<LibraryNotFound>.

=cut
