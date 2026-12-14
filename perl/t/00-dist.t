package main;

use strict;
use warnings;

use Carp               qw(croak);
use English            qw( -no_match_vars );
use ExtUtils::Manifest qw(maniread);
use File::Find         qw(find);
use FindBin            qw($Bin);
use lib "$Bin/../lib";

# Load the test framework at runtime so perl -c works without optional test dependencies.
require Test2::V0;
Test2::V0->import;

my $dist = "$Bin/..";

sub read_file {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

# Given the dist, when enumerated, then MANIFEST lists exactly its files.
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $name = $File::Find::name;
            $name =~ s{\A\Q$dist\E/}{}xms;
            my $metadata = qr/META[.](?:yml|json)|MYMETA[.][^\/]+/xms;
            return if $name =~ m{\A(?:$metadata|Makefile|pm_to_blib)\z}xms;
            return if $name =~ m{\Ablib/}xms;
            push @files, $name;
        },
    },
    $dist
);
my @manifest = grep { !m{\AMETA[.](?:yml|json)\z}xms }
    keys %{ maniread("$dist/MANIFEST") };
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every dist file exactly once' );
for my $name (@manifest) {
    ok( -f "$dist/$name", "Manifest entry exists: $name" );
}

# Given the module, when loaded, then its version matches the Rust package.
require Math::RiceMath::Thinfilm;
pass('The module loads');
if ( -f "$dist/../Cargo.toml" ) {
    my ($version) = read_file("$dist/../Cargo.toml") =~ /^version\s*=\s*"([^"]+)"/xms;
    ok( defined $version, 'Cargo.toml declares a version' );
    ( my $perl_version = $Math::RiceMath::Thinfilm::VERSION ) =~ s/\Av//xms;
    is( $perl_version, $version, 'Perl and Rust versions match' );
}
is( scalar @Math::RiceMath::Thinfilm::EXPORT_OK,
    116, 'The binding exports 58 functions and their f32 twins' );

# Given the repository workflow, when inspected, then publishing is safe and tag-only.
if ( -e "$dist/../.git" ) {
    my $workflow = read_file("$dist/../.github/workflows/cpan.yml");
    like( $workflow,
        qr{^on:\n\x20\x20push:\n\x20\x20\x20\x20tags:\x20\["v\*",\x20"perl-v\*"\]\n\x20\x20workflow_dispatch:}xms,
        'CPAN workflow tests both tag patterns and manual runs' );
    like( $workflow, qr{^\x20\x20publish:.*?^\x20{4}environment:\x20cpan\s*$}xms,
        'CPAN publishing uses the cpan environment' );
    like( $workflow, qr{https://fastapi[.]metacpan[.]org/v1/release/Math-RiceMath-Thinfilm-}xms,
        'CPAN workflow checks MetaCPAN for an existing release' );
    like( $workflow,
        qr{^\x20{4}if:\x20github[.]event_name\x20==\x20'push'\x20&&\x20\(startsWith\(github[.]ref,\x20'refs/tags/v'\).*startsWith\(github[.]ref,\x20'refs/tags/perl-v'\)}xms,
        'cpan-upload is gated on v and perl-v tag pushes' );
    like( $workflow, qr{^\x20{8}run:\x20\|.*?cpan-upload\x20-u\x20}xms,
        'Only the tag-gated publish job uploads to CPAN' );
}

done_testing();

1;
