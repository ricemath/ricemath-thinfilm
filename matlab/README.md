# MATLAB and Octave

The `ricemath.thinfilm` package calls the C library through a MEX gateway.
Add `matlab/src`, `matlab/generated` and the compiled MEX folder to the path.
Read the [MATLAB guide](../docs/matlab.md) for numerical functions and installation.

`ricemath.thinfilm.uncertain_note_text(note)` returns the C description of a signed
32-bit note code. The low byte selects `ok`, a `near_limit` or `unavailable`
description, or `unknown note`. The encoded input position does not affect the text.
Invalid codes raise `ricemath:thinfilm:arguments`.

```matlab
text = ricemath.thinfilm.uncertain_note_text(0); % 'ok'
```
