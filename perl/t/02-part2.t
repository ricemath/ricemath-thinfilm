package main;

use strict;
use warnings;

use Carp    qw(croak);
use English qw( -no_match_vars );
use FindBin qw($Bin);
use lib "$Bin/../lib";

# Load the test framework at runtime so perl -c works without optional test dependencies.
require Test2::V0;
Test2::V0->import;

# Expected bits are not typed here. The gate writes the numbered-call results of the Rust
# core (one run of every fixture row) to RICEMATH_THINFILM_RESULTS; each test row below
# replays the first two value rows and the first error row of that run for its function.
my $results = $ENV{RICEMATH_THINFILM_RESULTS} // "$Bin/../../target/perl/fixture_results.tsv";
if ( !-f $results ) {
    skip_all('no fixture results: set RICEMATH_THINFILM_RESULTS');
}

require Math::RiceMath::Thinfilm;

my %CODES = (
    brewster_angle       => 'dd',
    critical_angle       => 'dd',
    refraction_angle     => 'ddd',
    tir_phase_shifts     => 'ddd',
    tir_phase_difference => 'ddd',
    penetration_depth    => 'dddd',
    tristimulus          => 'aaaa',
    chromaticity         => 'v',
    cielab               => 'vv',
    xyz_from_cielab      => 'vv',
    cielch               => 'v',
    delta_e76            => 'vv',
    delta_e2000          => 'vv',
    normal_index         => 'cd',
    ( map { $_ => 'pccd' } qw(fresnel_reflection fresnel_transmission interface_reflectance
            interface_transmittance) ),
    ( map { $_ => 'pccddd' } qw(rough_reflection debye_waller_reflection rough_transmission
            rough_interface_reflectance) ),
    ( map { $_ => 'pdlcdd' } qw(film_reflection film_transmission film_reflectance
            film_transmittance) ),
    film_phase_thickness        => 'dldd',
    film_extremum_wavelength    => 'ddddd',
    film_thickness_from_fringes => 'ddddd',
);
my %MODULE = (
    angles    => [qw(brewster_angle critical_angle refraction_angle tir_phase_shifts
            tir_phase_difference penetration_depth)],
    color     => [qw(tristimulus chromaticity cielab xyz_from_cielab cielch delta_e76 delta_e2000)],
    interface => [qw(normal_index fresnel_reflection fresnel_transmission interface_reflectance
            interface_transmittance rough_reflection debye_waller_reflection rough_transmission
            rough_interface_reflectance)],
    film      => [qw(film_reflection film_transmission film_reflectance film_transmittance
            film_phase_thickness film_extremum_wavelength film_thickness_from_fringes)],
);

