# Math::RiceMath::Thinfilm

Calculate thin-film reflection, transmission, absorption, and colour in Perl.
This module uses FFI::Platypus and Perl 5.20 or newer.

Download and extract a C archive from the
[releases page](https://github.com/ricemath/ricemath-thinfilm/releases).
Set `RICEMATH_THINFILM_LIB` to its full shared library path.
Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.
Install with `cpanm Math::RiceMath::Thinfilm`.

```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(brewster_angle);
printf "Brewster angle: %.6f rad\n", brewster_angle(1.0, 1.5);
```

Read the [Perl API guide](https://github.com/ricemath/ricemath-thinfilm/blob/HEAD/docs/perl.md).
See `LICENSE` for the MIT OR Apache-2.0 terms and notices.

`uncertain_note_text($note)` returns the C description of a signed 32-bit note
code. Import it from `Math::RiceMath::Thinfilm`. The low byte selects `ok`, a
`near_limit` or `unavailable` description, or `unknown note`; the input position
in the upper bits does not affect the text. Invalid codes die before the C call.
