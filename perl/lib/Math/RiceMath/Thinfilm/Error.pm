package Math::RiceMath::Thinfilm::Error;

use strict;
use warnings;

use overload q{""} => sub { return $_[0]->message }, fallback => 1;

our $VERSION = '0.1.0';

# C kind number => [ kind name, class suffix ].
my %KIND = (
    1 => [ 'invalid_input', 'InvalidInput' ],
    2 => [ 'no_value',      'NoValue' ],
    3 => [ 'null_pointer',  'NullPointer' ],
    4 => [ 'panic',         'Panic' ],
    5 => [ 'unknown_error', 'UnknownError' ],
);
my @NUMBERS = qw(expected found index expected_value found_value);

for my $suffix ( ( map { $_->[1] } values %KIND ), 'LibraryNotFound' ) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table install
    @{"Math::RiceMath::Thinfilm::Error::${suffix}::ISA"} = ('Math::RiceMath::Thinfilm::Error');
}

for my $name ( qw(status kind kind_name field reason position set), @NUMBERS ) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table install
    *{$name} = sub { return $_[0]{$name} };
}

sub class_for_kind {
    my ( $class, $kind ) = @_;
    return 'Math::RiceMath::Thinfilm::Error::' . ( $KIND{$kind} // $KIND{5} )->[1];
}

# Throw the subclass of a C status code, with the fields of the C detail record.
sub from_detail {
    my ( $class, $detail ) = @_;
    my ( $status, $set ) = @{$detail}{qw(code set)};
    my $kind = $status & 255;
    my %self = (
        status    => $status,
        kind      => $kind,
        kind_name => ( $KIND{$kind} // [ 'unknown' ] )->[0],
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
    die bless {%fields}, ref $class || $class;
}

sub message {
    my ($self) = @_;
    return $self->{message} // join q{: }, $self->{kind_name}, $self->{field} // q{}, $self->{reason} // q{};
}

1;

__END__

=head1 NAME

Math::RiceMath::Thinfilm::Error - Exceptions of Math::RiceMath::Thinfilm

=head1 DESCRIPTION

Every failed call throws an object of this class or of one subclass. The
subclass follows the kind of the C status code: C<InvalidInput>, C<NoValue>,
C<NullPointer>, C<Panic> and C<UnknownError>, each in the namespace
C<Math::RiceMath::Thinfilm::Error::>. C<LibraryNotFound> is thrown when the C
library is missing. The object stringifies to its message.

=head1 METHODS

=over 4

=item B<throw>, B<from_detail>, B<class_for_kind>, B<message> - Throw an object, throw the subclass of a C detail, name the class of a kind, give the text.

=item B<status>, B<kind>, B<kind_name>, B<field>, B<reason>, B<position>, B<set> - The fields of the C detail.

=item B<expected>, B<found>, B<index>, B<expected_value>, B<found_value> - The number fields; undef when the bit in C<set> is not set.

=back

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
