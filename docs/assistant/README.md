# Assistant discovery

`functions.json` describes the 58 plain public functions of `pyrmaththinfilm`.
Each function occupies one JSON line to keep its arguments, units and example together.
`questions.tsv` exercises 50 questions across every group with the MCP word ranking.
The packaged `assistant.json` is byte identical to this catalogue.

Descriptions and units come from `docs/pages/functions.md`, `docs/python.md` and `spec/`.
The `source` field follows `docs/bibliography/functions.toml`: `derivation` and `definition`
retain those categories, and other entries name the work key. A work key does not assert
that its text was read; the register retains the read status and missing citations.
`forms` lists Python call names, currently the `_f32` alternatives. Uncertainty dispatch
uses the plain Python call, rather than separate `_u` or `_propagate` functions.
Spreadsheet aliases use the existing `THINFILM` namespace and uppercase registration names.

Angles use radians. All lengths in a call use one caller chosen length unit; no conversion
is performed. `mixed` means a layer record contains both an index with unit `1` and a length.
Relative colour weights share a scale that cancels in the normalization; no CIE tables are
provided. Record outputs are objects of their fields; array outputs retain their order.
`whole_task` marks calls that answer an end user question directly; false marks intermediate
wave components, conversions and cascade building blocks.

Generate examples and synchronize the package copy with:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmaththinfilm --write
```

Set `RICEMATH_THINFILM_LIB` to the compiled C library when it is outside the default
`target/release` directory. Example results come from the package; they are checked
for drift, and are separate from the independent numerical oracle fixtures.
For example, equal-energy caller weights for a perfect reflector give X = Y = Z = 100;
a quarter-wave layer with index 1.5 at wavelength 600 has thickness 100 in that length unit.
The absorption examples use absorbing layers so that the result expresses a physical loss.

Run `--self-test` to prove that missing entries, wrong example results and unfindable questions
are rejected, then run with no option to check all entries and questions. Improve descriptions
or aliases if a natural question misses its function in the first three.
`node --test tests/assistant.test.mjs` also opens the package resource through
`importlib.resources.files`. Set `ASSISTANT_PYTHON` to the Python executable of a virtual
environment with the wheel installed to prove the installed resource; the gate does this.
