import {readFileSync} from 'node:fs';
import {load, ThinfilmError} from './thinfilm.js';

const m = await load(readFileSync(process.argv[2]));
const air = {re: 1, im: 0};
const glass = {re: 1.5, im: 0};
console.log('version', m.version);
console.log('brewsterAngle', m.f64.brewsterAngle(1, 1.5));
console.log('normalIndex', JSON.stringify(m.f64.normalIndex(glass, 0)));
console.log('interfaceReflectance', m.f64.interfaceReflectance(0, air, glass, 0));
console.log('quarterWaveThickness', m.f64.quarterWaveThickness(1.38, 550, 0));
console.log('cielch', JSON.stringify(m.f32.cielch([50, 20, -30])));
try {
  m.f64.brewsterAngle(-1, 1.5);
} catch (e) {
  if (!(e instanceof ThinfilmError)) throw e;
  console.log('error', e.status, e.code, e.input, e.reason);
}
