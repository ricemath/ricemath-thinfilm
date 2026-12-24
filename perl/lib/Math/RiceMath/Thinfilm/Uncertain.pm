package Math::RiceMath::Thinfilm::Uncertain;

use strict;
use warnings;

use Carp         qw(carp croak);
use Scalar::Util qw(blessed looks_like_number);

use Math::RiceMath::Thinfilm::Error ();
use Math::RiceMath::Thinfilm::FFI   ();

our $VERSION  = 'v0.1.2';
our @CARP_NOT = ('Math::RiceMath::Thinfilm');

my $NS   = 'Math::RiceMath::Thinfilm::FFI';
my $INF  = 9**9**9;
my %LEAD = ( polarization => 'sint32', pairs => 'uint32', order => 'double' );
my %SIZE = ( D => 1, C => 2, '2' => 2, '3' => 3 );
my %FUNCTION;

# The functions that have a core _propagate export; the formulas stay in the core.
my %IN_SCOPE = map { $_ => 1 } qw(
    brewster_angle critical_angle refraction_angle normal_index fresnel_reflection
    fresnel_transmission interface_reflectance interface_transmittance film_reflection
    film_transmission film_reflectance film_transmittance internal_transmittance
    cascade_reflectance cascade_transmittance slab_reflectance slab_transmittance
    pseudo_dielectric quarter_wave_thickness bragg_reflectance bragg_bandwidth
    ellipsometric_angles rough_reflection debye_waller_reflection rough_transmission
    rough_interface_reflectance film_phase_thickness film_extremum_wavelength
    film_thickness_from_fringes ideal_ar_index quarter_wave_ar_reflectance
    v_coat_thicknesses rho_from_angles ellipsometric_nsc pseudo_dielectric_from_angles
    tir_phase_shifts tir_phase_difference penetration_depth
);

sub in_scope {
    my ($name) = @_;
    return $IN_SCOPE{$name} ? 1 : 0;
}

sub is_record {
    my ($value) = @_;
    return ref $value eq 'HASH' && exists $value->{value} && exists $value->{std_dev};
}

sub is_uncertain_object {
    my ($value) = @_;
    return defined blessed($value) && blessed($value) =~ m{Uncertain}xms;
}

# True when an argument holds a record or an Uncertain object, at most three levels deep.
sub _deep {
    my ( $value, $depth ) = @_;
    return 0 if !ref $value;
    return 1 if is_record($value) || is_uncertain_object($value);
    return 0 if $depth <= 0       || blessed $value;
    my @inner = ref $value eq 'HASH' ? values %{$value} : ref $value eq 'ARRAY' ? @{$value} : ();
    return scalar grep { _deep( $_, $depth - 1 ) } @inner;
}

sub has_record {
    my @args = @_;
    return scalar grep { _deep( $_, 3 ) } @args;
}

# One input component: its nominal value and standard deviation.
sub _comp {
    my ( $value, $name ) = @_;
    if ( is_uncertain_object($value) ) {
        croak "$name is an Uncertain object; its correlations would be lost. "
            . 'Pass { value => ..., std_dev => ... } records and the gradient instead';
    }
    if ( is_record($value) ) {
        my $std_dev = $value->{std_dev};
        croak "std_dev of $name is negative, infinite or NaN"
            if !defined $std_dev
            || !looks_like_number($std_dev)
            || !( $std_dev >= 0 )
            || $std_dev >= $INF;
        croak "value of $name must be a number" if !looks_like_number( $value->{value} );
        return ( $value->{value}, $std_dev );
    }
    croak "$name must be a number or a { value => ..., std_dev => ... } record"
        if !defined $value || ref $value || !looks_like_number($value);
    return ( $value, 0 );
}

