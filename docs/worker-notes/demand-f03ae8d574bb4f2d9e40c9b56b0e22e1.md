I will inspect the Perl distribution workflow checks, current install docs, and tag conventions.
I will add the CPAN workflow, update the Perl and README install text, and test the workflow contract.
I will keep changes within the assigned paths and run focused Perl checks plus the repository gate if possible.
The workflow and docs are in place; the first focused Perl run failed because FFI::Platypus was not on this shell's include path.
Next I will use the gate's PERL5LIB setting, fix any test or lint findings, then run the gate.
The focused run found three regex assertions that failed because extended-regex mode discarded literal spaces.
I removed that mode and will rerun the focused suite and Perl style checks.
The repo-only workflow assertions now pass in the packaged-distribution test as well as the checkout.
I replaced the complex regexes with literal checks and will run Perl lint, the Perl suite, and the full gate.
