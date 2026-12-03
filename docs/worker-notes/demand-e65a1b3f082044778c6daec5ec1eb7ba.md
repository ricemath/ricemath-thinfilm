Start: gate fails since FFI::Platypus::Buffer missing at perl -c example. Plan: inspect gate Perl steps and lib.
Made example.pl load module at runtime (require+import) so perl -c needs no Platypus; updated docs/perl.md block. Running gate.