sub _complex {
    my ( $value, $name ) = @_;
    my ( $re, $im )
        = ref $value eq 'HASH' && !is_record($value) ? @{$value}{qw(re im)}
        : ref $value eq 'ARRAY'                      ? @{$value}[ 0, 1 ]
        :                                              ( $value, 0 );
    return ( [ "$name.re", _comp( $re, "$name.re" ) ],
        [ "$name.im", _comp( $im // 0, "$name.im" ) ] );
}

# The rows [label, value, std_dev] of the real inputs and the lead values of one call.
sub _flatten {
    my ( $names, $codes, $args ) = @_;
    my ( @lead, @rows );
    for my $i ( 0 .. $#{$args} ) {
        my ( $name, $code, $value ) = ( $names->[$i], $codes->[$i], $args->[$i] );
        if ( exists $LEAD{$name} ) {
            croak "$name must be a plain value, not a record" if ref $value;
            push @lead,
                  $name ne 'polarization'  ? $value
                : $value =~ m{\A[sS]\z}xms ? 0
                : $value =~ m{\A[pP]\z}xms ? 1
                :                            $value;
        }
        elsif ( $code eq 'c' ) {
            push @rows, _complex( $value, $name );
        }
        elsif ( $code eq 'l' ) {
            push @rows, _complex( $value->{index}, "$name.index" ),
                [ "$name.thickness", _comp( $value->{thickness}, "$name.thickness" ) ];
        }
        else {
            push @rows, [ $name, _comp( $value, $name ) ];
        }
    }
    return ( \@lead, \@rows );
}

sub _labels {
    my ($out) = @_;
    return $out eq 'C' ? [qw(re im)] : [ map {"$_"} 0 .. $SIZE{$out} - 1 ];
}

sub _shape {
    my ( $out, @items ) = @_;
    return $items[0]                            if $out eq 'D';
    return { re => $items[0], im => $items[1] } if $out eq 'C';
    return [@items];
}

sub _text {
    my ( $kind, $input ) = @_;
    return $kind == 1
        ? "near_limit: the two-standard-deviation interval of $input reaches a limit or seam"
        : 'unavailable: a jump at a seam leaves this output without a finite uncertainty'
        . ( length $input ? " (near $input)" : q{} );
}

# Call the core _propagate export; $single selects the f32 form.
sub call {    ## no critic (Subroutines::ProhibitManyArgs) -- one flat argument list mirrors the core export
    my ( $public, $name, $names, $codes, $out, $single, @args ) = @_;
    my ( $lead, $rows )   = _flatten( $names, $codes, \@args );
    my ( $n, $m )         = ( scalar @{$rows}, $SIZE{$out} );
    my ( $type, $suffix ) = $single ? ( 'float', '_f32' ) : ( 'double', q{} );
    my @lead_names = grep { exists $LEAD{$_} } @{$names};
    my $function   = $FUNCTION{$public} //= Math::RiceMath::Thinfilm::FFI->function(
        "rm_thinfilm_${name}_propagate$suffix",
        [   ( map { $_ eq 'order' ? $type : $LEAD{$_} } @lead_names ),
            ("${type}[$n]") x 2,
            'opaque',
            ("${type}[$m]") x 2,
            "sint32[$m]",
            "${type}[" . ( $n * $m ) . ']',
            "record(${NS}::Detail)*"
        ]
    );
    my @value    = map { $_->[1] } @{$rows};
    my @std_dev  = map { $_->[2] } @{$rows};
    my @inputs   = map { $_->[0] } @{$rows};
    my $out_vals = [ (0) x $m ];
    my $out_sds  = [ (0) x $m ];
    my $notes    = [ (0) x $m ];
    my $gradient = [ (0) x ( $n * $m ) ];
    my $detail   = "${NS}::Detail"->new;
    my $status   = $function->(
        @{$lead}, \@value, \@std_dev, undef, $out_vals, $out_sds, $notes, $gradient, $detail
    );

    if ($status) {
        my $fields = Math::RiceMath::Thinfilm::FFI->detail_hash($detail);
        Math::RiceMath::Thinfilm::Error->from_detail( { %{$fields}, code => $status } );
    }
    return _result( $out, $m, \@inputs, $out_vals, $out_sds, $notes, $gradient );
}

sub _result {    ## no critic (Subroutines::ProhibitManyArgs) -- one value per core output column
    my ( $out, $m, $inputs, $values, $std_devs, $notes, $gradient ) = @_;
    my $n      = scalar @{$inputs};
    my $labels = _labels($out);
    my ( @v, @s, @g, @warnings, %unavailable );
    for my $o ( 0 .. $m - 1 ) {
        my ( $kind, $input )
            = ( $notes->[$o] & 255, $inputs->[ ( $notes->[$o] >> 8 ) - 1 ] // q{} );
        if ( $kind == 2 ) {
            $unavailable{ $labels->[$o] } = _text( 2, $input );
            push @v, undef;
            push @s, undef;
            push @g, undef;
            next;
        }
        if ( $kind == 1 ) {
            my $message = "$input: " . _text( 1, $input );
            push @warnings,
                {
                kind    => 'near_limit',
                input   => $input,
                output  => $labels->[$o],
                message => $message
                };
            carp $message;
        }
        push @v, $values->[$o];
        push @s, $std_devs->[$o];
        push @g, [ @{$gradient}[ $o * $n .. $o * $n + $n - 1 ] ];
    }
    return {
        value       => _shape( $out, @v ),
        std_dev     => _shape( $out, @s ),
        gradient    => _shape( $out, @g ),
        unavailable => \%unavailable,
        warnings    => \@warnings,
        inputs      => [ @{$inputs} ],
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Thinfilm::Uncertain - Internal: calls with C<{ value, std_dev }> records

=head1 DESCRIPTION

Internal. A function of L<Math::RiceMath::Thinfilm> calls C<call> when an argument is a record.
The call goes to the C<_propagate> export of the C library; no formula is written here.
C<has_record> finds a record only after the plain path has found an argument that is not a number.

=cut
