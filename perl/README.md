# Math::RiceMath::Thinfilm

Calculate thin-film reflection, transmission, absorption, and colour in Perl.
This module calls the RiceMath C library through FFI::Platypus.
Perl 5.20 or newer is required.

Download the C archive for your system from the
[releases page](https://github.com/ricemath/ricemath-thinfilm/releases).
Extract the archive.
Set `RICEMATH_THINFILM_LIB` to the full path of its shared library.
Use the `.so` file on Linux, the `.dylib` file on macOS, or the `.dll` file on Windows.

Install the Perl module:

```sh
cpanm Math::RiceMath::Thinfilm
```

Run this Perl program:

```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(brewster_angle);

printf "Brewster angle: %.6f rad\n", brewster_angle(1.0, 1.5);
```

Without an explicit path, discovery checks optional Alien::RiceMath first.
It then checks installed share directories and optional FFI::CheckLib.
It next checks library environment paths and standard library directories.
It checks the repository release build last.
Neither optional module is required.
No native library is downloaded during a build or test.

Read the [Perl API guide](https://github.com/ricemath/ricemath-thinfilm/blob/HEAD/docs/perl.md).
The licence is MIT OR Apache-2.0.
See `LICENSE` for both licences and the notices.
