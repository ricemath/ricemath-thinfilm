# @ricemath/thinfilm

Thin-film optics (Fresnel coefficients, film and stack reflectance, ellipsometry, colour) in
WebAssembly. The JavaScript wrapper computes nothing; every value comes from the packaged
`thinfilm.wasm` module, built from the Rust crate `ricemath-thinfilm`. Node 22 or later, or a browser.

```sh
npm install @ricemath/thinfilm
```

```js
import {load, ThinfilmError} from '@ricemath/thinfilm';

const m = await load(); // no argument: loads the packaged thinfilm.wasm
console.log(m.version);
console.log(m.f64.brewsterAngle(1, 1.5));
try {
  m.f64.brewsterAngle(-1, 1.5);
} catch (e) {
  if (e instanceof ThinfilmError) console.log(e.code, e.input);
}
```

`load(bytes)` still accepts an `ArrayBuffer`, a typed-array view or a compiled `WebAssembly.Module`.
All members, arguments and errors are described in
[docs/wasm.md](https://github.com/ricemath/ricemath-thinfilm-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
