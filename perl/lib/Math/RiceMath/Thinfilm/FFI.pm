package Math::RiceMath::Thinfilm::FFI;

use strict;
use warnings;

use File::Basename qw(dirname);
use File::Spec     ();
use FFI::Platypus 2.00;

use Math::RiceMath::Thinfilm::Error ();

our $VERSION = '0.1.0';

## no critic (Modules::ProhibitMultiplePackages) -- one record class per C struct, as FFI::Platypus::Record needs
{

    package Math::RiceMath::Thinfilm::FFI::Complex;
    use FFI::Platypus::Record;
    record_layout_1( double => 're', double => 'im' );
}
{

    package Math::RiceMath::Thinfilm::FFI::Complex32;
    use FFI::Platypus::Record;
    record_layout_1( float => 're', float => 'im' );
}
{

    package Math::RiceMath::Thinfilm::FFI::Layer;
    use FFI::Platypus::Record;
    record_layout_1( double => 're', double => 'im', double => 'thickness' );
}
{

    package Math::RiceMath::Thinfilm::FFI::Layer32;
    use FFI::Platypus::Record;
    record_layout_1( float => 're', float => 'im', float => 'thickness' );
}
{

    package Math::RiceMath::Thinfilm::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1(
        sint32 => 'code',
        uint32 => 'set',
        uint64 => 'expected',
        uint64 => 'found',
        uint64 => 'index',
        double => 'expected_value',
        double => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
}
## use critic

my $FFI;

# The library path: RICEMATH_THINFILM_LIB, else the release build under the repository root.
sub library_path {
    my $extension = $^O eq 'darwin' ? 'dylib' : 'so';
    my $root      = File::Spec->catdir( dirname(__FILE__), ('..') x 5 );
    my $built     = File::Spec->catfile( $root, 'target', 'release',
        "libricemath_thinfilm_capi.$extension" );
    my $given = $ENV{RICEMATH_THINFILM_LIB};
    return $given if defined $given && -f $given;
    return $built if !defined $given && -f $built;
    my $named = defined $given ? "RICEMATH_THINFILM_LIB=$given" : 'RICEMATH_THINFILM_LIB (unset)';
    Math::RiceMath::Thinfilm::Error::LibraryNotFound->throw(
        message => "C library not found: $named; $built",
        reason  => 'library not found',
        field   => q{},
    );
}

sub ffi {
    return $FFI if $FFI;
    my $platypus = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    $platypus->type("record(Math::RiceMath::Thinfilm::FFI::$_)")
        for qw(Complex Complex32 Layer Layer32 Detail);
    $FFI = $platypus;
    return $FFI;
}

# A callable for one C function: arguments are the input types, then the output type.
sub function {
    my ( $class, $cname, $types ) = @_;
    return ffi()->function( $cname => $types => 'sint32' );
}

sub detail_hash {
    my ( $class, $record ) = @_;
    my %detail = map { $_ => $record->$_ } qw(code set expected found index expected_value found_value);
    for my $text (qw(field reason)) {
        ( $detail{$text} = $record->$text // q{} ) =~ s/\0.*\z//xms;
    }
    return \%detail;
}

1;

__END__

=head1 NAME

Math::RiceMath::Thinfilm::FFI - Internal FFI::Platypus plumbing for Math::RiceMath::Thinfilm

=head1 DESCRIPTION

Internal. It finds the C library, defines the record classes of the C structs
and gives a callable for each C function. Do not use it directly.

=head1 METHODS

=head2 library_path

Returns the path of the library: C<RICEMATH_THINFILM_LIB>, else
C<target/release/libricemath_thinfilm_capi.so> (C<.dylib> on macOS) under the
repository root. Throws C<Math::RiceMath::Thinfilm::Error::LibraryNotFound>,
which names both places, when neither exists.

=head2 ffi

Returns the shared FFI::Platypus object.

=head2 function

Returns a callable for the C function of a name and type list.

=head2 detail_hash

Returns the fields of a detail record as a hash reference.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
