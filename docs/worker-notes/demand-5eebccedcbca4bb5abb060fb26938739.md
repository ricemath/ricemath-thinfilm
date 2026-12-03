I will inspect the existing Perl documentation change and the reported 451-line budget failure.
I will reduce duplication within the task files while retaining the requested examples and checks.
I will run the focused Perl tests and tools/gate.sh, and leave only authorized changes on disk.
Combined 58 duplicate precision rows; each exported name retains its arguments and result. The dist test passes; locating the installed Perl test dependencies next.
Both focused tests pass (136 assertions) using the existing temporary Perl dependencies; perlcritic passes. The first gate run hit a read-only staticcheck cache; rerunning with writable temporary caches.
The output mutation check correctly fails at Example output line 1. Shortened setup prose adds budget margin; the gate is running with writable caches and existing Perl dependencies.
Finished: tools/gate.sh exits 0 and ends GATE GREEN; all 301 Perl assertions pass. README adds only the requested sentence, and dist checks leave no checkout artifacts.