sub slurp {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

sub from_bits {
    my ($hex) = @_;
    return unpack 'd>', pack 'H16', $hex;
}

# The names of the Rust function numbers, in the order of the wasm crate.
my $source = slurp("$Bin/../../wasm/src/lib.rs");
my ($list) = $source =~ m{ names!\s*\{ (.*?) \n\s*\} }xms;
my @names = $list =~ m{ c"(\w+)" }xmsg;

# Rows of the run: function name => precision => status 0 or not => first rows.
my %rows;
for my $line ( split /\n/xms, slurp($results) ) {
    my ( $tag, $precision, $number, undef, $args, $out, $status, $field ) = split /\t/xms, $line;
    next if $tag ne 'R';
    my $bucket = $rows{ $names[$number] }{$precision}{ $status ? 'error' : 'value' } //= [];
    push @{$bucket}, { args => $args, out => $out, status => $status, field => $field };
}

# Turn the flat numbers of a row into the Perl arguments of the codes.
sub decode {
    my ( $codes, $args ) = @_;
    my @wire = map { from_bits($_) } split /;/xms, $args;
    my ( @call, $count );
    my $at = 0;
    for my $code ( split //xms, $codes ) {
        if    ( $code eq 'd' || $code eq 'p' ) { push @call, shift @wire }
        elsif ( $code eq 'c' )                 { push @call, [ splice @wire, 0, 2 ] }
        elsif ( $code eq 'v' )                 { push @call, [ splice @wire, 0, 3 ] }
        elsif ( $code eq 'l' ) {
            push @call, { index => [ splice @wire, 0, 2 ], thickness => shift @wire };
        }
        else {
            my $given = $at++ < 3 ? shift @wire : $count;
            $count //= $given;
            push @call, [ splice @wire, 0, $count ];
        }
    }
    return @call;
}

sub flat {
    my ($value) = @_;
    return ref $value eq 'HASH' ? ( $value->{re}, $value->{im} ) : ref $value ? @{$value} : $value;
}

sub same_bits {
    my ( $got, $hex, $single ) = @_;
    my $format = $single ? 'f>' : 'd>';
    return pack( $format, $got ) eq pack( $format, from_bits($hex) );
}

for my $module ( sort keys %MODULE ) {
    for my $name ( @{ $MODULE{$module} } ) {
        for my $precision (qw(f64 f32)) {
            my $single = $precision eq 'f32';
            my $public = $single ? "${name}_f32" : $name;
            my $code   = Math::RiceMath::Thinfilm->can($public);
            my @values = @{ $rows{$name}{$precision}{value} // [] };
            subtest "$module $public bits of the Rust core" => sub {
                ok( $code, "$public exists" );
                ok( scalar @values, 'the run has value rows' );
                for my $row ( @values[ 0 .. ( $#values > 0 ? 1 : $#values ) ] ) {
                    my @got = flat( $code->( decode( $CODES{$name}, $row->{args} ) ) );
                    my @want = split /;/xms, $row->{out};
                    is( scalar @got, scalar @want, 'result count' );
                    my $same = !grep { !same_bits( $got[$_], $want[$_], $single ) } 0 .. $#want;
                    ok( $same, 'same bits as the Rust result' );
                }
            };
        }
    }
    my ($failing) = grep { $rows{$_}{f64}{error} } @{ $MODULE{$module} };
    subtest "$module error case" => sub {
        ok( $failing, 'the run has an error row' );
        return if !$failing;
        my $row = $rows{$failing}{f64}{error}[0];
        my $error;
        {
            local $EVAL_ERROR;
            eval { Math::RiceMath::Thinfilm->can($failing)->( decode( $CODES{$failing}, $row->{args} ) ); 1 }
                or $error = $EVAL_ERROR;
        }
        isa_ok( $error, ['Math::RiceMath::Thinfilm::Error'] );
        my $kind = Math::RiceMath::Thinfilm::Error->class_for_kind( $row->{status} & 255 );
        isa_ok( $error, [$kind] );
        is( $error->status, $row->{status}, 'status' );
        is( $error->field, $row->{field} eq q{-} ? q{} : $row->{field}, 'field' );
        is( $error->position, ( $row->{status} >> 8 ) ? ( $row->{status} >> 8 ) - 1 : undef, 'position' );
        like( "$error", qr/\S/xms, 'stringifies to a message' );
    };
}

subtest 'library not found' => sub {
    require Math::RiceMath::Thinfilm::FFI;
    local $ENV{RICEMATH_THINFILM_LIB} = '/nonexistent/libricemath_thinfilm_capi.so';
    my $error = eval { Math::RiceMath::Thinfilm::FFI->library_path; 1 } ? undef : $EVAL_ERROR;
    isa_ok( $error, ['Math::RiceMath::Thinfilm::Error::LibraryNotFound'] );
    like( "$error", qr{ /nonexistent/ .* target/release }xms, 'names both places' );
};

subtest 'every exported name has POD' => sub {
    my $pod = slurp("$Bin/../lib/Math/RiceMath/Thinfilm.pm");
    my @exported = @Math::RiceMath::Thinfilm::EXPORT_OK;
    is( scalar @exported, 58, 'twenty-nine functions with an f32 twin each' );
    for my $name (@exported) {
        like( $pod, qr{^=item \s .*? (?<!\w) \Q$name\E (?!\w)}xms, "POD for $name" );
    }
    like( $pod, qr{^=head1 \s ERRORS}xms, 'ERRORS section' );
};

done_testing();
