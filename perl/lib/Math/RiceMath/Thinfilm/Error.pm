package Math::RiceMath::Thinfilm::Error;

use strict;
use warnings;

use overload
    q{""}    => sub { my ($self) = @_; return $self->message },
    fallback => 1;

our $VERSION = '0.1.0';

my %KIND_NAME = (
    1 => 'invalid_input',
    2 => 'no_value',
    3 => 'null_pointer',
    4 => 'panic',
    5 => 'unknown_error',
);
my %KIND_CLASS = (
    1 => 'InvalidInput',
    2 => 'NoValue',
    3 => 'NullPointer',
    4 => 'Panic',
    5 => 'UnknownError',
);
my @NUMBERS = qw(expected found index expected_value found_value);

for my $suffix ( values %KIND_CLASS, 'LibraryNotFound' ) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table install
    @{"Math::RiceMath::Thinfilm::Error::${suffix}::ISA"} = ('Math::RiceMath::Thinfilm::Error');
}

sub class_for_kind {
    my ( $class, $kind ) = @_;
    my $suffix = $KIND_CLASS{$kind} // 'UnknownError';
    return "Math::RiceMath::Thinfilm::Error::$suffix";
}

# Build the exception from a C status code and the fields of the C detail record.
sub from_detail {
    my ( $class, $detail ) = @_;
    my $status = $detail->{code};
    my $kind   = $status & 255;
    my $set    = $detail->{set};
    my %self   = (
        status    => $status,
        kind      => $kind,
        kind_name => $KIND_NAME{$kind} // 'unknown',
        field     => $detail->{field},
        reason    => $detail->{reason},
        position  => ( $status >> 8 ) ? ( $status >> 8 ) - 1 : undef,
        set       => $set,
    );
    for my $bit ( 0 .. $#NUMBERS ) {
        $self{ $NUMBERS[$bit] } = ( $set & ( 1 << $bit ) ) ? $detail->{ $NUMBERS[$bit] } : undef;
    }
    return $class->class_for_kind($kind)->throw(%self);
}

sub throw {
    my ( $class, %fields ) = @_;
    $class = ref $class || $class;
    die bless {%fields}, $class;
}

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    my $field  = $self->{field} // q{};
    my $reason = $self->{reason} // q{};
    return "$self->{kind_name}: $field: $reason";
}

for my $name ( qw(status kind kind_name field reason position set), @NUMBERS ) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table install
    *{$name} = sub { my ($self) = @_; return $self->{$name} };
}

1;

__END__

=head1 NAME

Math::RiceMath::Thinfilm::Error - Exceptions of Math::RiceMath::Thinfilm

=head1 SYNOPSIS

    use Math::RiceMath::Thinfilm qw(brewster_angle);
    my $angle = eval { brewster_angle( -1, 1.5 ) };
    if ( my $error = $@ ) {
        print $error->kind_name, q{ }, $error->field, "\n";
    }

=head1 DESCRIPTION

Every failed call throws an object of this class or of one subclass. The
subclass follows the kind of the C status code: C<InvalidInput>, C<NoValue>,
C<NullPointer>, C<Panic> and C<UnknownError>, each in the namespace
C<Math::RiceMath::Thinfilm::Error::>. C<LibraryNotFound> is thrown when the C
library is missing. The object stringifies to its message.

=head1 METHODS

=head2 throw

Throws a new object of the class with the given fields.

=head2 from_detail

Throws the subclass that matches the code of a C detail record.

=head2 class_for_kind

Returns the class name of a C kind number.

=head2 message

Returns the text that the object gives when used as a string.

=head2 status

The encoded C status code.

=head2 kind

The kind of the status code, its low byte.

=head2 kind_name

The name of the kind, such as C<invalid_input>.

=head2 field

The name of the core argument, or an empty string.

=head2 reason

The text of the reason.

=head2 position

The zero-based C argument position, or undef.

=head2 set

The bits of the C detail that mark the number fields.

=head2 expected

The expected integer, or undef when its bit is not set.

=head2 found

The found integer, or undef when its bit is not set.

=head2 index

The item index, or undef when its bit is not set.

=head2 expected_value

The expected floating-point value, or undef when its bit is not set.

=head2 found_value

The found floating-point value, or undef when its bit is not set.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
