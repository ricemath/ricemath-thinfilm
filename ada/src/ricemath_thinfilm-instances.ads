--  The instances of the generic function packages for Float (f32) and Long_Float (f64).

with Ricemath_Thinfilm.Angles;
with Ricemath_Thinfilm.Color;
with Ricemath_Thinfilm.Film;
with Ricemath_Thinfilm.Incoherent;
with Ricemath_Thinfilm.Plane_Interface;
with Ricemath_Thinfilm.Quarterwave;
with Ricemath_Thinfilm.Stack;
with Ricemath_Thinfilm.Ellipsometry;

package Ricemath_Thinfilm.Instances
  with SPARK_Mode => Off  --  the generic packages use float arithmetic
is

   package Angles_Float is new Ricemath_Thinfilm.Angles (Float);
   package Angles_Long_Float is new Ricemath_Thinfilm.Angles (Long_Float);
   package Color_Float is new Ricemath_Thinfilm.Color (Float);
   package Color_Long_Float is new Ricemath_Thinfilm.Color (Long_Float);
   package Plane_Float is new Ricemath_Thinfilm.Plane_Interface (Float);
   package Plane_Long_Float is new
     Ricemath_Thinfilm.Plane_Interface (Long_Float);
   package Film_Float is new Ricemath_Thinfilm.Film (Plane_Float);
   package Film_Long_Float is new Ricemath_Thinfilm.Film (Plane_Long_Float);
   package Incoherent_Float is new Ricemath_Thinfilm.Incoherent (Plane_Float);
   package Incoherent_Long_Float is new
     Ricemath_Thinfilm.Incoherent (Plane_Long_Float);
   package Quarterwave_Float is new
     Ricemath_Thinfilm.Quarterwave (Plane_Float);
   package Quarterwave_Long_Float is new
     Ricemath_Thinfilm.Quarterwave (Plane_Long_Float);

   package Stack_Float is new Ricemath_Thinfilm.Stack (Plane_Float);
   package Stack_Long_Float is new Ricemath_Thinfilm.Stack (Plane_Long_Float);

   package Ellipsometry_Float is new
     Ricemath_Thinfilm.Ellipsometry (Plane_Float);
   package Ellipsometry_Long_Float is new
     Ricemath_Thinfilm.Ellipsometry (Plane_Long_Float);

end Ricemath_Thinfilm.Instances;
