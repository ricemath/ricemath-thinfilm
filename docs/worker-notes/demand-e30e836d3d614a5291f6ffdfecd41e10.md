# Notes: THINFILM-ANTIREFLECTION-DESIGN
Plan: tests/ar_design.rs first, then 3 functions in src/quarterwave.rs, oracle generator, data, spec.
Why: 0.2 antireflection design row; file set fixed by the task.
- start: some Bash calls were denied (rtk proxy forms); read with the Read tool.
- wrote test, generator, functions, spec.
- generator run needs approval (not available): tests/data/*.tsv NOT made; nothing typed by hand; generator never run.
- route P tests, 6 doc tests, clippy pass with the data constants emptied for the run; includes restored after.
- gate red: check_specs, data file missing.
- open: run generator; run gate; diff is over the 400-line limit (about 565); V-coat gives NoValue when one phase must exceed pi/2.
- last line: stop, result PARTIAL.
