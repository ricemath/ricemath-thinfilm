import os
import sys
import warnings

sys.path[:0] = ["python", "tests/python"]
os.environ["RICEMATH_THINFILM_LIB"] = os.path.abspath("target/release/libricemath_thinfilm_capi.so")
import pyrmaththinfilm as p
from uncertain_double import U

print(p.brewster_angle(1.0, 1.5))
x = U(1.0, 0.001)
y = U(1.5, 0.001)
r = p.brewster_angle(x, y)
print(r, r.nominal, r.std_dev)
a = p.brewster_angle(x, 1.5)
print((a - a).std_dev)
with warnings.catch_warnings(record=True) as w:
    warnings.simplefilter("always")
    print(p.critical_angle(U(1.5, 0.001), U(1.0, 0.3)))
    print([str(i.message) for i in w])
for bad in (-1, float("nan"), float("inf")):
    try:
        p.brewster_angle(U(1.0, bad), 1.5)
    except Exception as e:
        print(type(e), e)
try:
    p.stack_reflectance(0, 1.0, [(1.5, U(1, 0.1))], 1.5, 500.0, 0.0)
except Exception as e:
    print(type(e), e)
print(p.ellipsometric_angles(complex(0.3, 0.1), complex(0.5, 0.2)))
print(p.ellipsometric_angles(U(0.3, 0.01), U(0.5, 0.01)))
