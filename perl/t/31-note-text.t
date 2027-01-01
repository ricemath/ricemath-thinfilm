package main;

use strict;
use warnings;

use FindBin qw($Bin);
use lib "$Bin/../lib";
use Test2::V0;
use Math::RiceMath::Thinfilm qw(uncertain_note_text);

# Given C note kinds and input positions, the lookup preserves the C text.
my $near = 'near_limit: the two-standard-deviation interval of an input reaches a limit or seam';
my $unavailable = 'unavailable: a jump at a seam leaves this output without a finite uncertainty';
for my $position ( 0, 1, 63 ) {
    is( uncertain_note_text( 256 * $position ),     'ok',         'no note' );
    is( uncertain_note_text( 256 * $position + 1 ), $near,        'near limit' );
    is( uncertain_note_text( 256 * $position + 2 ), $unavailable, 'unavailable' );
}
is( uncertain_note_text(3),              'unknown note', 'unknown kind' );
is( uncertain_note_text(-1),             'unknown note', 'negative code' );
is( uncertain_note_text(-2_147_483_648), 'ok',           'minimum int32' );
is( uncertain_note_text(2_147_483_647),  'unknown note', 'maximum int32' );
for my $bad ( undef, [], 'word', 'NaN', 'Inf', 0.5, 2_147_483_648, -2_147_483_649 ) {
    like( dies { uncertain_note_text($bad) }, qr/note.*int32/xms, 'invalid note' );
}
like( dies { uncertain_note_text() },       qr/takes\s1\sargument/xms, 'missing note' );
like( dies { uncertain_note_text( 1, 2 ) }, qr/takes\s1\sargument/xms, 'extra note' );

done_testing();

1;
