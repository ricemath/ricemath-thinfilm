Implement the Perl documentation row within its named paths.
Read the plan, public Perl API, and existing binding documents before writing the example.
Add executable documentation and isolated distribution checks, then run focused tests and the gate.
Keep generated distribution artifacts outside the checkout and leave git writes to the launcher.

Focused tests written first: distribution test fails on the missing example and manifest entries; documentation test currently cannot load the absent FFI::Platypus dependency. Next add the example and document, then inspect available local test tools.
Located already installed Perl dependencies and lint tools in a local temporary dependency prefix; no network needed. Confirmed the documentation test fails because docs/perl.md is absent; distribution checks now pass after adding the example and manifest entries.
