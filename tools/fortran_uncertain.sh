#!/usr/bin/env bash
# Build the Fortran binding with gfortran and run the uncertainty tests and the old example.
# Needs the C library: cargo build --release -p ricemath-thinfilm-capi. Run from the repository root.
set -euo pipefail
obj="${RICEMATH_FORTRAN_OBJ:-target/fortran}"
lib="${RICEMATH_CAPI_LIB:-target/release}"
mkdir -p "$obj"
fc="gfortran -ffree-line-length-none -Wall -Wno-unused-dummy-argument -std=f2018 -J $obj"
for f in fortran/src/ricemath_thinfilm_c.f90 fortran/src/ricemath_thinfilm.f90 \
  fortran/src/ricemath_thinfilm_uncertain_c.f90 fortran/src/ricemath_thinfilm_uncertain.f90 \
  fortran/test/uncertain_dispatch.f90; do
  $fc -c "$f" -o "$obj/$(basename "$f" .f90).o"
done
$fc -c fortran/example/brewster.f90 -o "$obj/brewster.o"
$fc -c fortran/test/check_uncertain.f90 -o "$obj/check_uncertain.o"
objs="$obj/ricemath_thinfilm_c.o $obj/ricemath_thinfilm.o $obj/ricemath_thinfilm_uncertain_c.o $obj/ricemath_thinfilm_uncertain.o"
$fc "$obj/brewster.o" $objs -L"$lib" -lricemath_thinfilm_capi -o export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
"$obj/brewster"
$fc "$obj/check_uncertain.o" "$obj/uncertain_dispatch.o" $objs -L"$lib" -lricemath_thinfilm_capi -o "$obj/check_uncertain"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
"$obj/brewster"
"$obj/check_uncertain"
