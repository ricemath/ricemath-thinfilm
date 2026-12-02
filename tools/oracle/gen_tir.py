"""Generate total-internal-reflection rows independently with mpmath and numpy."""
import argparse
import datetime
import math
from pathlib import Path

import mpmath as mp
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
HEAD = "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx\n"

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    args = parser.parse_args()
    rows = [[], []]
    mp.mp.dps = 60
    pairs = [(1.5, 1.0), (2.4, 1.46), (4.0, 1.5)]
    for typ, eps in enumerate((2**-52, 2**-23)):
        for n1,n2 in pairs:
            critical=math.asin(n2/n1)
            for j in range(12):
                angle=critical+ (math.pi/2-1e-6-critical)*(j+1)/13
                aa=(n1,n2,angle)
                n=mp.mpf(n2)/n1; sn=mp.sin(angle); cs=mp.cos(angle); w=mp.sqrt(sn*sn-n*n)
                s=-2*mp.atan2(w,cs); p0=2*mp.atan2(w,n*n*cs); p=p0-mp.pi if p0<mp.pi else p0-3*mp.pi
                vals={"tir_phase_shifts":(s,p),"tir_phase_difference":(p-s,),"penetration_depth":(mp.mpf(550)/(2*mp.pi*n1*w),)}
                for fn, outs in vals.items():
                    for variant, out in enumerate(outs):
                        if fn=="tir_phase_shifts":
                            rr=complex(np.sqrt((n1*np.cos(angle)+0j)**2-(n2*n2-n1*n1*np.sin(angle)**2)))
                            # X independently uses complex Fresnel equations.
                            qi=n1*math.cos(angle); qt=1j*math.sqrt(n1*n1*math.sin(angle)**2-n2*n2)
                            if variant==0: r=(qi-qt)/(qi+qt)
                            else: r=(n2*n2*qi-n1*n1*qt)/(n2*n2*qi+n1*n1*qt)
                            x=float(np.angle(r))
                        elif fn=="tir_phase_difference": x=None
                        else: x=float(550/(2*np.pi*n1*np.sqrt(n1*n1*np.sin(angle)**2-n2*n2)))
                        o=float(out); scale=max(abs(o),1e-300); k=64
                        rows[typ].append(f"{fn}\t{'s' if variant==0 else 'p'}\t"+";".join(map(str,aa+(550.0,) if fn=="penetration_depth" else aa))+f"\t-\t{o:.17g}\t{mp.nstr(out,35)}\t{scale:.17g}\t{k}\t{'-' if x is None else format(x,'.17g')}\n")
        for bad in [(1.5,1.0,0.4),(1.0,1.5,0.7)]:
            rows[typ].append(f"tir_phase_shifts\ts\t{bad[0]};{bad[1]};{bad[2]}\tNoValue\t-\t-\t-\t-\t-\n")
    for suffix, content in zip(("", "_f32"), rows):
        eps="2^-52" if not suffix else "2^-23"
        head=f"# generator: tools/oracle/gen_tir.py 1.0; python 3.14.4; mpmath {mp.__version__}; numpy {np.__version__}; date {args.date}; 60 digits\n# eps = {eps}; route O bound: k * eps * scale; route X: numpy float64 complex Fresnel/decay\n"+HEAD
        path=ROOT/"tests"/"data"/f"tir{suffix}.tsv"; path.write_text(head+"".join(content))
if __name__ == "__main__": main()
