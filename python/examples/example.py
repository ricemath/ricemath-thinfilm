"""Print the C example's results; lengths are nanometres and angles are radians."""

import sys

import ricemath_thinfilm as thinfilm

air = complex(1.0, 0.0)
glass = complex(1.5, 0.0)
film = thinfilm.Layer(complex(1.38, 0.0), 99.6)
layers = [thinfilm.Layer(complex(2.4, 0.0), 57.3), film]
s = thinfilm.Polarization.S
p = thinfilm.Polarization.P

sys.stdout.write(f"interface S: {thinfilm.interface_reflectance(s, air, glass, 0.0):.17g}\n")
sys.stdout.write(f"film S: {thinfilm.film_reflectance(s, 1.0, film, glass, 550.0, 0.3):.17g}\n")
sys.stdout.write(f"film P: {thinfilm.film_reflectance(p, 1.0, film, glass, 550.0, 0.3):.17g}\n")
z = thinfilm.stack_reflection(s, 1.0, layers, glass, 550.0, 0.0)
sys.stdout.write(f"stack S: {z.re:.17g} {z.im:.17g}\n")
sys.stdout.write(f"Brewster: {thinfilm.brewster_angle(1.0, 1.5):.17g}\n")
out32 = thinfilm.film_reflectance_f32(s, 1.0, film, glass, 550.0, 0.3)
sys.stdout.write(f"film S f32: {out32:.9g}\n")
try:
    thinfilm.critical_angle(1.0, 1.5)
except thinfilm.NoValueError as error:
    sys.stdout.write(
        f"critical: {error.status} {error.kind} {error.status >> 8} "
        f"{error.kind_name}: {error.reason}\n"
    )
