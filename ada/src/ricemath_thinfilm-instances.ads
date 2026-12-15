--  The instances of the generic function packages for Float (f32) and Long_Float (f64).

with Ricemath_Thinfilm.Angles;
with Ricemath_Thinfilm.Color;

package Ricemath_Thinfilm.Instances
  with SPARK_Mode => Off  --  the generic packages use float arithmetic
is

   package Angles_Float is new Ricemath_Thinfilm.Angles (Float);
   package Angles_Long_Float is new Ricemath_Thinfilm.Angles (Long_Float);
   package Color_Float is new Ricemath_Thinfilm.Color (Float);
   package Color_Long_Float is new Ricemath_Thinfilm.Color (Long_Float);

end Ricemath_Thinfilm.Instances;
