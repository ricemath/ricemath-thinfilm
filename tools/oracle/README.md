# tools/oracle

Python tools that make the fixtures. They need mpmath and numpy: the oracle environment
`ricemath-oracles` of the owner's machine has them. The gate does not run them; it checks their output
with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: route O (the closed form of each relation in mpmath at 60 digits; the transfer matrix of Abeles for a stack), route S (an independent mpmath calculation: the complex Snell angle, the Airy recursion, the reflection series of a slab, a root search for the pseudo dielectric function, the transfer matrix of a quarter-wave stack) and route X (numpy float64 of the textbook forms). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs, with the complex operations of `src/complex.rs`. It sets the tolerance factor `k` of each row. It is not code under test. |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror gives no finite value where the oracle has one, or when an exact row of the mirror differs. |

Run from the repository root (about one minute):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
