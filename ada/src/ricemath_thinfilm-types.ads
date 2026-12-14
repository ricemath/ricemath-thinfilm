--  The shared input types of the function modules: complex number, polarization, layer.
generic
   type Real is digits <>;
package Ricemath_Thinfilm.Types
  with SPARK_Mode => On
is

   type Complex is record
      Re : Real := 0.0;
      Im : Real := 0.0;
   end record;

   type Polarization is (S, P);

   type Layer is record
      Index     : Complex;
      Thickness : Real := 0.0;
   end record;

end Ricemath_Thinfilm.Types;
