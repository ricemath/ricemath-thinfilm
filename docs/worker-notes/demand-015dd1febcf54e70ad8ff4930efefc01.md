I will fix the two reported refurb findings in the plain-words checker.
I will inspect the existing page text and gate integration before changing them.
I will run focused checker and lint steps; the full gate is reserved for the factory.
Reproduced FURB109 and FURB115, then replaced the temporary list with a tuple and the empty-list comparison with a truth check.
Focused checks passed: refurb, Ruff, plain-words checker and its self-test, page checks and their self-test, and the isolated plain-words gate step.
Final check: all 28 required sections meet the word, sentence and opening-verb limits; the checker covers 71 pages. Full gate remains for the factory, as required.
