package main;

use strict;
use warnings;

use FindBin qw($Bin);
use lib "$Bin/../lib";

use Test2::V0;

## no critic (Subroutines::RequireArgUnpacking, ErrorHandling::RequireCarping, BuiltinFunctions::ProhibitComplexMappings, Modules::RequireEndWithOne) -- short test helpers; a test script has no module end
use Math::RiceMath::Thinfilm
    qw(brewster_angle fresnel_reflection rho_from_angles ellipsometric_angles);

# Proof of tests/features/uncertain_perl.feature; the reference rows come from tests/data.
my %INFO = %Math::RiceMath::Thinfilm::INFO;
my $file = "$Bin/../../tests/data/uncertain_reference.tsv";
skip_all('repository checkout required') if !-e $file;
open my $handle, '<', $file or die "cannot read $file: $!";
my @rows = map { [ split /\t/xms, $_ ] } grep { length && !m{\A\#}xms } map { chomp; $_ } <$handle>;
close $handle or die "cannot close $file: $!";

sub rec { return { value => $_[0], std_dev => $_[1] } }

sub callf { my ( $name, @args ) = @_; return Math::RiceMath::Thinfilm->can($name)->(@args) }

sub same_bits { return pack( 'd', $_[0] ) eq pack( 'd', $_[1] ) }

sub close_to { return abs( $_[0] - $_[1] ) <= $_[2] * ( 1 + abs $_[1] ) }

# The arguments of one function from a flat list of values and deviations.
sub build {
    my ( $name, $flat, $devs, $lead, $exact ) = @_;
    my $k    = 0;
    my $next = sub { my $i = $k++; return $exact ? $flat->[$i] : rec( $flat->[$i], $devs->[$i] ) };
    my ( $names, $codes ) = @{ $INFO{$name} };
    my @codes = split //xms, $codes;
    return map {
        my ( $label, $code ) = ( $names->[$_], $codes[$_] );
        $label =~ m{\A(?:polarization|pairs|order)\z}xms ? $lead
            : $code eq 'c'                               ? { re => $next->(), im => $next->() }
            : $code eq 'l'
            ? { index => { re => $next->(), im => $next->() }, thickness => $next->() }
            : $next->();
    } 0 .. $#codes;
}

sub parts {
    my ( $out, $result ) = @_;
    return $out eq 'D' ? [$result] : $out eq 'C' ? [ @{$result}{qw(re im)} ] : $result;
}

subtest 'Plain calls do not change' => sub {
    is( brewster_angle( 1, 1.5 ), atan2( 1.5, 1 ), 'plain value' );
    ok( !ref brewster_angle( 1, 1.5 ), 'plain return type' );
    is( [ sort keys %{ fresnel_reflection( 's', 1, 1.5, 0.3 ) } ], [qw(im re)], 'complex result' );
    like(
        dies { brewster_angle(1) },
        qr/brewster_angle\stakes\s2\sarguments/xms,
        'argument count message'
    );
};

subtest 'Uncertain calls agree with the reference' => sub {
    my $checked = 0;
    for my $row (@rows) {
        my ( $name, $component, $pol, $values, $stds, $rho, $gradient, $sd ) = @{$row};
        next if $rho != 0 || !exists $INFO{$name};
        my @flat  = split /;/xms, $values;
        my @devs  = split /;/xms, $stds;
        my @want  = split /;/xms, $gradient;
        my $out   = $INFO{$name}[2];
        my $names = $INFO{$name}[0];
        my @leads
            = ( grep { $_ eq 'pairs' } @{$names} ) ? ( 1 .. 40 )
            : ( grep { $_ eq 'order' } @{$names} ) ? ( 1 .. 6 )
            : ( $pol eq 'P' ? 'p' : 's' );
        my $found;

        for my $lead (@leads) {
            my $result = eval { callf( $name, build( $name, \@flat, \@devs, $lead, 0 ) ) } or next;
            my $grad   = parts( $out, $result->{gradient} )->[$component];
            next if !$grad || grep { !close_to( $grad->[$_], $want[$_], 1e-9 ) } 0 .. $#want;
            ok( close_to( parts( $out, $result->{std_dev} )->[$component], $sd, 1e-9 ),
                "$name std_dev" );
            my $plain = callf( $name, build( $name, \@flat, \@devs, $lead, 1 ) );
            ok( same_bits(
                    parts( $out, $result->{value} )->[$component],
                    parts( $out, $plain )->[$component]
                ),
                "$name value bits"
            );
            $found = 1;
            last;
        }
        ok( $found, "$name component $component agrees" );
        $checked++;
    }
    ok( $checked > 0, 'rows checked' );
};

subtest 'Records mix with plain numbers' => sub {
    my $mixed = fresnel_reflection( 's', rec( 1, 0.01 ), 1.5, 0.3 );
    my $full  = fresnel_reflection( 's', rec( 1, 0.01 ), rec( 1.5, 0 ), rec( 0.3, 0 ) );
    is( $mixed, $full, 'plain numbers act as std_dev 0' );
    my $exact = brewster_angle( rec( 1, 0 ), rec( 1.5, 0 ) );
    is( $exact->{std_dev}, 0, 'all exact gives std_dev 0' );
    ok( same_bits( $exact->{value}, brewster_angle( 1, 1.5 ) ), 'value bits' );
    is( $exact->{warnings},    [], 'no warnings' );
    is( $exact->{unavailable}, {}, 'nothing unavailable' );
};

subtest 'Invalid uncertain input gives an error' => sub {
    my $object = bless { nominal => 1 }, 'Math::RiceMath::Uncertain';
    like( dies { brewster_angle( $object, 1.5 ) },
        qr/Uncertain\sobject.*correlations/xms, 'object' );
    for my $bad ( -1, 9**9**9, -9**9**9, 9**9**9 - 9**9**9 ) {
        like( dies { brewster_angle( rec( 1, $bad ), 1.5 ) }, qr/std_dev/xms, "std_dev $bad" );
    }
    like( dies { brewster_angle( rec( 1, undef ), 1.5 ) }, qr/std_dev/xms, 'undef std_dev' );
    isa_ok( dies { brewster_angle( rec( -1, 0.1 ), 1.5 ) },
        ['Math::RiceMath::Thinfilm::Error::InvalidInput'], 'range' );
};

subtest 'Near a limit or corner gives a warning' => sub {
    my @warnings;
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $result = brewster_angle( rec( 0.001, 0.1 ), 1.5 );
    ok( defined $result->{value} && defined $result->{std_dev}, 'full result' );
    is( scalar @{ $result->{warnings} }, 1,          'one warning' );
    is( $result->{warnings}[0]{input},   'incident', 'names the input' );
    like( $warnings[0], qr/near_limit.*incident/xms, 'carp text' );
    is( scalar @warnings, 1, 'carp once' );
    my $far = brewster_angle( rec( 1, 0.001 ), 1.5 );
    is( $far->{warnings}, [], 'far from the limit' );
    my $corner = rho_from_angles( rec( 0, 0.001 ), rec( 1, 0.001 ) );
    ok( ( grep { $_->{input} eq 'psi' } @{ $corner->{warnings} } ), 'corner names psi' );
};

subtest 'A jump makes an output unavailable' => sub {
    local $SIG{__WARN__} = sub { };
    my $cx     = sub { return { re => rec( $_[0], $_[2] ), im => rec( $_[1], $_[2] ) } };
    my $result = ellipsometric_angles( $cx->( -1, 0, 0.001 ), $cx->( 1, 0, 0.001 ) );
    ok( defined $result->{value}[0]  && $result->{std_dev}[0] > 0,      'first output normal' );
    ok( !defined $result->{value}[1] && !defined $result->{std_dev}[1], 'second output undef' );
    like( $result->{unavailable}{1}, qr/\Aunavailable/xms, 'reason' );
    ok( !exists $result->{unavailable}{0}, 'first output has no reason' );
    my $exact = ellipsometric_angles( $cx->( -1, 0, 0 ), $cx->( 1, 0, 0 ) );
    is( $exact->{unavailable}, {}, 'exact inputs have no seam near' );
};

done_testing;
