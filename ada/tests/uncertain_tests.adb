with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Ricemath_Thinfilm.Instances;

package body Uncertain_Tests is

   use AUnit.Assertions;
   use Ricemath_Thinfilm;
   use type Interfaces.Unsigned_64;

   package A renames Ricemath_Thinfilm.Instances.Angles_Long_Float;
   package Q renames Ricemath_Thinfilm.Instances.Quarterwave_Long_Float;
   package I renames Ricemath_Thinfilm.Instances.Incoherent_Long_Float;
   package F renames Ricemath_Thinfilm.Instances.Film_Long_Float;
   package E renames Ricemath_Thinfilm.Instances.Ellipsometry_Long_Float;
   package PL renames Ricemath_Thinfilm.Instances.Plane_Long_Float;
   package AF renames Ricemath_Thinfilm.Instances.Angles_Float;

   Reference : constant String := "tests/data/uncertain_reference.tsv";

   type Numbers is array (1 .. 4) of Long_Float;

   --  The numbers of a field that holds numbers separated by semicolons.
   procedure Split (Field : String; Count : out Natural; Item : out Numbers) is
      Start      : Positive := Field'First;
      Ok, Absent : Boolean;
   begin
      Count := 0;
      Item := [others => 0.0];
      for I in Field'First .. Field'Last + 1 loop
         if I > Field'Last or else Field (I) = ';' then
            Count := Count + 1;
            Fixture_Reader.Parse_Number
              (Field (Start .. I - 1), Item (Count), Absent, Ok);
            Assert (Ok, "number in the reference table: " & Field);
            Start := I + 1;
         end if;
      end loop;
   end Split;

   function Near (X, Y : Long_Float) return Boolean
   is (abs (X - Y) <= 1.0e-9 * (abs Y + 1.0e-3));

   function M (V, U : Long_Float) return A.Measured
   is (Value => V, Std_Dev => U);

   function Of_Row (N, U : Numbers; I : Positive) return A.Measured
   is (Value => N (I), Std_Dev => U (I));

   function Wanted (Name : String) return Boolean
   is (Name in "brewster_angle" | "critical_angle" | "refraction_angle"
             | "tir_phase_shifts" | "tir_phase_difference"
             | "penetration_depth");

   --  Runs the uncertain overload named Name on one row and checks it against the row.
   procedure Check_Row (Name : String; Comp : String; V, U, G, W : Numbers) is
      Item  : A.Output;
      Gr    : A.Gradient;
      Plain : A.Result;
      I1    : constant A.Measured := Of_Row (V, U, 1);
      I2    : constant A.Measured := Of_Row (V, U, 2);
      I3    : constant A.Measured := Of_Row (V, U, 3);
      I4    : constant A.Measured := Of_Row (V, U, 4);

      procedure Take (R : A.Measured_Result; P : A.Result) is
      begin
         Assert (R.Ok, Name);
         Item := R.Item;
         Gr := R.Grad;
         Plain := P;
      end Take;
   begin
      if Name = "brewster_angle" then
         Take (A.Brewster_Angle (I1, I2), A.Brewster_Angle (V (1), V (2)));
      elsif Name = "critical_angle" then
         Take (A.Critical_Angle (I1, I2), A.Critical_Angle (V (1), V (2)));
      elsif Name = "refraction_angle" then
         Take
           (A.Refraction_Angle (I1, I2, I3),
            A.Refraction_Angle (V (1), V (2), V (3)));
      elsif Name = "tir_phase_difference" then
         Take
           (A.Tir_Phase_Difference (I1, I2, I3),
            A.Tir_Phase_Difference (V (1), V (2), V (3)));
      elsif Name = "penetration_depth" then
         Take
           (A.Penetration_Depth (I1, I2, I3, I4),
            A.Penetration_Depth (V (1), V (2), V (3), V (4)));
      else
         declare
            Row : constant Positive := (if Comp = "1" then 2 else 1);
            R   : constant A.Pair_Measured_Result :=
              A.Tir_Phase_Shifts (I1, I2, I3);
            P   : constant A.Pair_Result :=
              A.Tir_Phase_Shifts (V (1), V (2), V (3));
         begin
            Assert (R.Ok and then P.Ok, Name);
            Item := R.Items (Row);
            Gr := R.Grads (Row);
            Plain := (Ok => True, Value => P.Value (Row));
         end;
      end if;
      Assert (Plain.Ok, Name & ": plain call");
      Assert
        (Fixture_Reader.Bits (A.Value (Item))
         = Fixture_Reader.Bits (Plain.Value),
         Name & ": value has the bits of the plain result");
      Assert (Near (A.Std_Dev (Item), W (1)), Name & ": std_dev");
      for I in 1 .. 4 loop
         if G (I) /= 0.0 or else I <= 2 then
            Assert (Near (Gr (I), G (I)), Name & ": gradient" & I'Image);
         end if;
      end loop;
   end Check_Row;

   procedure Test_Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for I in Line'Range loop
                  if Line (I) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := I;
                  end if;
               end loop;
               Assert (K = 7, "eight columns in the reference table");
               declare
                  Name : constant String := Line (Line'First .. Tab (1) - 1);
                  Comp : constant String := Line (Tab (1) + 1 .. Tab (2) - 1);
                  Rho  : constant String := Line (Tab (5) + 1 .. Tab (6) - 1);
                  V, U, G, W : Numbers;
                  N, Dummy   : Natural;
               begin
                  if Rho = "0.0" and then Wanted (Name) then
                     Split (Line (Tab (3) + 1 .. Tab (4) - 1), N, V);
                     Split (Line (Tab (4) + 1 .. Tab (5) - 1), Dummy, U);
                     Split (Line (Tab (6) + 1 .. Tab (7) - 1), Dummy, G);
                     Split (Line (Tab (7) + 1 .. Line'Last), Dummy, W);
                     Seen := Seen + 1;
                     Check_Row (Name, Comp, V, U, G, W);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 6, "rows of the angles group were checked");
   end Test_Reference;

   procedure Test_Near_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant A.Measured_Result :=
        A.Brewster_Angle (M (0.001, 0.001), M (1.5, 0.001));
      C : constant A.Measured_Result :=
        A.Critical_Angle (M (1.5, 0.001), M (1.4995, 0.001));
   begin
      Assert (R.Ok, "near a limit is not an error");
      Assert
        (A.Image (A.Note_Of (R.Item)) = "near_limit: incident",
         "image names the input");
      Assert (C.Ok, "near a corner is not an error");
      Assert
        (Ada.Strings.Fixed.Index (A.Image (A.Note_Of (C.Item)), "near_limit")
         = 1,
         "corner gives near_limit");
      Assert (A.Std_Dev (R.Item) > 0.0, "the full result is returned");
   end Test_Near_Limit;

   function Names_Std (U : Long_Float) return Boolean is
      R : constant A.Measured_Result :=
        A.Brewster_Angle (M (1.0, 0.1), M (1.5, U));
   begin
      return
        not R.Ok
        and then Ada.Strings.Fixed.Index (Display (R.Failure), "std_dev") > 0;
   end Names_Std;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Zero : constant Long_Float := Long_Float'Value ("0.0");
      Inf  : constant Long_Float := 1.0 / Zero;
      Nan  : constant Long_Float := Zero * Inf;
   begin
      Assert (Names_Std (-1.0), "negative std_dev");
      Assert (Names_Std (Inf), "infinite std_dev");
      Assert (Names_Std (Nan), "NaN std_dev");
      declare
         R : constant A.Measured_Result :=
           A.Brewster_Angle (M (-1.0, 0.1), M (1.5, 0.1));
      begin
         Assert
           (not R.Ok
            and then Display (R.Failure)
                     = "invalid input incident: must be greater than 0",
            "nominal outside the range is the plain error");
      end;
      declare
         R : constant A.Measured_Result :=
           A.Critical_Angle (M (1.0, 0.0), M (1.5, 0.0));
      begin
         Assert
           (not R.Ok and then R.Failure.Kind = No_Value,
            "no total internal reflection");
      end;
      declare
         R : constant A.Measured_Result :=
           A.Brewster_Angle (M (1.0, 0.0), M (1.5, 0.0));
      begin
         Assert
           (R.Ok and then A.Std_Dev (R.Item) = 0.0,
            "exact inputs give std_dev 0");
         Assert (A.Image (A.Note_Of (R.Item)) = "clear", "no note");
      end;
   end Test_Errors;

   procedure Test_Unavailable (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Good   : constant A.Output := A.Make_Output (1.0, 0.5);
      Gone   : constant A.Output := A.Make_Unavailable ("jump across a seam");
      Raised : Boolean := False;
      X      : Long_Float;
   begin
      begin
         X := A.Value (Gone);
         Assert (X /= X, "unreachable");
      exception
         when A.Unavailable_Output =>
            Raised := True;
      end;
      Assert (Raised, "reading an unavailable output raises");
      Assert
        (A.Image (A.Note_Of (Gone)) = "unavailable: jump across a seam",
         "note gives the reason");
      Assert
        (A.Value (Good) = 1.0 and then A.Std_Dev (Good) = 0.5,
         "the other output is normal");
   end Test_Unavailable;

   procedure Test_Literals (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      P  : constant A.Result := A.Brewster_Angle (1.0, 1.5);
      Pf : constant AF.Result := AF.Brewster_Angle (1.0, 1.5);
      Q  : constant A.Pair_Result := A.Tir_Phase_Shifts (1.5, 1.0, 1.2);
      U  : constant A.Measured_Result :=
        A.Brewster_Angle ((1.0, 0.001), (1.5, 0.001));
   begin
      Assert
        (P.Ok and then Pf.Ok and then Q.Ok,
         "plain literal calls compile and run");
      Assert
        (U.Ok
         and then Fixture_Reader.Bits (A.Value (U.Item))
                  = Fixture_Reader.Bits (P.Value),
         "uncertain value has the bits of the plain value");
   end Test_Literals;

   function MQ (V, U : Long_Float) return Q.Measured
   is (Value => V, Std_Dev => U);

   --  Rows of the reference table for the quarter-wave group, with rho 0 and rho 0.4.
   procedure Test_Quarterwave_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for I in Line'Range loop
                  if Line (I) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := I;
                  end if;
               end loop;
               declare
                  Name : constant String := Line (Line'First .. Tab (1) - 1);
                  Rho  : constant String := Line (Tab (5) + 1 .. Tab (6) - 1);
                  V, U, G, W : Numbers;
                  N, Dummy   : Natural;
                  R    : Q.Measured_Result;
                  P    : Q.Result;
                  Rh   : Long_Float;
                  Ok   : Boolean;
                  Ab   : Boolean;
               begin
                  if Name in "ideal_ar_index" | "bragg_bandwidth"
                    | "bragg_reflectance" | "quarter_wave_ar_reflectance"
                    | "quarter_wave_thickness"
                  then
                     Split (Line (Tab (3) + 1 .. Tab (4) - 1), N, V);
                     Split (Line (Tab (4) + 1 .. Tab (5) - 1), Dummy, U);
                     Split (Line (Tab (6) + 1 .. Tab (7) - 1), Dummy, G);
                     Split (Line (Tab (7) + 1 .. Line'Last), Dummy, W);
                     Fixture_Reader.Parse_Number (Rho, Rh, Ab, Ok);
                     Assert (Ok, "rho");
                     Seen := Seen + 1;
                     if Name = "ideal_ar_index" then
                        R := Q.Ideal_Ar_Index (MQ (V (1), U (1)), MQ (V (2), U (2)), Rh);
                        P := Q.Ideal_Ar_Index (V (1), V (2));
                     elsif Name = "bragg_bandwidth" then
                        R := Q.Bragg_Bandwidth (MQ (V (1), U (1)), MQ (V (2), U (2)), Rh);
                        P := Q.Bragg_Bandwidth (V (1), V (2));
                     elsif Name = "quarter_wave_ar_reflectance" then
                        R := Q.Quarter_Wave_Ar_Reflectance
                          (MQ (V (1), U (1)), MQ (V (2), U (2)), MQ (V (3), U (3)), Rh);
                        P := Q.Quarter_Wave_Ar_Reflectance (V (1), V (2), V (3));
                     elsif Name = "quarter_wave_thickness" then
                        R := Q.Quarter_Wave_Thickness
                          (MQ (V (1), U (1)), MQ (V (2), U (2)), MQ (V (3), U (3)), Rh);
                        P := Q.Quarter_Wave_Thickness (V (1), V (2), V (3));
                     else
                        R :=
                          Q.Bragg_Reflectance
                            (MQ (V (1), U (1)), MQ (V (2), U (2)), 4,
                             MQ (V (3), U (3)), MQ (V (4), U (4)), Rh);
                        P := Q.Bragg_Reflectance (V (1), V (2), 4, V (3), V (4));
                     end if;
                     Assert (R.Ok and then P.Ok, Name);
                     Assert
                       (Fixture_Reader.Bits (Q.Ang.Value (R.Item))
                        = Fixture_Reader.Bits (P.Value),
                        Name & ": value has the bits of the plain result");
                     Assert
                       (Near (Q.Ang.Std_Dev (R.Item), W (1)), Name & ": std_dev");
                     for I in 1 .. N loop
                        Assert (Near (R.Grad (I), G (I)), Name & ": gradient");
                     end loop;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 6, "rows of the quarter-wave group were checked");
   end Test_Quarterwave_Reference;

   procedure Test_Quarterwave_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type Q.Ang.Note_Kind;
      Near_Zero : constant Q.Measured_Result :=
        Q.Ideal_Ar_Index (MQ (0.001, 0.001), MQ (2.0, 0.001));
      Seam      : constant Q.Measured_Result :=
        Q.Bragg_Bandwidth (MQ (1.5, 0.001), MQ (1.5, 0.001));
      Bad       : constant Q.Measured_Result :=
        Q.Ideal_Ar_Index (MQ (1.0, -1.0), MQ (2.0, 0.0));
      Bad_Rho   : constant Q.Measured_Result :=
        Q.Ideal_Ar_Index (MQ (1.0, 0.1), MQ (2.0, 0.1), 1.5);
   begin
      Assert
        (Near_Zero.Ok
         and then Q.Ang.Note_Of (Near_Zero.Item).Kind = Q.Ang.Near_Limit,
         "near limit note of an index near 0");
      Assert
        (Seam.Ok and then Q.Ang.Image (Q.Ang.Note_Of (Seam.Item)) = "near_limit: high",
         "seam note of the bandwidth");
      Assert (not Bad.Ok, "negative std_dev is an error");
      Assert (not Bad_Rho.Ok, "bad correlation is an error");
   end Test_Quarterwave_Special;

   --  Cascade forms: 5 or 6 inputs, so they have their own reader of the table.
   type Six is array (1 .. 6) of Long_Float;

   procedure Split6 (Field : String; Count : out Natural; Item : out Six) is
      Start      : Positive := Field'First;
      Ok, Absent : Boolean;
   begin
      Count := 0;
      Item := [others => 0.0];
      for K in Field'First .. Field'Last + 1 loop
         if K > Field'Last or else Field (K) = ';' then
            Count := Count + 1;
            Fixture_Reader.Parse_Number
              (Field (Start .. K - 1), Item (Count), Absent, Ok);
            Assert (Ok, "number in the reference table: " & Field);
            Start := K + 1;
         end if;
      end loop;
   end Split6;

   function MP (V, U : Long_Float) return I.Measured
   is (Value => V, Std_Dev => U);

   procedure Check_Cascade
     (Name : String; V, U, G : Six; Rho, W : Long_Float)
   is
      R     : I.Cascade_Measured_Result;
      Plain : I.Result;
      N     : constant Positive := (if Name = "cascade_reflectance" then 6 else 5);
   begin
      if N = 6 then
         R :=
           I.Cascade_Reflectance
             (MP (V (1), U (1)), MP (V (2), U (2)), MP (V (3), U (3)),
              MP (V (4), U (4)), MP (V (5), U (5)), MP (V (6), U (6)), Rho);
         Plain :=
           I.Cascade_Reflectance (V (1), V (2), V (3), V (4), V (5), V (6));
      else
         R :=
           I.Cascade_Transmittance
             (MP (V (1), U (1)), MP (V (2), U (2)), MP (V (3), U (3)),
              MP (V (4), U (4)), MP (V (5), U (5)), Rho);
         Plain :=
           I.Cascade_Transmittance (V (1), V (2), V (3), V (4), V (5));
      end if;
      Assert (R.Ok and then Plain.Ok, Name & ": calls succeed");
      Assert
        (Fixture_Reader.Bits (I.Ang.Value (R.Item))
         = Fixture_Reader.Bits (Plain.Value),
         Name & ": value has the bits of the plain result");
      Assert (Near (I.Ang.Std_Dev (R.Item), W), Name & ": std_dev");
      for K in 1 .. N loop
         Assert (Near (R.Grad (K), G (K)), Name & ": gradient" & K'Image);
      end loop;
   end Check_Cascade;

   procedure Test_Cascade_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               declare
                  Name : constant String := Line (Line'First .. Tab (1) - 1);
                  V, U, G    : Six;
                  Wv         : Six;
                  Rv         : Six;
                  Dummy      : Natural;
               begin
                  if Name in "cascade_reflectance" | "cascade_transmittance"
                  then
                     Split6 (Line (Tab (3) + 1 .. Tab (4) - 1), Dummy, V);
                     Split6 (Line (Tab (4) + 1 .. Tab (5) - 1), Dummy, U);
                     Split6 (Line (Tab (5) + 1 .. Tab (6) - 1), Dummy, Rv);
                     Split6 (Line (Tab (6) + 1 .. Tab (7) - 1), Dummy, G);
                     Split6 (Line (Tab (7) + 1 .. Line'Last), Dummy, Wv);
                     Seen := Seen + 1;
                     Check_Cascade (Name, V, U, G, Rv (1), Wv (1));
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 4, "rows of the cascade group were checked");
   end Test_Cascade_Reference;

   type Five is array (1 .. 5) of Long_Float;

   procedure Test_Internal_Transmittance
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Base  : constant Five :=
        [1.5, 0.002, 1000.0, 0.2, 550.0];
      Sd    : constant Five :=
        [0.01, 0.0005, 5.0, 0.01, 2.0];
      Plain : constant I.Result :=
        I.Internal_Transmittance
          ((Index => (Re => 1.5, Im => 0.002), Thickness => 1000.0), 0.2, 550.0);

      function Run (V : Five; Rho : Long_Float) return I.Internal_Measured_Result
      is (I.Internal_Transmittance
            ((MP (V (1), Sd (1)), MP (V (2), Sd (2)), MP (V (3), Sd (3))),
             MP (V (4), Sd (4)),
             MP (V (5), Sd (5)),
             Rho));
      R0    : constant I.Internal_Measured_Result := Run (Base, 0.0);
      R4    : constant I.Internal_Measured_Result := Run (Base, 0.4);
   begin
      Assert (R0.Ok and then R4.Ok and then Plain.Ok, "calls succeed");
      Assert
        (Fixture_Reader.Bits (I.Ang.Value (R0.Item))
         = Fixture_Reader.Bits (Plain.Value),
         "the value has the bits of the plain result");
      for K in 1 .. 5 loop
         declare
            H  : constant Long_Float := 1.0E-6 * Base (K);
            Up : Five := Base;
            Dn : Five := Base;
            Fu : Long_Float;
            Fd : Long_Float;
         begin
            Up (K) := Base (K) + H;
            Dn (K) := Base (K) - H;
            Fu := I.Ang.Value (Run (Up, 0.0).Item);
            Fd := I.Ang.Value (Run (Dn, 0.0).Item);
            Assert
              (abs (R0.Grad (K) - (Fu - Fd) / (2.0 * H))
               <= 1.0E-6 * (abs R0.Grad (K) + 1.0E-9),
               "gradient place" & Integer'Image (K));
         end;
      end loop;
      declare
         Sum : Long_Float := 0.0;
      begin
         for A in 1 .. 5 loop
            for B in 1 .. 5 loop
               Sum :=
                 Sum
                 + R4.Grad (A) * Sd (A) * R4.Grad (B) * Sd (B)
                   * (if A = B then 1.0 else 0.4);
            end loop;
         end loop;
         Assert
           (abs (I.Ang.Std_Dev (R4.Item) - Ada.Numerics.Long_Elementary_Functions.Sqrt (Sum))
            <= 1.0E-12 * I.Ang.Std_Dev (R4.Item),
            "the std_dev uses the correlation matrix");
      end;
      declare
         Near : constant I.Internal_Measured_Result :=
           I.Internal_Transmittance
             ((MP (1.5, 0.01), MP (0.002, 0.001), MP (1000.0, 5.0)),
              MP (0.2, 0.01),
              MP (550.0, 2.0));
         Bad  : constant I.Internal_Measured_Result :=
           I.Internal_Transmittance
             ((MP (1.5, -1.0), MP (0.002, 0.0), MP (1000.0, 0.0)),
              MP (0.2, 0.0),
              MP (550.0, 0.0));
      begin
         Assert
           (I.Ang.Image (I.Ang.Note_Of (Near.Item)) = "near_limit: layer.index.im",
            "near limit of the extinction");
         Assert (not Bad.Ok, "a negative std_dev is rejected");
      end;
   end Test_Internal_Transmittance;

   procedure Test_Cascade_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Near_One : constant I.Cascade_Measured_Result :=
        I.Cascade_Reflectance
          (MP (0.04, 0.001), MP (0.96, 0.001), MP (0.04, 0.001),
           MP (0.96, 0.001), MP (0.04, 0.001), MP (0.9, 0.06));
      Near_Zero : constant I.Cascade_Measured_Result :=
        I.Cascade_Transmittance
          (MP (0.96, 0.001), MP (0.04, 0.001), MP (0.001, 0.001),
           MP (0.96, 0.001), MP (0.9, 0.001));
      Bad : constant I.Cascade_Measured_Result :=
        I.Cascade_Transmittance
          (MP (0.96, -1.0), MP (0.04, 0.0), MP (0.04, 0.0),
           MP (0.96, 0.0), MP (0.9, 0.0));
      Bad_Rho : constant I.Cascade_Measured_Result :=
        I.Cascade_Transmittance
          (MP (0.96, 0.0), MP (0.04, 0.0), MP (0.04, 0.0),
           MP (0.96, 0.0), MP (0.9, 0.0), 2.0);
      Plain_Err : constant I.Cascade_Measured_Result :=
        I.Cascade_Transmittance
          (MP (1.5, 0.0), MP (0.04, 0.0), MP (0.04, 0.0),
           MP (0.96, 0.0), MP (0.9, 0.0));
   begin
      Assert
        (Near_One.Ok
         and then I.Ang.Image (I.Ang.Note_Of (Near_One.Item))
                  = "near_limit: internal",
         "near the limit 1 gives a note");
      Assert
        (Near_Zero.Ok
         and then I.Ang.Image (I.Ang.Note_Of (Near_Zero.Item))
                  = "near_limit: back_reflectance",
         "near the limit 0 gives a note");
      Assert (not Bad.Ok, "negative std_dev is an error");
      Assert (not Bad_Rho.Ok, "bad correlation is an error");
      Assert (not Plain_Err.Ok, "a plain error is returned");
   end Test_Cascade_Special;

   function MF (V, U : Long_Float) return F.Measured
   is (Value => V, Std_Dev => U);

   --  Film forms: extremum wavelength (4 inputs) and thickness from fringes (5 inputs).
   procedure Check_Film (Name : String; V, U, G : Six; Rho, W : Long_Float) is
      Out_Item : F.Ang.Output;
      Grad     : Six := [others => 0.0];
      Plain    : F.Result;
      N        : constant Positive := (if Name = "film_extremum_wavelength" then 4 else 5);
   begin
      if N = 4 then
         declare
            R : constant F.Measured_Result :=
              F.Film_Extremum_Wavelength
                (MF (V (1), U (1)), MF (V (2), U (2)), MF (V (3), U (3)),
                 MF (V (4), U (4)), 4.0, Rho);
         begin
            Assert (R.Ok, Name & ": call succeeds");
            Out_Item := R.Item;
            for K in 1 .. 4 loop
               Grad (K) := R.Grad (K);
            end loop;
            Plain := F.Film_Extremum_Wavelength (V (1), V (2), V (3), V (4), 4.0);
         end;
      else
         declare
            R : constant F.Fringe_Measured_Result :=
              F.Film_Thickness_From_Fringes
                (MF (V (1), U (1)), MF (V (2), U (2)), MF (V (3), U (3)),
                 MF (V (4), U (4)), MF (V (5), U (5)), Rho);
         begin
            Assert (R.Ok, Name & ": call succeeds");
            Out_Item := R.Item;
            for K in 1 .. 5 loop
               Grad (K) := R.Grad (K);
            end loop;
            Plain :=
              F.Film_Thickness_From_Fringes (V (1), V (2), V (3), V (4), V (5));
         end;
      end if;
      Assert (Plain.Ok, Name & ": plain call");
      Assert
        (Fixture_Reader.Bits (F.Ang.Value (Out_Item))
         = Fixture_Reader.Bits (Plain.Value),
         Name & ": value has the bits of the plain result");
      Assert (Near (F.Ang.Std_Dev (Out_Item), W), Name & ": std_dev" & Rho'Image);
      for K in 1 .. N loop
         Assert (Near (Grad (K), G (K)), Name & ": gradient" & K'Image);
      end loop;
   end Check_Film;

   procedure Test_Film_Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               declare
                  Name : constant String := Line (Line'First .. Tab (1) - 1);
                  V, U, G, Wv, Rv : Six;
                  Dummy           : Natural;
               begin
                  if Name in "film_extremum_wavelength"
                    | "film_thickness_from_fringes"
                  then
                     Split6 (Line (Tab (3) + 1 .. Tab (4) - 1), Dummy, V);
                     Split6 (Line (Tab (4) + 1 .. Tab (5) - 1), Dummy, U);
                     Split6 (Line (Tab (5) + 1 .. Tab (6) - 1), Dummy, Rv);
                     Split6 (Line (Tab (6) + 1 .. Tab (7) - 1), Dummy, G);
                     Split6 (Line (Tab (7) + 1 .. Line'Last), Dummy, Wv);
                     Seen := Seen + 1;
                     Check_Film (Name, V, U, G, Rv (1), Wv (1));
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 4, "rows of the film group were checked");
   end Test_Film_Reference;

   procedure Test_Film_Special (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Near_Gap : constant F.Measured_Result :=
        F.Film_Extremum_Wavelength
          (MF (1.0, 0.001), MF (0.5003, 0.001), MF (275.0, 0.001),
           MF (0.5236, 0.001), 4.0);
      Bad : constant F.Measured_Result :=
        F.Film_Extremum_Wavelength
          (MF (1.0, -1.0), MF (2.0, 0.1), MF (275.0, 0.1), MF (0.3, 0.1), 4.0);
      Bad_Rho : constant F.Fringe_Measured_Result :=
        F.Film_Thickness_From_Fringes
          (MF (1.0, 0.1), MF (2.0, 0.1), MF (0.3, 0.1), MF (400.0, 1.0),
           MF (600.0, 1.0), 2.0);
      Equal : constant F.Fringe_Measured_Result :=
        F.Film_Thickness_From_Fringes
          (MF (1.0, 0.1), MF (2.0, 0.1), MF (0.3, 0.1), MF (400.0, 1.0),
           MF (400.0, 1.0));
      Near_Zero : constant F.Fringe_Measured_Result :=
        F.Film_Thickness_From_Fringes
          (MF (1.0, 0.001), MF (2.0, 0.001), MF (0.0, 0.001), MF (400.0, 1.0),
           MF (600.0, 1.0));
   begin
      Assert (Near_Gap.Ok, "near the gap limit is not an error");
      Assert
        (F.Ang.Image (F.Ang.Note_Of (Near_Gap.Item)) = "near_limit: film_index",
         "gap near 0 warns for film_index");
      Assert (not Bad.Ok, "negative std_dev is an error");
      Assert (not Bad_Rho.Ok, "bad correlation is an error");
      Assert (not Equal.Ok, "equal wavelengths are an error");
      Assert
        (Near_Zero.Ok
         and then F.Ang.Image (F.Ang.Note_Of (Near_Zero.Item))
                  = "near_limit: angle",
         "angle near 0 warns");
   end Test_Film_Special;

   function ME (V, U : Long_Float) return E.Measured
   is (Value => V, Std_Dev => U);

   --  Ellipsometry forms: ellipsometric_angles (4 inputs) and ellipsometric_nsc (2 inputs).
   procedure Check_Ellipsometry
     (Name : String; Comp : Natural; V, U, G : Six; Rho, W : Long_Float)
   is
      Out_Item : E.Ang.Output;
      Grad     : E.Ang.Gradient := [others => 0.0];
      Plain    : Long_Float;
      N        : constant Positive :=
        (if Name in "ellipsometric_nsc" | "rho_from_angles" then 2 else 4);
   begin
      if Name = "rho_from_angles" then
         declare
            R : constant E.Ang.Pair_Measured_Result :=
              E.Rho_From_Angles (ME (V (1), U (1)), ME (V (2), U (2)), Rho);
            P : constant Ricemath_Thinfilm.Instances.Plane_Long_Float.Complex_Result :=
              E.Rho_From_Angles (V (1), V (2));
         begin
            Assert (R.Ok and then P.Ok, Name & ": call succeeds");
            Out_Item := R.Items (Comp + 1);
            Grad := R.Grads (Comp + 1);
            Plain := (if Comp = 0 then P.Value.Re else P.Value.Im);
         end;
      elsif Name = "pseudo_dielectric_from_angles" then
         declare
            R : constant E.Ang.Pair_Measured_Result :=
              E.Pseudo_Dielectric_From_Angles
                (ME (V (1), U (1)), ME (V (2), U (2)), ME (V (3), U (3)),
                 ME (V (4), U (4)), Rho);
            P : constant Ricemath_Thinfilm.Instances.Plane_Long_Float.Complex_Result :=
              E.Pseudo_Dielectric_From_Angles (V (1), V (2), V (3), V (4));
         begin
            Assert (R.Ok and then P.Ok, Name & ": call succeeds");
            Out_Item := R.Items (Comp + 1);
            Grad := R.Grads (Comp + 1);
            Plain := (if Comp = 0 then P.Value.Re else P.Value.Im);
         end;
      elsif N = 2 then
         declare
            R : constant E.Triple_Measured_Result :=
              E.Ellipsometric_Nsc (ME (V (1), U (1)), ME (V (2), U (2)), Rho);
            P : constant E.Triple_Result := E.Ellipsometric_Nsc (V (1), V (2));
         begin
            Assert (R.Ok and then P.Ok, Name & ": call succeeds");
            Out_Item := R.Items (Comp + 1);
            Grad := R.Grads (Comp + 1);
            Plain := P.Value (Comp + 1);
         end;
      else
         declare
            R : constant E.Ang.Pair_Measured_Result :=
              E.Ellipsometric_Angles
                (ME (V (1), U (1)), ME (V (2), U (2)), ME (V (3), U (3)),
                 ME (V (4), U (4)), Rho);
            P : constant E.Pair_Result :=
              E.Ellipsometric_Angles ((V (1), V (2)), (V (3), V (4)));
         begin
            Assert (R.Ok and then P.Ok, Name & ": call succeeds");
            Out_Item := R.Items (Comp + 1);
            Grad := R.Grads (Comp + 1);
            Plain := P.Value (Comp + 1);
         end;
      end if;
      Assert
        (Fixture_Reader.Bits (E.Ang.Value (Out_Item)) = Fixture_Reader.Bits (Plain),
         Name & ": value has the bits of the plain result");
      Assert (Near (E.Ang.Std_Dev (Out_Item), W), Name & ": std_dev" & Rho'Image);
      for K in 1 .. N loop
         Assert (Near (Grad (K), G (K)), Name & ": gradient" & K'Image);
      end loop;
   end Check_Ellipsometry;

   procedure Test_Ellipsometry_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               declare
                  Name : constant String := Line (Line'First .. Tab (1) - 1);
                  V, U, G, Wv, Rv : Six;
                  Dummy           : Natural;
               begin
                  if Name in "ellipsometric_angles" | "ellipsometric_nsc"
                    | "rho_from_angles" | "pseudo_dielectric_from_angles"
                  then
                     Split6 (Line (Tab (3) + 1 .. Tab (4) - 1), Dummy, V);
                     Split6 (Line (Tab (4) + 1 .. Tab (5) - 1), Dummy, U);
                     Split6 (Line (Tab (5) + 1 .. Tab (6) - 1), Dummy, Rv);
                     Split6 (Line (Tab (6) + 1 .. Tab (7) - 1), Dummy, G);
                     Split6 (Line (Tab (7) + 1 .. Line'Last), Dummy, Wv);
                     Seen := Seen + 1;
                     Check_Ellipsometry
                       (Name,
                        Natural'Value (Line (Tab (1) + 1 .. Tab (2) - 1)),
                        V, U, G, Rv (1), Wv (1));
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 18, "rows of the ellipsometry group were checked");
   end Test_Ellipsometry_Reference;

   procedure Test_Ellipsometry_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Near_Psi : constant E.Triple_Measured_Result :=
        E.Ellipsometric_Nsc (ME (0.001, 0.01), ME (1.0, 0.01));
      Bad : constant E.Triple_Measured_Result :=
        E.Ellipsometric_Nsc (ME (0.5, -1.0), ME (1.0, 0.01));
      Bad_Rho : constant E.Ang.Pair_Measured_Result :=
        E.Ellipsometric_Angles
          (ME (0.3, 0.1), ME (-0.2, 0.1), ME (0.5, 0.1), ME (0.1, 0.1), 2.0);
      Zero_Rs : constant E.Ang.Pair_Measured_Result :=
        E.Ellipsometric_Angles
          (ME (0.3, 0.1), ME (-0.2, 0.1), ME (0.0, 0.1), ME (0.0, 0.1));
      Near_Rs : constant E.Ang.Pair_Measured_Result :=
        E.Ellipsometric_Angles
          (ME (0.3, 0.001), ME (-0.2, 0.001), ME (0.001, 0.01), ME (0.0, 0.01));
      Seam : constant E.Ang.Pair_Measured_Result :=
        E.Ellipsometric_Angles
          (ME (-0.3, 0.001), ME (0.0, 0.01), ME (0.5, 0.001), ME (0.0, 0.001));
   begin
      Assert
        (Near_Psi.Ok
         and then E.Ang.Image (E.Ang.Note_Of (Near_Psi.Items (1)))
                  = "near_limit: psi",
         "psi near 0 warns");
      Assert (not Bad.Ok, "negative std_dev is an error");
      Assert (not Bad_Rho.Ok, "bad correlation is an error");
      Assert (not Zero_Rs.Ok, "zero coefficient is an error");
      Assert
        (Near_Rs.Ok
         and then E.Ang.Image (E.Ang.Note_Of (Near_Rs.Items (1)))
                  = "near_limit: r_s",
         "r_s near 0 warns");
      Assert
        (Seam.Ok
         and then E.Ang.Image (E.Ang.Note_Of (Seam.Items (2)))
                  = "near_limit: delta",
         "phase near the seam warns");
   end Test_Ellipsometry_Special;

   overriding
   function Name (T : Uncertain_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Uncertain angles");
   end Name;

   function Twice (X : Long_Float) return Long_Float
   is (X * 2.0);

   function MPI (V, U : Long_Float) return PL.Measured
   is (Value => V, Std_Dev => U);

   function MC (Re, Im, Ure, Uim : Long_Float) return PL.Measured_Complex
   is (Re => MPI (Re, Ure), Im => MPI (Im, Uim));

   --  One row of the interface reflectance: bits of the plain value, gradient, std_dev.
   procedure Check_Interface
     (Pol : PL.Polarization; V, U, G : Six; Rho, W : Long_Float)
   is
      R : constant PL.Interface_Measured_Result :=
        PL.Interface_Reflectance
          (Pol,
           MC (V (1), V (2), U (1), U (2)),
           MC (V (3), V (4), U (3), U (4)),
           MPI (V (5), U (5)),
           Rho);
      P : constant PL.Result :=
        PL.Interface_Reflectance
          (Pol, (V (1), V (2)), (V (3), V (4)), V (5));
   begin
      Assert (R.Ok and then P.Ok, "interface_reflectance is whole");
      Assert
        (Fixture_Reader.Bits (PL.Ang.Value (R.Item))
         = Fixture_Reader.Bits (P.Value),
         "interface_reflectance: value has the bits of the plain result");
      Assert (Near (PL.Ang.Std_Dev (R.Item), W), "interface_reflectance: std_dev");
      for I in 1 .. 5 loop
         Assert (Near (R.Grad (I), G (I)), "interface_reflectance: gradient");
      end loop;
   end Check_Interface;

   --  Rows of the reference table for the interface reflectance, rho 0 and rho 0.4.
   procedure Test_Interface_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               if Line (Line'First .. Tab (1) - 1) = "interface_reflectance"
               then
                  declare
                     V, U, G, Wv, Rv : Six;
                     Dummy           : Natural;
                     Pol : constant PL.Polarization :=
                       (if Line (Tab (2) + 1) = 'S' then PL.Ty.S else PL.Ty.P);
                  begin
                     Split6 (Line (Tab (3) + 1 .. Tab (4) - 1), Dummy, V);
                     Split6 (Line (Tab (4) + 1 .. Tab (5) - 1), Dummy, U);
                     Split6 (Line (Tab (5) + 1 .. Tab (6) - 1), Dummy, Rv);
                     Split6 (Line (Tab (6) + 1 .. Tab (7) - 1), Dummy, G);
                     Split6 (Line (Tab (7) + 1 .. Line'Last), Dummy, Wv);
                     Seen := Seen + 1;
                     Check_Interface (Pol, V, U, G, Rv (1), Wv (1));
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 4, "rows of the interface reflectance were checked");
   end Test_Interface_Reference;

   --  One row of the Fresnel reflection or transmission: bits of the plain value, gradient,
   --  std_dev of the real part (Comp 0) or the imaginary part (Comp 1).
   procedure Check_Amplitude
     (Transmission : Boolean;
      Comp         : Natural;
      Pol          : PL.Polarization;
      V, U, G      : Six;
      Rho, W       : Long_Float)
   is
      Inc : constant PL.Measured_Complex := MC (V (1), V (2), U (1), U (2));
      Tr  : constant PL.Measured_Complex := MC (V (3), V (4), U (3), U (4));
      Xm  : constant PL.Measured := MPI (V (5), U (5));
      R   : constant PL.Complex_Measured_Result :=
        (if Transmission
         then PL.Fresnel_Transmission (Pol, Inc, Tr, Xm, Rho)
         else PL.Fresnel_Reflection (Pol, Inc, Tr, Xm, Rho));
      P   : constant PL.Complex_Result :=
        (if Transmission
         then PL.Fresnel_Transmission (Pol, (V (1), V (2)), (V (3), V (4)), V (5))
         else PL.Fresnel_Reflection (Pol, (V (1), V (2)), (V (3), V (4)), V (5)));
   begin
      Assert (R.Ok and then P.Ok, "fresnel form is whole");
      Assert
        (Fixture_Reader.Bits (PL.Ang.Value (R.Re_Item))
         = Fixture_Reader.Bits (P.Value.Re)
         and then Fixture_Reader.Bits (PL.Ang.Value (R.Im_Item))
                  = Fixture_Reader.Bits (P.Value.Im),
         "fresnel form: value has the bits of the plain result");
      if Comp = 0 then
         Assert (Near (PL.Ang.Std_Dev (R.Re_Item), W), "fresnel form: re std_dev");
         for I in 1 .. 5 loop
            Assert (Near (R.Re_Grad (I), G (I)), "fresnel form: re gradient");
         end loop;
      else
         Assert (Near (PL.Ang.Std_Dev (R.Im_Item), W), "fresnel form: im std_dev");
         for I in 1 .. 5 loop
            Assert (Near (R.Im_Grad (I), G (I)), "fresnel form: im gradient");
         end loop;
      end if;
   end Check_Amplitude;

   --  Rows of the reference table for fresnel_reflection and fresnel_transmission.
   procedure Test_Amplitude_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               if Line (Line'First .. Tab (1) - 1) = "fresnel_reflection"
                 or else Line (Line'First .. Tab (1) - 1) = "fresnel_transmission"
               then
                  declare
                     V, U, G, Wv, Rv : Six;
                     Dummy           : Natural;
                     Pol : constant PL.Polarization :=
                       (if Line (Tab (2) + 1) = 'S' then PL.Ty.S else PL.Ty.P);
                  begin
                     Split6 (Line (Tab (3) + 1 .. Tab (4) - 1), Dummy, V);
                     Split6 (Line (Tab (4) + 1 .. Tab (5) - 1), Dummy, U);
                     Split6 (Line (Tab (5) + 1 .. Tab (6) - 1), Dummy, Rv);
                     Split6 (Line (Tab (7) + 1 .. Line'Last), Dummy, Wv);
                     Split6 (Line (Tab (6) + 1 .. Tab (7) - 1), Dummy, G);
                     Seen := Seen + 1;
                     Check_Amplitude
                       (Line (Line'First .. Tab (1) - 1) = "fresnel_transmission",
                        Natural'Value ("" & Line (Tab (1) + 1)),
                        Pol, V, U, G, Rv (1), Wv (1));
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 8, "rows of the fresnel forms were checked");
   end Test_Amplitude_Reference;

   --  Special cases of the Fresnel forms: errors, correlation, near limit, unavailable.
   procedure Test_Amplitude_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type PL.Ang.Note_Kind;
      Inc   : constant PL.Measured_Complex := MC (1.1, 0.02, 0.001, 0.001);
      Tr    : constant PL.Measured_Complex := MC (1.5, 0.1, 0.001, 0.001);
      Xm    : constant PL.Measured := MPI (0.3, 0.001);
      Zero  : constant PL.Complex_Measured_Result :=
        PL.Fresnel_Reflection
          (PL.Ty.S, MC (1.1, 0.02, 0.0, 0.0), MC (1.5, 0.1, 0.0, 0.0), MPI (0.3, 0.0));
      Corr  : constant PL.Complex_Measured_Result :=
        PL.Fresnel_Transmission (PL.Ty.P, Inc, Tr, Xm, 0.4);
      Indep : constant PL.Complex_Measured_Result :=
        PL.Fresnel_Transmission (PL.Ty.P, Inc, Tr, Xm, 0.0);
      Bad   : constant PL.Complex_Measured_Result :=
        PL.Fresnel_Reflection (PL.Ty.S, MC (1.1, 0.02, -1.0, 0.0), Tr, Xm);
      Bad_R : constant PL.Complex_Measured_Result :=
        PL.Fresnel_Transmission (PL.Ty.S, Inc, Tr, Xm, 1.5);
      Plain : constant PL.Complex_Measured_Result :=
        PL.Fresnel_Reflection (PL.Ty.S, Inc, Tr, MPI (-0.3, 0.0));
      Near  : constant PL.Complex_Measured_Result :=
        PL.Fresnel_Reflection
          (PL.Ty.S, MC (0.001, 0.02, 0.001, 0.0), Tr, MPI (0.3, 0.0));
      Edge  : constant PL.Complex_Measured_Result :=
        PL.Fresnel_Transmission
          (PL.Ty.S, MC (1.1, 0.0, 0.01, 0.01), Tr, MPI (1.1, 0.01));
   begin
      Assert (Zero.Ok and then PL.Ang.Std_Dev (Zero.Re_Item) = 0.0,
              "exact inputs give std_dev 0");
      Assert (Corr.Ok and then Indep.Ok
              and then PL.Ang.Std_Dev (Corr.Re_Item) /= PL.Ang.Std_Dev (Indep.Re_Item),
              "the correlation changes the std_dev");
      Assert (not Bad.Ok and then not Bad_R.Ok and then not Plain.Ok,
              "std_dev, correlation and plain errors");
      Assert (Near.Ok and then PL.Ang.Note_Of (Near.Re_Item).Kind = PL.Ang.Near_Limit,
              "near limit note");
      Assert (not Edge.Ok, "n within 2 std_dev of the tangential index: no value");
   end Test_Amplitude_Special;


   --  The Debye-Waller form has seven inputs: its own array and reader of the table.
   type Seven is array (1 .. 7) of Long_Float;

   procedure Split7 (Field : String; Item : out Seven) is
      Start      : Positive := Field'First;
      Count      : Natural := 0;
      Ok, Absent : Boolean;
   begin
      Item := [others => 0.0];
      for K in Field'First .. Field'Last + 1 loop
         if K > Field'Last or else Field (K) = ';' then
            Count := Count + 1;
            Fixture_Reader.Parse_Number
              (Field (Start .. K - 1), Item (Count), Absent, Ok);
            Assert (Ok, "number in the reference table: " & Field);
            Start := K + 1;
         end if;
      end loop;
   end Split7;

   --  One row of debye_waller_reflection: bits of the plain value, gradient, std_dev.
   procedure Check_Debye
     (Comp    : Natural;
      Pol     : PL.Polarization;
      V, U, G : Seven;
      Rho, W  : Long_Float)
   is
      R : constant PL.Rough_Complex_Measured_Result :=
        PL.Debye_Waller_Reflection
          (Pol,
           MC (V (1), V (2), U (1), U (2)),
           MC (V (3), V (4), U (3), U (4)),
           MPI (V (5), U (5)),
           MPI (V (6), U (6)),
           MPI (V (7), U (7)),
           Rho);
      P : constant PL.Complex_Result :=
        PL.Debye_Waller_Reflection
          (Pol, (V (1), V (2)), (V (3), V (4)), V (5), V (6), V (7));
   begin
      Assert (R.Ok and then P.Ok, "debye form is whole");
      Assert
        (Fixture_Reader.Bits (PL.Ang.Value (R.Re_Item))
         = Fixture_Reader.Bits (P.Value.Re)
         and then Fixture_Reader.Bits (PL.Ang.Value (R.Im_Item))
                  = Fixture_Reader.Bits (P.Value.Im),
         "debye form: value has the bits of the plain result");
      if Comp = 0 then
         Assert (Near (PL.Ang.Std_Dev (R.Re_Item), W), "debye form: re std_dev");
         for I in 1 .. 7 loop
            Assert (Near (R.Re_Grad (I), G (I)), "debye form: re gradient");
         end loop;
      else
         Assert (Near (PL.Ang.Std_Dev (R.Im_Item), W), "debye form: im std_dev");
         for I in 1 .. 7 loop
            Assert (Near (R.Im_Grad (I), G (I)), "debye form: im gradient");
         end loop;
      end if;
   end Check_Debye;

   procedure Test_Debye_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               if Line (Line'First .. Tab (1) - 1) = "debye_waller_reflection" then
                  declare
                     V, U, G : Seven;
                     Rv, Wv  : Seven;
                     Pol     : constant PL.Polarization :=
                       (if Line (Tab (2) + 1) = 'S' then PL.Ty.S else PL.Ty.P);
                  begin
                     Split7 (Line (Tab (3) + 1 .. Tab (4) - 1), V);
                     Split7 (Line (Tab (4) + 1 .. Tab (5) - 1), U);
                     Split7 (Line (Tab (5) + 1 .. Tab (6) - 1), Rv);
                     Split7 (Line (Tab (6) + 1 .. Tab (7) - 1), G);
                     Split7 (Line (Tab (7) + 1 .. Line'Last), Wv);
                     Seen := Seen + 1;
                     Check_Debye
                       (Natural'Value ("" & Line (Tab (1) + 1)),
                        Pol, V, U, G, Rv (1), Wv (1));
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 4, "rows of debye_waller_reflection were checked");
   end Test_Debye_Reference;

   --  Special cases of the Debye-Waller form: errors, correlation, near limit, no value.
   procedure Test_Debye_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type PL.Ang.Note_Kind;
      Inc   : constant PL.Measured_Complex := MC (1.1, 0.02, 0.001, 0.001);
      Tr    : constant PL.Measured_Complex := MC (1.5, 0.1, 0.001, 0.001);
      Xm    : constant PL.Measured := MPI (0.3, 0.001);
      Wl    : constant PL.Measured := MPI (550.0, 0.001);
      Rg    : constant PL.Measured := MPI (2.0, 0.001);
      Corr  : constant PL.Rough_Complex_Measured_Result :=
        PL.Debye_Waller_Reflection (PL.Ty.P, Inc, Tr, Xm, Wl, Rg, 0.4);
      Indep : constant PL.Rough_Complex_Measured_Result :=
        PL.Debye_Waller_Reflection (PL.Ty.P, Inc, Tr, Xm, Wl, Rg, 0.0);
      Zero  : constant PL.Rough_Complex_Measured_Result :=
        PL.Debye_Waller_Reflection
          (PL.Ty.S, MC (1.1, 0.02, 0.0, 0.0), MC (1.5, 0.1, 0.0, 0.0),
           MPI (0.3, 0.0), MPI (550.0, 0.0), MPI (2.0, 0.0));
      Bad   : constant PL.Rough_Complex_Measured_Result :=
        PL.Debye_Waller_Reflection
          (PL.Ty.S, MC (1.1, 0.02, -1.0, 0.0), Tr, Xm, Wl, Rg);
      Bad_R : constant PL.Rough_Complex_Measured_Result :=
        PL.Debye_Waller_Reflection (PL.Ty.S, Inc, Tr, Xm, Wl, Rg, -0.2);
      Plain : constant PL.Rough_Complex_Measured_Result :=
        PL.Debye_Waller_Reflection (PL.Ty.S, Inc, Tr, Xm, MPI (-550.0, 0.0), Rg);
      Near  : constant PL.Rough_Complex_Measured_Result :=
        PL.Debye_Waller_Reflection
          (PL.Ty.S, Inc, Tr, Xm, MPI (550.0, 0.0), MPI (0.001, 0.001));
      Edge  : constant PL.Rough_Complex_Measured_Result :=
        PL.Debye_Waller_Reflection
          (PL.Ty.S, MC (1.1, 0.0, 0.01, 0.01), Tr, MPI (1.1, 0.01), Wl, Rg);
   begin
      Assert (Zero.Ok and then PL.Ang.Std_Dev (Zero.Re_Item) = 0.0,
              "exact inputs give std_dev 0");
      Assert (Corr.Ok and then Indep.Ok
              and then PL.Ang.Std_Dev (Corr.Re_Item) /= PL.Ang.Std_Dev (Indep.Re_Item),
              "the correlation changes the std_dev");
      Assert (not Bad.Ok and then not Bad_R.Ok and then not Plain.Ok,
              "std_dev, correlation and plain errors");
      Assert (Near.Ok and then PL.Ang.Note_Of (Near.Re_Item).Kind = PL.Ang.Near_Limit,
              "near limit note");
      Assert (not Edge.Ok, "n within 2 std_dev of the tangential index: no value");
   end Test_Debye_Special;

   --  Rough forms (reflection, transmission, reflectance): one checker for the table rows.
   --  Kind 1: rough_reflection, 2: rough_transmission, 3: rough_interface_reflectance.
   procedure Check_Rough
     (Kind    : Positive;
      Comp    : Natural;
      Pol     : PL.Polarization;
      V, U, G : Seven;
      Rho, W  : Long_Float)
   is
      Inc : constant PL.Measured_Complex := MC (V (1), V (2), U (1), U (2));
      Tr  : constant PL.Measured_Complex := MC (V (3), V (4), U (3), U (4));
      Xm  : constant PL.Measured := MPI (V (5), U (5));
      Wl  : constant PL.Measured := MPI (V (6), U (6));
      Rg  : constant PL.Measured := MPI (V (7), U (7));
      Ip  : constant PL.Complex := (V (1), V (2));
      Tp  : constant PL.Complex := (V (3), V (4));
   begin
      if Kind = 3 then
         declare
            R : constant PL.Rough_Real_Measured_Result :=
              PL.Rough_Interface_Reflectance (Pol, Inc, Tr, Xm, Wl, Rg, Rho);
            P : constant PL.Result :=
              PL.Rough_Interface_Reflectance (Pol, Ip, Tp, V (5), V (6), V (7));
         begin
            Assert (R.Ok and then P.Ok, "rough reflectance form is whole");
            Assert (Fixture_Reader.Bits (PL.Ang.Value (R.Item))
                    = Fixture_Reader.Bits (P.Value),
                    "rough reflectance: value has the bits of the plain result");
            Assert (Near (PL.Ang.Std_Dev (R.Item), W), "rough reflectance: std_dev");
            for I in 1 .. 7 loop
               Assert (Near (R.Grad (I), G (I)), "rough reflectance: gradient");
            end loop;
         end;
         return;
      end if;
      declare
         R : constant PL.Rough_Complex_Measured_Result :=
           (if Kind = 1
            then PL.Rough_Reflection (Pol, Inc, Tr, Xm, Wl, Rg, Rho)
            else PL.Rough_Transmission (Pol, Inc, Tr, Xm, Wl, Rg, Rho));
         P : constant PL.Complex_Result :=
           (if Kind = 1
            then PL.Rough_Reflection (Pol, Ip, Tp, V (5), V (6), V (7))
            else PL.Rough_Transmission (Pol, Ip, Tp, V (5), V (6), V (7)));
      begin
         Assert (R.Ok and then P.Ok, "rough amplitude form is whole");
         Assert
           (Fixture_Reader.Bits (PL.Ang.Value (R.Re_Item))
            = Fixture_Reader.Bits (P.Value.Re)
            and then Fixture_Reader.Bits (PL.Ang.Value (R.Im_Item))
                     = Fixture_Reader.Bits (P.Value.Im),
            "rough amplitude form: value has the bits of the plain result");
         if Comp = 0 then
            Assert (Near (PL.Ang.Std_Dev (R.Re_Item), W), "rough form: re std_dev");
            for I in 1 .. 7 loop
               Assert (Near (R.Re_Grad (I), G (I)), "rough form: re gradient");
            end loop;
         else
            Assert (Near (PL.Ang.Std_Dev (R.Im_Item), W), "rough form: im std_dev");
            for I in 1 .. 7 loop
               Assert (Near (R.Im_Grad (I), G (I)), "rough form: im gradient");
            end loop;
         end if;
      end;
   end Check_Rough;

   procedure Test_Rough_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : array (1 .. 3) of Natural := [others => 0];
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               declare
                  Name : constant String := Line (Line'First .. Tab (1) - 1);
                  Kind : constant Natural :=
                    (if Name = "rough_reflection" then 1
                     elsif Name = "rough_transmission" then 2
                     elsif Name = "rough_interface_reflectance" then 3
                     else 0);
               begin
                  if Kind > 0 then
                     declare
                        V, U, G : Seven;
                        Rv, Wv  : Seven;
                        Pol     : constant PL.Polarization :=
                          (if Line (Tab (2) + 1) = 'S' then PL.Ty.S else PL.Ty.P);
                     begin
                        Split7 (Line (Tab (3) + 1 .. Tab (4) - 1), V);
                        Split7 (Line (Tab (4) + 1 .. Tab (5) - 1), U);
                        Split7 (Line (Tab (5) + 1 .. Tab (6) - 1), Rv);
                        Split7 (Line (Tab (6) + 1 .. Tab (7) - 1), G);
                        Split7 (Line (Tab (7) + 1 .. Line'Last), Wv);
                        Seen (Kind) := Seen (Kind) + 1;
                        Check_Rough
                          (Kind, Natural'Value ("" & Line (Tab (1) + 1)),
                           Pol, V, U, G, Rv (1), Wv (1));
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen (1) >= 4 and then Seen (2) >= 4 and then Seen (3) >= 2,
              "rows of the three rough forms were checked");
   end Test_Rough_Reference;

   --  Special cases of the rough forms: errors, correlation, near limit, no value.
   procedure Test_Rough_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type PL.Ang.Note_Kind;
      Inc   : constant PL.Measured_Complex := MC (1.1, 0.02, 0.001, 0.001);
      Tr    : constant PL.Measured_Complex := MC (1.5, 0.1, 0.001, 0.001);
      Xm    : constant PL.Measured := MPI (0.3, 0.001);
      Wl    : constant PL.Measured := MPI (550.0, 0.001);
      Rg    : constant PL.Measured := MPI (2.0, 0.001);
      Ex_I  : constant PL.Measured_Complex := MC (1.1, 0.02, 0.0, 0.0);
      Ex_T  : constant PL.Measured_Complex := MC (1.5, 0.1, 0.0, 0.0);
      Corr  : constant PL.Rough_Real_Measured_Result :=
        PL.Rough_Interface_Reflectance (PL.Ty.P, Inc, Tr, Xm, Wl, Rg, 0.4);
      Indep : constant PL.Rough_Real_Measured_Result :=
        PL.Rough_Interface_Reflectance (PL.Ty.P, Inc, Tr, Xm, Wl, Rg, 0.0);
      Zero  : constant PL.Rough_Complex_Measured_Result :=
        PL.Rough_Reflection
          (PL.Ty.S, Ex_I, Ex_T, MPI (0.3, 0.0), MPI (550.0, 0.0), MPI (2.0, 0.0));
      Zero_T : constant PL.Rough_Complex_Measured_Result :=
        PL.Rough_Transmission
          (PL.Ty.S, Ex_I, Ex_T, MPI (0.3, 0.0), MPI (550.0, 0.0), MPI (2.0, 0.0));
      Bad   : constant PL.Rough_Complex_Measured_Result :=
        PL.Rough_Reflection (PL.Ty.S, MC (1.1, 0.02, -1.0, 0.0), Tr, Xm, Wl, Rg);
      Bad_R : constant PL.Rough_Complex_Measured_Result :=
        PL.Rough_Transmission (PL.Ty.S, Inc, Tr, Xm, Wl, Rg, -0.2);
      Plain : constant PL.Rough_Real_Measured_Result :=
        PL.Rough_Interface_Reflectance
          (PL.Ty.S, Inc, Tr, Xm, MPI (-550.0, 0.0), Rg);
      Near  : constant PL.Rough_Complex_Measured_Result :=
        PL.Rough_Reflection
          (PL.Ty.S, Inc, Tr, Xm, MPI (550.0, 0.0), MPI (0.001, 0.001));
      Edge  : constant PL.Rough_Real_Measured_Result :=
        PL.Rough_Interface_Reflectance
          (PL.Ty.S, MC (1.1, 0.0, 0.01, 0.01), Tr, MPI (1.1, 0.01), Wl, Rg);
   begin
      Assert (Zero.Ok and then Zero_T.Ok
              and then PL.Ang.Std_Dev (Zero.Re_Item) = 0.0
              and then PL.Ang.Std_Dev (Zero_T.Re_Item) = 0.0,
              "exact inputs give std_dev 0");
      Assert (Corr.Ok and then Indep.Ok
              and then PL.Ang.Std_Dev (Corr.Item) /= PL.Ang.Std_Dev (Indep.Item),
              "the correlation changes the std_dev");
      Assert (not Bad.Ok and then not Bad_R.Ok and then not Plain.Ok,
              "std_dev, correlation and plain errors");
      Assert (Near.Ok and then PL.Ang.Note_Of (Near.Re_Item).Kind = PL.Ang.Near_Limit,
              "near limit note");
      Assert (not Edge.Ok, "n within 2 std_dev of the tangential index: no value");
   end Test_Rough_Special;

   --  Rows of interface_transmittance (five inputs) and normal_index (three inputs).
   procedure Check_Index_Rows
     (Name : String; Comp : Natural; Pol : PL.Polarization;
      V, U, G : Seven; Rho, W : Long_Float)
   is
   begin
      if Name = "normal_index" then
         declare
            R : constant PL.Index_Measured_Result :=
              PL.Normal_Index
                (MC (V (1), V (2), U (1), U (2)), MPI (V (3), U (3)), Rho);
            P : constant PL.Complex_Result :=
              PL.Normal_Index ((V (1), V (2)), V (3));
         begin
            Assert (R.Ok and then P.Ok, "normal_index form is whole");
            Assert
              (Fixture_Reader.Bits (PL.Ang.Value (R.Re_Item))
               = Fixture_Reader.Bits (P.Value.Re)
               and then Fixture_Reader.Bits (PL.Ang.Value (R.Im_Item))
                        = Fixture_Reader.Bits (P.Value.Im),
               "normal_index: value has the bits of the plain result");
            Assert
              (Near (PL.Ang.Std_Dev (if Comp = 0 then R.Re_Item else R.Im_Item), W),
               "normal_index: std_dev");
            for I in 1 .. 3 loop
               Assert
                 (Near ((if Comp = 0 then R.Re_Grad (I) else R.Im_Grad (I)), G (I)),
                  "normal_index: gradient");
            end loop;
         end;
      else
         declare
            R : constant PL.Interface_Measured_Result :=
              PL.Interface_Transmittance
                (Pol,
                 MC (V (1), V (2), U (1), U (2)),
                 MC (V (3), V (4), U (3), U (4)),
                 MPI (V (5), U (5)),
                 Rho);
            P : constant PL.Result :=
              PL.Interface_Transmittance
                (Pol, (V (1), V (2)), (V (3), V (4)), V (5));
         begin
            Assert (R.Ok and then P.Ok, "interface_transmittance form is whole");
            Assert (Fixture_Reader.Bits (PL.Ang.Value (R.Item))
                    = Fixture_Reader.Bits (P.Value),
                    "interface_transmittance: value has the bits of the plain result");
            Assert (Near (PL.Ang.Std_Dev (R.Item), W),
                    "interface_transmittance: std_dev");
            for I in 1 .. 5 loop
               Assert (Near (R.Grad (I), G (I)),
                       "interface_transmittance: gradient");
            end loop;
         end;
      end if;
   end Check_Index_Rows;

   procedure Test_Index_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               declare
                  Name : constant String := Line (Line'First .. Tab (1) - 1);
               begin
                  if Name = "normal_index" or else Name = "interface_transmittance" then
                     declare
                        V, U, G : Seven;
                        Rv, Wv  : Seven;
                        Pol     : constant PL.Polarization :=
                          (if Line (Tab (2) + 1) = 'S' then PL.Ty.S else PL.Ty.P);
                     begin
                        Split7 (Line (Tab (3) + 1 .. Tab (4) - 1), V);
                        Split7 (Line (Tab (4) + 1 .. Tab (5) - 1), U);
                        Split7 (Line (Tab (5) + 1 .. Tab (6) - 1), Rv);
                        Split7 (Line (Tab (6) + 1 .. Tab (7) - 1), G);
                        Split7 (Line (Tab (7) + 1 .. Line'Last), Wv);
                        Seen := Seen + 1;
                        Check_Index_Rows
                          (Name, Natural'Value ("" & Line (Tab (1) + 1)),
                           Pol, V, U, G, Rv (1), Wv (1));
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 8, "rows of normal_index and interface_transmittance were checked");
   end Test_Index_Reference;

   --  Special cases of the two forms: errors, correlation, near limit, no value.
   procedure Test_Index_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type PL.Ang.Note_Kind;
      Inc   : constant PL.Measured_Complex := MC (1.1, 0.02, 0.001, 0.001);
      Tr    : constant PL.Measured_Complex := MC (1.5, 0.1, 0.001, 0.001);
      Xm    : constant PL.Measured := MPI (0.3, 0.001);
      Corr  : constant PL.Interface_Measured_Result :=
        PL.Interface_Transmittance (PL.Ty.P, Inc, Tr, Xm, 0.4);
      Indep : constant PL.Interface_Measured_Result :=
        PL.Interface_Transmittance (PL.Ty.P, Inc, Tr, Xm, 0.0);
      Zero  : constant PL.Interface_Measured_Result :=
        PL.Interface_Transmittance
          (PL.Ty.S, MC (1.1, 0.02, 0.0, 0.0), MC (1.5, 0.1, 0.0, 0.0), MPI (0.3, 0.0));
      Bad   : constant PL.Interface_Measured_Result :=
        PL.Interface_Transmittance (PL.Ty.S, MC (1.1, 0.02, -1.0, 0.0), Tr, Xm);
      Bad_R : constant PL.Interface_Measured_Result :=
        PL.Interface_Transmittance (PL.Ty.S, Inc, Tr, Xm, 1.5);
      Plain : constant PL.Interface_Measured_Result :=
        PL.Interface_Transmittance (PL.Ty.S, Inc, Tr, MPI (-0.3, 0.0));
      Near  : constant PL.Interface_Measured_Result :=
        PL.Interface_Transmittance
          (PL.Ty.S, MC (0.001, 0.02, 0.001, 0.0), Tr, MPI (0.3, 0.0));
      Edge  : constant PL.Interface_Measured_Result :=
        PL.Interface_Transmittance
          (PL.Ty.S, MC (1.1, 0.0, 0.01, 0.01), Tr, MPI (1.1, 0.01));
      N_Ok  : constant PL.Index_Measured_Result :=
        PL.Normal_Index (MC (1.5, 0.1, 0.001, 0.001), Xm, 0.4);
      N_Ind : constant PL.Index_Measured_Result :=
        PL.Normal_Index (MC (1.5, 0.1, 0.001, 0.001), Xm, 0.0);
      N_Bad : constant PL.Index_Measured_Result :=
        PL.Normal_Index (MC (-1.5, 0.1, 0.001, 0.001), Xm);
      N_Rho : constant PL.Index_Measured_Result :=
        PL.Normal_Index (MC (1.5, 0.1, 0.001, 0.001), Xm, 1.5);
      N_Near : constant PL.Index_Measured_Result :=
        PL.Normal_Index (MC (0.001, 0.1, 0.001, 0.0), MPI (0.0005, 0.0));
      N_Edge : constant PL.Index_Measured_Result :=
        PL.Normal_Index (MC (1.1, 0.0, 0.01, 0.01), MPI (1.1, 0.01));
   begin
      Assert (Zero.Ok and then PL.Ang.Std_Dev (Zero.Item) = 0.0,
              "exact inputs give std_dev 0");
      Assert (Corr.Ok and then Indep.Ok
              and then PL.Ang.Std_Dev (Corr.Item) /= PL.Ang.Std_Dev (Indep.Item),
              "the correlation changes the std_dev");
      Assert (not Bad.Ok and then not Bad_R.Ok and then not Plain.Ok,
              "std_dev, correlation and plain errors");
      Assert (Near.Ok and then PL.Ang.Note_Of (Near.Item).Kind = PL.Ang.Near_Limit,
              "near limit note");
      Assert (not Edge.Ok, "n within 2 std_dev of the tangential index: no value");
      Assert (N_Ok.Ok and then N_Ind.Ok
              and then PL.Ang.Std_Dev (N_Ok.Re_Item) /= PL.Ang.Std_Dev (N_Ind.Re_Item),
              "normal_index: the correlation changes the std_dev");
      Assert (not N_Bad.Ok and then not N_Rho.Ok, "normal_index: errors");
      Assert (N_Near.Ok and then PL.Ang.Note_Of (N_Near.Re_Item).Kind = PL.Ang.Near_Limit,
              "normal_index: near limit note");
      Assert (not N_Edge.Ok, "normal_index: no value inside the seam");
   end Test_Index_Special;

   --  pseudo_dielectric (six inputs): rows of the table, bits of the plain value.
   function MCE (Re, Im, Ure, Uim : Long_Float) return E.Measured_Complex
   is (Re => ME (Re, Ure), Im => ME (Im, Uim));

   procedure Test_Pseudo_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               if Line (Line'First .. Tab (1) - 1) = "pseudo_dielectric" then
                  declare
                     V, U, G, Rv, Wv : Seven;
                     Comp : constant Natural :=
                       Natural'Value ("" & Line (Tab (1) + 1));
                  begin
                     Split7 (Line (Tab (3) + 1 .. Tab (4) - 1), V);
                     Split7 (Line (Tab (4) + 1 .. Tab (5) - 1), U);
                     Split7 (Line (Tab (5) + 1 .. Tab (6) - 1), Rv);
                     Split7 (Line (Tab (6) + 1 .. Tab (7) - 1), G);
                     Split7 (Line (Tab (7) + 1 .. Line'Last), Wv);
                     Seen := Seen + 1;
                     declare
                        R : constant E.Pseudo_Measured_Result :=
                          E.Pseudo_Dielectric
                            (MCE (V (1), V (2), U (1), U (2)),
                             MCE (V (3), V (4), U (3), U (4)),
                             ME (V (5), U (5)), ME (V (6), U (6)), Rv (1));
                        P : constant PL.Complex_Result :=
                          E.Pseudo_Dielectric
                            ((V (1), V (2)), (V (3), V (4)), V (5), V (6));
                     begin
                        Assert (R.Ok and then P.Ok, "pseudo_dielectric is whole");
                        Assert
                          (Fixture_Reader.Bits (E.Ang.Value (R.Re_Item))
                           = Fixture_Reader.Bits (P.Value.Re)
                           and then Fixture_Reader.Bits (E.Ang.Value (R.Im_Item))
                                    = Fixture_Reader.Bits (P.Value.Im),
                           "pseudo_dielectric: value has the bits of the plain result");
                        Assert
                          (Near (E.Ang.Std_Dev (if Comp = 0 then R.Re_Item else R.Im_Item),
                                 Wv (1)),
                           "pseudo_dielectric: std_dev");
                        for I in 1 .. 6 loop
                           Assert
                             (Near ((if Comp = 0 then R.Re_Grad (I) else R.Im_Grad (I)),
                                    G (I)),
                              "pseudo_dielectric: gradient");
                        end loop;
                     end;
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 4, "rows of pseudo_dielectric were checked");
   end Test_Pseudo_Reference;

   procedure Test_Pseudo_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type E.Ang.Note_Kind;
      Rp    : constant E.Measured_Complex := MCE (-0.2, 0.1, 0.001, 0.001);
      Rs    : constant E.Measured_Complex := MCE (-0.4, 0.05, 0.001, 0.001);
      Ex    : constant E.Pseudo_Measured_Result :=
        E.Pseudo_Dielectric
          (MCE (-0.2, 0.1, 0.0, 0.0), MCE (-0.4, 0.05, 0.0, 0.0),
           ME (1.0, 0.0), ME (1.0, 0.0));
      Corr  : constant E.Pseudo_Measured_Result :=
        E.Pseudo_Dielectric (Rp, Rs, ME (1.0, 0.001), ME (1.0, 0.001), 0.4);
      Indep : constant E.Pseudo_Measured_Result :=
        E.Pseudo_Dielectric (Rp, Rs, ME (1.0, 0.001), ME (1.0, 0.001), 0.0);
      Bad   : constant E.Pseudo_Measured_Result :=
        E.Pseudo_Dielectric (Rp, Rs, ME (1.0, -0.1), ME (1.0, 0.001));
      Bad_R : constant E.Pseudo_Measured_Result :=
        E.Pseudo_Dielectric (Rp, Rs, ME (1.0, 0.001), ME (1.0, 0.001), 1.5);
      Plain : constant E.Pseudo_Measured_Result :=
        E.Pseudo_Dielectric (Rp, Rs, ME (-1.0, 0.001), ME (1.0, 0.001));
      Near_A : constant E.Pseudo_Measured_Result :=
        E.Pseudo_Dielectric (Rp, Rs, ME (0.001, 0.001), ME (1.0, 0.001));
      Near_S : constant E.Pseudo_Measured_Result :=
        E.Pseudo_Dielectric
          (Rp, MCE (0.001, 0.001, 0.001, 0.001), ME (1.0, 0.001), ME (1.0, 0.001));
   begin
      Assert (Ex.Ok and then E.Ang.Std_Dev (Ex.Re_Item) = 0.0,
              "exact inputs give std_dev 0");
      Assert (Corr.Ok and then Indep.Ok
              and then E.Ang.Std_Dev (Corr.Re_Item) /= E.Ang.Std_Dev (Indep.Re_Item),
              "the correlation changes the std_dev");
      Assert (not Bad.Ok and then not Bad_R.Ok and then not Plain.Ok,
              "std_dev, correlation and plain errors");
      Assert (Near_A.Ok
              and then E.Ang.Note_Of (Near_A.Re_Item).Kind = E.Ang.Near_Limit,
              "near limit note for the ambient index");
      Assert (Near_S.Ok
              and then E.Ang.Note_Of (Near_S.Re_Item).Kind = E.Ang.Near_Limit,
              "near limit note for r_s");
   end Test_Pseudo_Special;


   --  One row of film_phase_thickness: bits of the plain value, gradient, std_dev.
   procedure Check_Phase
     (Comp : Natural; V, U, G : Seven; Rho, W : Long_Float)
   is
      R : constant F.Phase_Measured_Result :=
        F.Film_Phase_Thickness
          (MF (V (1), U (1)),
           (Re => MF (V (2), U (2)), Im => MF (V (3), U (3))),
           MF (V (4), U (4)),
           MF (V (5), U (5)),
           MF (V (6), U (6)),
           Rho);
      P : constant F.Complex_Result :=
        F.Film_Phase_Thickness
          (V (1), (Index => (V (2), V (3)), Thickness => V (4)), V (5), V (6));
   begin
      Assert (R.Ok and then P.Ok, "phase form is whole");
      Assert
        (Fixture_Reader.Bits (F.Ang.Value (R.Re_Item))
         = Fixture_Reader.Bits (P.Value.Re)
         and then Fixture_Reader.Bits (F.Ang.Value (R.Im_Item))
                  = Fixture_Reader.Bits (P.Value.Im),
         "phase form: value has the bits of the plain result");
      for I in 1 .. 6 loop
         Assert
           (Near ((if Comp = 0 then R.Re_Grad (I) else R.Im_Grad (I)), G (I)),
            "phase form: gradient");
      end loop;
      Assert
        (Near
           (F.Ang.Std_Dev (if Comp = 0 then R.Re_Item else R.Im_Item), W),
         "phase form: std_dev");
   end Check_Phase;

   procedure Test_Phase_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               if Line (Line'First .. Tab (1) - 1) = "film_phase_thickness" then
                  declare
                     V, U, G, Rv, Wv : Seven;
                  begin
                     Split7 (Line (Tab (3) + 1 .. Tab (4) - 1), V);
                     Split7 (Line (Tab (4) + 1 .. Tab (5) - 1), U);
                     Split7 (Line (Tab (5) + 1 .. Tab (6) - 1), Rv);
                     Split7 (Line (Tab (6) + 1 .. Tab (7) - 1), G);
                     Split7 (Line (Tab (7) + 1 .. Line'Last), Wv);
                     Seen := Seen + 1;
                     Check_Phase
                       (Natural'Value ("" & Line (Tab (1) + 1)),
                        V, U, G, Rv (1), Wv (1));
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 4, "rows of film_phase_thickness were checked");
   end Test_Phase_Reference;

   procedure Test_Phase_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type F.Ang.Note_Kind;
      function Run
        (Std, Rho, Ang_V : Long_Float; Idx_Im : Long_Float := 0.01)
         return F.Phase_Measured_Result
      is (F.Film_Phase_Thickness
            (MF (1.1, Std),
             (Re => MF (1.4, Std), Im => MF (Idx_Im, Std)),
             MF (100.0, Std),
             MF (550.0, Std),
             MF (Ang_V, Std),
             Rho));
      Zero  : constant F.Phase_Measured_Result := Run (0.0, 0.0, 0.3);
      Corr  : constant F.Phase_Measured_Result := Run (0.001, 0.4, 0.3);
      Indep : constant F.Phase_Measured_Result := Run (0.001, 0.0, 0.3);
      Bad   : constant F.Phase_Measured_Result := Run (-0.001, 0.0, 0.3);
      Bad_R : constant F.Phase_Measured_Result := Run (0.001, 1.5, 0.3);
      Plain : constant F.Phase_Measured_Result := Run (0.001, 0.0, 2.0);
      Near_L : constant F.Phase_Measured_Result := Run (0.001, 0.0, 0.0005);
   begin
      Assert (Zero.Ok and then F.Ang.Std_Dev (Zero.Re_Item) = 0.0,
              "exact inputs give std_dev 0");
      Assert (Corr.Ok and then Indep.Ok
              and then F.Ang.Std_Dev (Corr.Re_Item) /= F.Ang.Std_Dev (Indep.Re_Item),
              "the correlation changes the std_dev");
      Assert (not Bad.Ok and then not Bad_R.Ok and then not Plain.Ok,
              "std_dev, correlation and plain errors");
      Assert (Near_L.Ok and then F.Ang.Note_Of (Near_L.Re_Item).Kind = F.Ang.Near_Limit,
              "near limit note");
   end Test_Phase_Special;

   --  The film amplitude and power forms have eight inputs: own array and reader.
   type Eight is array (1 .. 8) of Long_Float;

   procedure Split8 (Field : String; Item : out Eight) is
      Start      : Positive := Field'First;
      Count      : Natural := 0;
      Ok, Absent : Boolean;
   begin
      Item := [others => 0.0];
      for K in Field'First .. Field'Last + 1 loop
         if K > Field'Last or else Field (K) = ';' then
            Count := Count + 1;
            Fixture_Reader.Parse_Number
              (Field (Start .. K - 1), Item (Count), Absent, Ok);
            Assert (Ok, "number in the reference table: " & Field);
            Start := K + 1;
         end if;
      end loop;
   end Split8;

   --  Kind 1 reflection, 2 transmission, 3 reflectance, 4 transmittance.
   procedure Run_Film8
     (Kind : Positive;
      Pol  : PL.Polarization;
      V, U : Eight;
      Rho  : Long_Float;
      C    : out F.Film_Complex_Measured_Result;
      Rx   : out F.Film_Real_Measured_Result)
   is
      I  : constant F.Measured_Complex :=
        (Re => MF (V (2), U (2)), Im => MF (V (3), U (3)));
      S  : constant F.Measured_Complex :=
        (Re => MF (V (5), U (5)), Im => MF (V (6), U (6)));
      A  : constant F.Measured := MF (V (1), U (1));
      D  : constant F.Measured := MF (V (4), U (4));
      W  : constant F.Measured := MF (V (7), U (7));
      G  : constant F.Measured := MF (V (8), U (8));
   begin
      C := (Ok => False, Failure => <>);
      Rx := (Ok => False, Failure => <>);
      case Kind is
         when 1 => C := F.Film_Reflection (Pol, A, I, D, S, W, G, Rho);
         when 2 => C := F.Film_Transmission (Pol, A, I, D, S, W, G, Rho);
         when 3 => Rx := F.Film_Reflectance (Pol, A, I, D, S, W, G, Rho);
         when others => Rx := F.Film_Transmittance (Pol, A, I, D, S, W, G, Rho);
      end case;
   end Run_Film8;

   --  One row of the four film forms: bits of the plain value, gradient, std_dev.
   procedure Check_Film8
     (Kind : Positive;
      Comp : Natural;
      Pol  : PL.Polarization;
      V, U, G : Eight;
      Rho, W : Long_Float)
   is
      C  : F.Film_Complex_Measured_Result;
      Rx : F.Film_Real_Measured_Result;
      Lay : constant F.Layer :=
        (Index => (Re => V (2), Im => V (3)), Thickness => V (4));
      Sub : constant F.Complex := (Re => V (5), Im => V (6));
      Pc  : constant F.Complex_Result :=
        (if Kind = 1
         then F.Film_Reflection (Pol, V (1), Lay, Sub, V (7), V (8))
         else F.Film_Transmission (Pol, V (1), Lay, Sub, V (7), V (8)));
      Pr  : constant F.Result :=
        (if Kind = 3
         then F.Film_Reflectance (Pol, V (1), Lay, Sub, V (7), V (8))
         else F.Film_Transmittance (Pol, V (1), Lay, Sub, V (7), V (8)));
   begin
      Run_Film8 (Kind, Pol, V, U, Rho, C, Rx);
      if Kind <= 2 then
         Assert (C.Ok and then Pc.Ok, "film amplitude form is whole");
         declare
            Item : constant F.Ang.Output := (if Comp = 0 then C.Re_Item else C.Im_Item);
            Gr   : constant F.Film_Gradient := (if Comp = 0 then C.Re_Grad else C.Im_Grad);
            Pv   : constant Long_Float := (if Comp = 0 then Pc.Value.Re else Pc.Value.Im);
         begin
            Assert (Fixture_Reader.Bits (F.Ang.Value (Item)) = Fixture_Reader.Bits (Pv),
                    "film amplitude form: value has the bits of the plain result");
            for K in 1 .. 8 loop
               Assert (Near (Gr (K), G (K)), "film amplitude form: gradient");
            end loop;
            Assert (Near (F.Ang.Std_Dev (Item), W), "film amplitude form: std_dev");
         end;
      else
         Assert (Rx.Ok and then Pr.Ok, "film power form is whole");
         Assert (Fixture_Reader.Bits (F.Ang.Value (Rx.Item)) = Fixture_Reader.Bits (Pr.Value),
                 "film power form: value has the bits of the plain result");
         for K in 1 .. 8 loop
            Assert (Near (Rx.Grad (K), G (K)), "film power form: gradient");
         end loop;
         Assert (Near (F.Ang.Std_Dev (Rx.Item), W), "film power form: std_dev");
      end if;
   end Check_Film8;

   procedure Test_Film8_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Names : constant array (1 .. 4) of access constant String :=
        [new String'("film_reflection"), new String'("film_transmission"),
         new String'("film_reflectance"), new String'("film_transmittance")];
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               for N in Names'Range loop
                  if Line (Line'First .. Tab (1) - 1) = Names (N).all then
                     declare
                        V, U, G, Rv, Wv : Eight;
                        Pol : constant PL.Polarization :=
                          (if Line (Tab (2) + 1) = 'S' then PL.Ty.S else PL.Ty.P);
                     begin
                        Split8 (Line (Tab (3) + 1 .. Tab (4) - 1), V);
                        Split8 (Line (Tab (4) + 1 .. Tab (5) - 1), U);
                        Split8 (Line (Tab (5) + 1 .. Tab (6) - 1), Rv);
                        Split8 (Line (Tab (6) + 1 .. Tab (7) - 1), G);
                        Split8 (Line (Tab (7) + 1 .. Line'Last), Wv);
                        Seen := Seen + 1;
                        Check_Film8
                          (N, Natural'Value ("" & Line (Tab (1) + 1)), Pol,
                           V, U, G, Rv (1), Wv (1));
                     end;
                  end if;
               end loop;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 16, "rows of the four film forms were checked");
   end Test_Film8_Reference;

   procedure Test_Film8_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type F.Ang.Note_Kind;
      Base : constant Eight := [1.1, 1.4, 0.01, 100.0, 1.5, 0.1, 550.0, 0.3];
      function Std (X : Long_Float) return Eight is ([others => X]);
      C, C2, Cz, Cb, Cr, Cn : F.Film_Complex_Measured_Result;
      R, R2, Rz, Rb, Rr, Rn : F.Film_Real_Measured_Result;
      Near_V : Eight := Base;
      Plain_V : Eight := Base;
   begin
      Near_V (8) := 0.0005;
      Plain_V (8) := 2.0;
      for Kind in 1 .. 4 loop
         Run_Film8 (Kind, PL.Ty.S, Base, Std (0.001), 0.0, C, R);
         Run_Film8 (Kind, PL.Ty.S, Base, Std (0.001), 0.4, C2, R2);
         Run_Film8 (Kind, PL.Ty.S, Base, Std (0.0), 0.0, Cz, Rz);
         Run_Film8 (Kind, PL.Ty.S, Base, Std (-0.001), 0.0, Cb, Rb);
         Run_Film8 (Kind, PL.Ty.S, Base, Std (0.001), 1.5, Cr, Rr);
         Run_Film8 (Kind, PL.Ty.S, Plain_V, Std (0.001), 0.0, Cn, Rn);
         if Kind <= 2 then
            Assert (C.Ok and then C2.Ok and then Cz.Ok,
                    "film amplitude form: valid inputs");
            Assert (F.Ang.Std_Dev (C.Re_Item) /= F.Ang.Std_Dev (C2.Re_Item),
                    "film amplitude form: the correlation changes the std_dev");
            Assert (F.Ang.Std_Dev (Cz.Re_Item) = 0.0, "exact inputs give std_dev 0");
            Assert (not Cb.Ok and then not Cr.Ok and then not Cn.Ok,
                    "film amplitude form: std_dev, correlation and plain errors");
         else
            Assert (R.Ok and then R2.Ok and then Rz.Ok, "film power form: valid inputs");
            Assert (F.Ang.Std_Dev (R.Item) /= F.Ang.Std_Dev (R2.Item),
                    "film power form: the correlation changes the std_dev");
            Assert (F.Ang.Std_Dev (Rz.Item) = 0.0, "exact inputs give std_dev 0");
            Assert (not Rb.Ok and then not Rr.Ok and then not Rn.Ok,
                    "film power form: std_dev, correlation and plain errors");
         end if;
         Run_Film8 (Kind, PL.Ty.S, Near_V, Std (0.001), 0.0, C, R);
         if Kind <= 2 then
            Assert (C.Ok and then F.Ang.Note_Of (C.Re_Item).Kind = F.Ang.Near_Limit,
                    "film amplitude form: near limit note");
         else
            Assert (R.Ok and then F.Ang.Note_Of (R.Item).Kind = F.Ang.Near_Limit,
                    "film power form: near limit note");
         end if;
      end loop;
   end Test_Film8_Special;

   --  The complex Measured type and the special cases of the interface form.
   procedure Test_Interface_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type PL.Ang.Note_Kind;
      Zero_Sd  : constant PL.Measured_Complex := MC (1.1, 0.02, 0.0, 0.0);
      Real_Z   : constant PL.Measured_Complex := MC (1.1, 0.0, 0.001, 0.001);
      Tr       : constant PL.Measured_Complex := MC (1.5, 0.1, 0.001, 0.001);
      Exact    : constant PL.Interface_Measured_Result :=
        PL.Interface_Reflectance (PL.Ty.S, Zero_Sd, Tr, MPI (0.3, 0.0));
      Zero_Im  : constant PL.Interface_Measured_Result :=
        PL.Interface_Reflectance (PL.Ty.P, Real_Z, Tr, MPI (0.3, 0.001), 0.4);
      Bad      : constant PL.Interface_Measured_Result :=
        PL.Interface_Reflectance
          (PL.Ty.S, MC (1.1, 0.02, -1.0, 0.0), Tr, MPI (0.3, 0.0));
      Bad_Im   : constant PL.Interface_Measured_Result :=
        PL.Interface_Reflectance
          (PL.Ty.S, MC (1.1, 0.02, 0.0, -1.0), Tr, MPI (0.3, 0.0));
      Bad_Rho  : constant PL.Interface_Measured_Result :=
        PL.Interface_Reflectance (PL.Ty.S, Zero_Sd, Tr, MPI (0.3, 0.0), 1.5);
      Near_Zero : constant PL.Interface_Measured_Result :=
        PL.Interface_Reflectance
          (PL.Ty.S, MC (0.001, 0.02, 0.001, 0.0), Tr, MPI (0.3, 0.0));
      Edge     : constant PL.Interface_Measured_Result :=
        PL.Interface_Reflectance
          (PL.Ty.S, MC (1.1, 0.0, 0.01, 0.01), Tr, MPI (1.1, 0.01));
      Plain_Bad : constant PL.Interface_Measured_Result :=
        PL.Interface_Reflectance (PL.Ty.S, Zero_Sd, Tr, MPI (-0.3, 0.0));
      Check_Z  : constant Status := PL.Ang.Check_Std_Dev (MC (1.0, 0.0, 0.0, 0.0));
      Check_B  : constant Status := PL.Ang.Check_Std_Dev (MC (1.0, 0.0, -1.0, 0.0));
      Check_N  : constant Status :=
        PL.Ang.Check_Std_Dev (MC (1.0, 0.0, 0.0, Twice (Long_Float'Last)));
   begin
      Assert (Check_Z.Ok, "complex Measured: std_dev 0 and imaginary part 0 are valid");
      Assert (not Check_B.Ok, "complex Measured: negative std_dev is refused");
      Assert (not Check_N.Ok, "complex Measured: infinite std_dev is refused");
      Assert (Exact.Ok and then PL.Ang.Std_Dev (Exact.Item) > 0.0,
              "exact complex input keeps its value and gives a std_dev");
      Assert (Zero_Im.Ok, "imaginary part 0 with a correlation");
      Assert (not Bad.Ok and then not Bad_Im.Ok, "invalid std_dev is an error");
      Assert (not Bad_Rho.Ok, "bad correlation is an error");
      Assert (not Plain_Bad.Ok, "plain error is returned");
      Assert
        (Near_Zero.Ok
         and then PL.Ang.Note_Of (Near_Zero.Item).Kind = PL.Ang.Near_Limit,
         "near limit note");
      Assert (not Edge.Ok, "n within 2 std_dev of the tangential index: no value");
   end Test_Interface_Special;

   overriding
   --  Slab and V coat forms: seven and five inputs, with their own reader of the table.
   type Seven is array (1 .. 7) of Long_Float;

   procedure Split7 (Field : String; Count : out Natural; Item : out Seven) is
      Start      : Positive := Field'First;
      Ok, Absent : Boolean;
   begin
      Count := 0;
      Item := [others => 0.0];
      for K in Field'First .. Field'Last + 1 loop
         if K > Field'Last or else Field (K) = ';' then
            Count := Count + 1;
            Fixture_Reader.Parse_Number
              (Field (Start .. K - 1), Item (Count), Absent, Ok);
            Assert (Ok, "number in the reference table: " & Field);
            Start := K + 1;
         end if;
      end loop;
   end Split7;

   function ML (Re, Im, D : Long_Float; U : Long_Float := 0.0)
     return I.Measured_Layer
   is (Index_Re  => (Value => Re, Std_Dev => U),
       Index_Im  => (Value => Im, Std_Dev => U),
       Thickness => (Value => D, Std_Dev => U));

   --  Rows of the reference table for the slab forms and the V coat form.
   procedure Test_Slab_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File       : Ada.Text_IO.File_Type;
      Slabs, Vcs : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : array (1 .. 8) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'Range loop
                  if Line (P) = ASCII.HT then
                     K := K + 1;
                     Tab (K) := P;
                  end if;
               end loop;
               declare
                  Name       : constant String :=
                    Line (Line'First .. Tab (1) - 1);
                  V, U, G, W : Seven;
                  Rv         : Seven;
                  Dummy      : Natural;
               begin
                  if Name in "slab_reflectance" | "slab_transmittance"
                    | "v_coat_thicknesses"
                  then
                     Split7 (Line (Tab (3) + 1 .. Tab (4) - 1), Dummy, V);
                     Split7 (Line (Tab (4) + 1 .. Tab (5) - 1), Dummy, U);
                     Split7 (Line (Tab (5) + 1 .. Tab (6) - 1), Dummy, Rv);
                     Split7 (Line (Tab (6) + 1 .. Tab (7) - 1), Dummy, G);
                     Split7 (Line (Tab (7) + 1 .. Line'Last), Dummy, W);
                  end if;
                  if Name in "slab_reflectance" | "slab_transmittance" then
                     declare
                        Pol   : constant PL.Polarization :=
                          (if Line (Tab (2) + 1) = 'S'
                           then PL.Ty.S
                           else PL.Ty.P);
                        Refl  : constant Boolean := Name = "slab_reflectance";
                        R     : constant I.Slab_Measured_Result :=
                          (if Refl
                           then I.Slab_Reflectance
                             (Pol, MP (V (1), U (1)),
                              (MP (V (2), U (2)), MP (V (3), U (3)),
                               MP (V (4), U (4))),
                              MP (V (5), U (5)), MP (V (6), U (6)),
                              MP (V (7), U (7)), Rv (1))
                           else I.Slab_Transmittance
                             (Pol, MP (V (1), U (1)),
                              (MP (V (2), U (2)), MP (V (3), U (3)),
                               MP (V (4), U (4))),
                              MP (V (5), U (5)), MP (V (6), U (6)),
                              MP (V (7), U (7)), Rv (1)));
                        Plain : constant I.Result :=
                          (if Refl
                           then I.Slab_Reflectance
                             (Pol, V (1), (Index => (Re => V (2), Im => V (3)),
                                           Thickness => V (4)),
                              V (5), V (6), V (7))
                           else I.Slab_Transmittance
                             (Pol, V (1), (Index => (Re => V (2), Im => V (3)),
                                           Thickness => V (4)),
                              V (5), V (6), V (7)));
                     begin
                        Slabs := Slabs + 1;
                        Assert (R.Ok and then Plain.Ok, Name & ": calls succeed");
                        Assert
                          (Fixture_Reader.Bits (I.Ang.Value (R.Item))
                           = Fixture_Reader.Bits (Plain.Value),
                           Name & ": value has the bits of the plain result");
                        Assert
                          (Near (I.Ang.Std_Dev (R.Item), W (1)),
                           Name & ": std_dev");
                        for N in 1 .. 7 loop
                           Assert
                             (Near (R.Grad (N), G (N)),
                              Name & ": gradient" & N'Image);
                        end loop;
                     end;
                  elsif Name = "v_coat_thicknesses" then
                     declare
                        R     : constant Q.V_Coat_Measured_Result :=
                          Q.V_Coat_Thicknesses
                            (MQ (V (1), U (1)), MQ (V (2), U (2)),
                             MQ (V (3), U (3)), MQ (V (4), U (4)),
                             MQ (V (5), U (5)), Rv (1));
                        Plain : constant Q.Pair_Result :=
                          Q.V_Coat_Thicknesses
                            (V (1), V (2), V (3), V (4), V (5));
                        Inner : constant Boolean := Line (Tab (1) + 1) = '1';
                     begin
                        Vcs := Vcs + 1;
                        Assert (R.Ok and then Plain.Ok, Name & ": calls succeed");
                        Assert
                          (Fixture_Reader.Bits
                             (Q.Ang.Value
                                (if Inner then R.Inner_Item else R.Outer_Item))
                           = Fixture_Reader.Bits
                               (if Inner then Plain.Inner else Plain.Outer),
                           Name & ": value has the bits of the plain result");
                        Assert
                          (Near
                             (Q.Ang.Std_Dev
                                (if Inner then R.Inner_Item else R.Outer_Item),
                              W (1)),
                           Name & ": std_dev");
                        for N in 1 .. 5 loop
                           Assert
                             (Near
                                ((if Inner then R.Inner_Grad (N)
                                  else R.Outer_Grad (N)),
                                 G (N)),
                              Name & ": gradient" & N'Image);
                        end loop;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Slabs >= 8, "rows of the slab forms were checked");
      Assert (Vcs >= 4, "rows of the V coat form were checked");
   end Test_Slab_Reference;

   procedure Test_Slab_Special
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use type I.Ang.Note_Kind;
      use type Q.Ang.Note_Kind;
      Pol  : constant PL.Polarization := PL.Ty.S;
      Near_Zero : constant I.Slab_Measured_Result :=
        I.Slab_Reflectance
          (Pol, MP (1.0, 0.0), ML (1.5, 0.001, 1000.0), MP (1.0, 0.0),
           MP (550.0, 0.0), MP (0.002, 0.001));
      Near_Pi : constant I.Slab_Measured_Result :=
        I.Slab_Transmittance
          (Pol, MP (1.0, 0.0), ML (1.5, 0.001, 1000.0), MP (1.0, 0.0),
           MP (550.0, 0.0), MP (1.5707, 0.001));
      Corr  : constant I.Slab_Measured_Result :=
        I.Slab_Reflectance
          (Pol, MP (1.1, 0.001), ML (1.5, 0.001, 1000.0, 0.001),
           MP (1.0, 0.001), MP (550.0, 0.001), MP (0.3, 0.001), 0.4);
      Indep : constant I.Slab_Measured_Result :=
        I.Slab_Reflectance
          (Pol, MP (1.1, 0.001), ML (1.5, 0.001, 1000.0, 0.001),
           MP (1.0, 0.001), MP (550.0, 0.001), MP (0.3, 0.001), 0.0);
      Bad   : constant I.Slab_Measured_Result :=
        I.Slab_Reflectance
          (Pol, MP (1.1, -1.0), ML (1.5, 0.001, 1000.0),
           MP (1.0, 0.0), MP (550.0, 0.0), MP (0.3, 0.0));
      Bad_Rho : constant I.Slab_Measured_Result :=
        I.Slab_Transmittance
          (Pol, MP (1.1, 0.0), ML (1.5, 0.001, 1000.0),
           MP (1.0, 0.0), MP (550.0, 0.0), MP (0.3, 0.0), 2.0);
      Plain_Err : constant I.Slab_Measured_Result :=
        I.Slab_Reflectance
          (Pol, MP (-1.0, 0.0), ML (1.5, 0.001, 1000.0),
           MP (1.0, 0.0), MP (550.0, 0.0), MP (0.3, 0.0));
      V_Near : constant Q.V_Coat_Measured_Result :=
        Q.V_Coat_Thicknesses
          (MQ (1.0, 0.001), MQ (1.2, 0.001), MQ (1.4, 0.001),
           MQ (1.52, 0.001), MQ (0.001, 0.001));
      V_Equal : constant Q.V_Coat_Measured_Result :=
        Q.V_Coat_Thicknesses
          (MQ (1.5, 0.001), MQ (1.5, 0.001), MQ (1.5, 0.001),
           MQ (1.5, 0.001), MQ (550.0, 0.001));
      V_Exact : constant Q.V_Coat_Measured_Result :=
        Q.V_Coat_Thicknesses
          (MQ (1.5, 0.0), MQ (1.5, 0.0), MQ (1.5, 0.0), MQ (1.5, 0.0),
           MQ (550.0, 1.0));
      V_Corr  : constant Q.V_Coat_Measured_Result :=
        Q.V_Coat_Thicknesses
          (MQ (1.0, 0.001), MQ (1.2, 0.001), MQ (1.4, 0.001),
           MQ (1.52, 0.001), MQ (550.0, 0.001), 0.4);
      V_Ind   : constant Q.V_Coat_Measured_Result :=
        Q.V_Coat_Thicknesses
          (MQ (1.0, 0.001), MQ (1.2, 0.001), MQ (1.4, 0.001),
           MQ (1.52, 0.001), MQ (550.0, 0.001), 0.0);
      V_Bad   : constant Q.V_Coat_Measured_Result :=
        Q.V_Coat_Thicknesses
          (MQ (1.0, -1.0), MQ (1.2, 0.0), MQ (1.4, 0.0), MQ (1.52, 0.0),
           MQ (550.0, 0.0));
      V_Err   : constant Q.V_Coat_Measured_Result :=
        Q.V_Coat_Thicknesses
          (MQ (-1.0, 0.0), MQ (1.2, 0.0), MQ (1.4, 0.0), MQ (1.52, 0.0),
           MQ (550.0, 0.0));
   begin
      Assert
        (Near_Zero.Ok
         and then I.Ang.Note_Of (Near_Zero.Item).Kind = I.Ang.Near_Limit
         and then I.Ang.Image (I.Ang.Note_Of (Near_Zero.Item))
                  = "near_limit: angle",
         "angle near 0 gives a note");
      Assert
        (Near_Pi.Ok
         and then I.Ang.Image (I.Ang.Note_Of (Near_Pi.Item))
                  = "near_limit: angle",
         "angle near pi/2 gives a note");
      Assert
        (Corr.Ok and then Indep.Ok
         and then I.Ang.Std_Dev (Corr.Item) /= I.Ang.Std_Dev (Indep.Item),
         "the correlation changes the std_dev of the slab");
      Assert (not Bad.Ok, "slab: negative std_dev is an error");
      Assert (not Bad_Rho.Ok, "slab: bad correlation is an error");
      Assert (not Plain_Err.Ok, "slab: a plain error is returned");
      Assert
        (V_Near.Ok
         and then Q.Ang.Note_Of (V_Near.Outer_Item).Kind = Q.Ang.Near_Limit,
         "V coat: wavelength near 0 gives a note");
      Assert (not V_Equal.Ok, "V coat: the equal point has no single slope");
      Assert
        (V_Exact.Ok
         and then Q.Ang.Std_Dev (V_Exact.Outer_Item) > 0.0
         and then Q.Ang.Std_Dev (V_Exact.Inner_Item) > 0.0,
         "V coat: exact equal indices keep the wavelength slope");
      Assert
        (V_Corr.Ok and then V_Ind.Ok
         and then Q.Ang.Std_Dev (V_Corr.Outer_Item)
                  /= Q.Ang.Std_Dev (V_Ind.Outer_Item),
         "the correlation changes the std_dev of the V coat");
      Assert (not V_Bad.Ok, "V coat: negative std_dev is an error");
      Assert (not V_Err.Ok, "V coat: a plain error is returned");
   end Test_Slab_Special;

   procedure Register_Tests (T : in out Uncertain_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Reference'Access, "Ada agrees with the reference table");
      Register_Routine
        (T, Test_Near_Limit'Access, "Ada near limit gives a note");
      Register_Routine
        (T, Test_Errors'Access, "Ada errors name the reason");
      Register_Routine
        (T, Test_Unavailable'Access, "Ada unavailable output cannot be read");
      Register_Routine
        (T, Test_Quarterwave_Reference'Access,
         "Ada quarter-wave forms agree with the reference table");
      Register_Routine
        (T, Test_Quarterwave_Special'Access,
         "Ada quarter-wave forms: near limit, seam and errors");
      Register_Routine
        (T, Test_Cascade_Reference'Access,
         "Ada cascade forms agree with the reference table");
      Register_Routine
        (T, Test_Internal_Transmittance'Access,
         "Ada internal transmittance form: bits, gradient, correlation, near limit");
      Register_Routine
        (T, Test_Cascade_Special'Access,
         "Ada cascade forms: near limit and errors");
      Register_Routine
        (T, Test_Film_Reference'Access,
         "Ada film forms agree with the reference table");
      Register_Routine
        (T, Test_Film_Special'Access,
         "Ada film forms: near limit and errors");
      Register_Routine
        (T, Test_Ellipsometry_Reference'Access,
         "Ada ellipsometry forms agree with the reference table");
      Register_Routine
        (T, Test_Ellipsometry_Special'Access,
         "Ada ellipsometry forms: near limit and errors");
      Register_Routine
        (T, Test_Interface_Reference'Access,
         "Ada interface reflectance form agrees with the reference table");
      Register_Routine
        (T, Test_Interface_Special'Access,
         "Ada interface reflectance form and complex Measured: special cases");
      Register_Routine
        (T, Test_Amplitude_Reference'Access,
         "Ada Fresnel reflection and transmission forms agree with the reference table");
      Register_Routine
        (T, Test_Amplitude_Special'Access,
         "Ada Fresnel forms: special cases");
      Register_Routine
        (T, Test_Debye_Reference'Access,
         "Ada Debye-Waller reflection form agrees with the reference table");
      Register_Routine
        (T, Test_Debye_Special'Access,
         "Ada Debye-Waller reflection form: special cases");
      Register_Routine
        (T, Test_Rough_Reference'Access,
         "Ada rough reflection, transmission and reflectance forms agree with the reference table");
      Register_Routine
        (T, Test_Rough_Special'Access,
         "Ada rough forms: special cases");
      Register_Routine
        (T, Test_Index_Reference'Access,
         "Ada normal index and interface transmittance forms agree with the reference table");
      Register_Routine
        (T, Test_Index_Special'Access,
         "Ada normal index and interface transmittance forms: special cases");
      Register_Routine
        (T, Test_Pseudo_Reference'Access,
         "Ada pseudo dielectric form agrees with the reference table");
      Register_Routine
        (T, Test_Pseudo_Special'Access,
         "Ada pseudo dielectric form: special cases");
      Register_Routine
        (T, Test_Phase_Reference'Access,
         "Ada film phase thickness form agrees with the reference table");
      Register_Routine
        (T, Test_Phase_Special'Access,
         "Ada film phase thickness form: special cases");
      Register_Routine
        (T, Test_Film8_Reference'Access,
         "Ada film amplitude and power forms agree with the reference table");
      Register_Routine
        (T, Test_Film8_Special'Access,
         "Ada film amplitude and power forms: special cases");
      Register_Routine
        (T, Test_Slab_Reference'Access,
         "Ada slab and V coat forms agree with the reference table");
      Register_Routine
        (T, Test_Slab_Special'Access,
         "Ada slab and V coat forms: special cases");
      Register_Routine
        (T, Test_Literals'Access, "Plain literals stay unambiguous");
   end Register_Tests;

end Uncertain_Tests;
