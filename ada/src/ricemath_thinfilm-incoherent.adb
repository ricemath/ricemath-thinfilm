with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Incoherent
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   use P;

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi : constant Real := Real (Long_Float'(Ada.Numerics.Pi));

   Not_Converging : constant String :=
     "the reflection series does not converge";

   Ok_Status : constant Status := (Ok => True);

   function Check_Layer (Name : String; L : Layer) return Status is
      S : constant Status := Check_Index (Name, L.Index);
   begin
      return (if S.Ok then Check_Non_Negative (Name, L.Thickness) else S);
   end Check_Layer;

   function Check_Angle (Angle : Real) return Status
   is (if Angle - Angle /= 0.0
       then (Ok => False, Failure => Invalid ("angle", "must be finite"))
       elsif Angle >= 0.0 and then Angle < Pi * 0.5
       then Ok_Status
       else
         (Ok      => False,
          Failure =>
            Invalid ("angle", "must be at least 0 and less than pi/2")));

   function Check_Unit (Name : String; V : Real) return Status
   is (if V - V /= 0.0
       then (Ok => False, Failure => Invalid (Name, "must be finite"))
       elsif V >= 0.0 and then V <= 1.0
       then Ok_Status
       else (Ok => False, Failure => Invalid (Name, "must be in [0, 1]")));

   function Failed (S : Status) return Result
   is ((Ok => False, Failure => S.Failure));

   function Check_Common
     (Exit_Index : Real; Wavelength : Real; Angle : Real) return Status
   is
      S : Status := Check_Positive ("exit", Exit_Index);
   begin
      if S.Ok then
         S := Check_Positive ("wavelength", Wavelength);
      end if;
      if S.Ok then
         S := Check_Angle (Angle);
      end if;
      return S;
   end Check_Common;

   function Internal_Of
     (Index : Complex; D, Xi, Wavelength : Real) return Result
   is
      Q : constant Complex := Q_Of (Index, Xi);
      X : constant Real := ((Pi * (2.0 * 2.0)) * (D / Wavelength)) * Q.Im;
   begin
      return Real_Value (Fn.Exp (-X));
   end Internal_Of;

   function Cascade_R_Of (Rf, Tf, Rfb, Tfb, Rb, A : Real) return Result is
      A2  : constant Real := A * A;
      Den : constant Real := 1.0 - (Rfb * Rb) * A2;
   begin
      if Den > 0.0 then
         return Real_Value (Rf + ((Tf * Tfb) * (Rb * A2)) / Den);
      end if;
      return (Ok => False, Failure => No_Value_Error (Not_Converging));
   end Cascade_R_Of;

   function Cascade_T_Of (Tf, Rfb, Rb, Tb, A : Real) return Result is
      Den : constant Real := 1.0 - (Rfb * Rb) * (A * A);
   begin
      if Den > 0.0 then
         return Real_Value (((Tf * Tb) * A) / Den);
      end if;
      return (Ok => False, Failure => No_Value_Error (Not_Converging));
   end Cascade_T_Of;

   type Pair (Ok : Boolean := True) is record
      case Ok is
         when True =>
            R, T : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  (R, T) of one bare interface; coefficients are computed twice as in the Rust code.
   function Bare_Interface
     (Pol : Polarization; Ni, Nt : Complex; Xi : Real) return Pair
   is
      R  : constant Real := Norm_Sqr (Coefficients (Pol, Ni, Nt, Xi).R);
      Tr : constant Result :=
        Power_Transmittance
          (Pol, Coefficients (Pol, Ni, Nt, Xi).T, Ni, Nt, Xi);
   begin
      if not Tr.Ok then
         return (Ok => False, Failure => Tr.Failure);
      end if;
      return (Ok => True, R => R, T => Tr.Value);
   end Bare_Interface;

   type Slab_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            R, T : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Slab_Terms
     (Pol        : Polarization;
      Ambient    : Real;
      Slab       : Layer;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real;
      Want_R     : Boolean) return Slab_Result
   is
      Xi : constant Real := Ambient * Fn.Sin (Angle);
      N0 : constant Complex := (Re => Ambient, Im => 0.0);
      Ne : constant Complex := (Re => Exit_Index, Im => 0.0);
      F  : constant Pair := Bare_Interface (Pol, N0, Slab.Index, Xi);
      Fb : constant Pair :=
        (if F.Ok then Bare_Interface (Pol, Slab.Index, N0, Xi) else F);
      B  : constant Pair :=
        (if Fb.Ok then Bare_Interface (Pol, Slab.Index, Ne, Xi) else Fb);
   begin
      if not B.Ok then
         return (Ok => False, Failure => B.Failure);
      end if;
      declare
         A : constant Result :=
           Internal_Of (Slab.Index, Slab.Thickness, Xi, Wavelength);
         C : constant Result :=
           (if not A.Ok
            then A
            elsif Want_R
            then Cascade_R_Of (F.R, F.T, Fb.R, Fb.T, B.R, A.Value)
            else Cascade_T_Of (F.T, Fb.R, B.R, B.T, A.Value));
      begin
         if not C.Ok then
            return (Ok => False, Failure => C.Failure);
         end if;
         return (Ok => True, R => C.Value, T => C.Value);
      end;
   end Slab_Terms;

   function Slab_Value
     (Pol        : Polarization;
      Ambient    : Real;
      Slab       : Layer;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real;
      Want_R     : Boolean) return Result
   is
      S : Status := Check_Positive ("ambient", Ambient);
   begin
      if S.Ok then
         S := Check_Layer ("slab", Slab);
      end if;
      if S.Ok then
         S := Check_Common (Exit_Index, Wavelength, Angle);
      end if;
      if not S.Ok then
         return Failed (S);
      end if;
      declare
         T : constant Slab_Result :=
           Slab_Terms
             (Pol, Ambient, Slab, Exit_Index, Wavelength, Angle, Want_R);
      begin
         return
           (if T.Ok
            then (Ok => True, Value => T.R)
            else (Ok => False, Failure => T.Failure));
      end;
   end Slab_Value;

   function Internal_Transmittance
     (L : Layer; Tangential_Index, Wavelength : Real) return Result
   is
      S : Status := Check_Layer ("layer", L);
   begin
      if S.Ok then
         S := Check_Non_Negative ("tangential_index", Tangential_Index);
      end if;
      if S.Ok then
         S := Check_Positive ("wavelength", Wavelength);
      end if;
      if not S.Ok then
         return Failed (S);
      end if;
      return Internal_Of (L.Index, L.Thickness, Tangential_Index, Wavelength);
   end Internal_Transmittance;

   function Cascade_Reflectance
     (Front_Reflectance        : Real;
      Front_Transmittance      : Real;
      Front_Reflectance_Back   : Real;
      Front_Transmittance_Back : Real;
      Back_Reflectance         : Real;
      Internal                 : Real) return Result
   is
      S : Status := Check_Unit ("front_reflectance", Front_Reflectance);
   begin
      if S.Ok then
         S := Check_Unit ("front_transmittance", Front_Transmittance);
      end if;
      if S.Ok then
         S := Check_Unit ("front_reflectance_back", Front_Reflectance_Back);
      end if;
      if S.Ok then
         S :=
           Check_Unit ("front_transmittance_back", Front_Transmittance_Back);
      end if;
      if S.Ok then
         S := Check_Unit ("back_reflectance", Back_Reflectance);
      end if;
      if S.Ok then
         S := Check_Unit ("internal", Internal);
      end if;
      if not S.Ok then
         return Failed (S);
      end if;
      return
        Cascade_R_Of
          (Front_Reflectance,
           Front_Transmittance,
           Front_Reflectance_Back,
           Front_Transmittance_Back,
           Back_Reflectance,
           Internal);
   end Cascade_Reflectance;

   function Cascade_Transmittance
     (Front_Transmittance    : Real;
      Front_Reflectance_Back : Real;
      Back_Reflectance       : Real;
      Back_Transmittance     : Real;
      Internal               : Real) return Result
   is
      S : Status := Check_Unit ("front_transmittance", Front_Transmittance);
   begin
      if S.Ok then
         S := Check_Unit ("front_reflectance_back", Front_Reflectance_Back);
      end if;
      if S.Ok then
         S := Check_Unit ("back_reflectance", Back_Reflectance);
      end if;
      if S.Ok then
         S := Check_Unit ("back_transmittance", Back_Transmittance);
      end if;
      if S.Ok then
         S := Check_Unit ("internal", Internal);
      end if;
      if not S.Ok then
         return Failed (S);
      end if;
      return
        Cascade_T_Of
          (Front_Transmittance,
           Front_Reflectance_Back,
           Back_Reflectance,
           Back_Transmittance,
           Internal);
   end Cascade_Transmittance;

   function Slab_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Slab       : Layer;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result
   is (Slab_Value (Pol, Ambient, Slab, Exit_Index, Wavelength, Angle, True));

   function Slab_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Slab       : Layer;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result
   is (Slab_Value (Pol, Ambient, Slab, Exit_Index, Wavelength, Angle, False));

   function Stack_Terms
     (Pol        : Polarization;
      Ambient    : Real;
      Layers     : Layer_Array;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Slab_Result
   is
      S : Status := Check_Positive ("ambient", Ambient);
   begin
      for L of Layers loop
         if S.Ok then
            S := Check_Layer ("layers", L);
         end if;
      end loop;
      if S.Ok then
         S := Check_Common (Exit_Index, Wavelength, Angle);
      end if;
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Xi   : constant Real := Ambient * Fn.Sin (Angle);
         N0   : constant Complex := (Re => Ambient, Im => 0.0);
         Last : constant Complex :=
           (if Layers'Length = 0 then N0 else Layers (Layers'Last).Index);
         Bk   : constant Pair :=
           Bare_Interface (Pol, Last, (Re => Exit_Index, Im => 0.0), Xi);
         Rb   : Real;
         Tb   : Real;
      begin
         if not Bk.Ok then
            return (Ok => False, Failure => Bk.Failure);
         end if;
         Rb := Bk.R;
         Tb := Bk.T;
         for I in reverse Layers'Range loop
            declare
               Above : constant Complex :=
                 (if I = Layers'First then N0 else Layers (I - 1).Index);
               Lay   : constant Layer := Layers (I);
               F     : constant Pair :=
                 Bare_Interface (Pol, Above, Lay.Index, Xi);
               Fb    : constant Pair :=
                 (if F.Ok
                  then Bare_Interface (Pol, Lay.Index, Above, Xi)
                  else F);
            begin
               if not Fb.Ok then
                  return (Ok => False, Failure => Fb.Failure);
               end if;
               declare
                  A : constant Result :=
                    Internal_Of (Lay.Index, Lay.Thickness, Xi, Wavelength);
                  R : constant Result :=
                    (if A.Ok
                     then Cascade_R_Of (F.R, F.T, Fb.R, Fb.T, Rb, A.Value)
                     else A);
                  T : constant Result :=
                    (if R.Ok
                     then Cascade_T_Of (F.T, Fb.R, Rb, Tb, A.Value)
                     else R);
               begin
                  if not T.Ok then
                     return (Ok => False, Failure => T.Failure);
                  end if;
                  Tb := T.Value;
                  Rb := R.Value;
               end;
            end;
         end loop;
         return (Ok => True, R => Rb, T => Tb);
      end;
   end Stack_Terms;

   function Incoherent_Stack_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Layers     : Layer_Array;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result
   is
      T : constant Slab_Result :=
        Stack_Terms (Pol, Ambient, Layers, Exit_Index, Wavelength, Angle);
   begin
      return
        (if T.Ok
         then (Ok => True, Value => T.R)
         else (Ok => False, Failure => T.Failure));
   end Incoherent_Stack_Reflectance;

   function Incoherent_Stack_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Layers     : Layer_Array;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result
   is
      T : constant Slab_Result :=
        Stack_Terms (Pol, Ambient, Layers, Exit_Index, Wavelength, Angle);
   begin
      return
        (if T.Ok
         then (Ok => True, Value => T.T)
         else (Ok => False, Failure => T.Failure));
   end Incoherent_Stack_Transmittance;

   function Incoherent_Stack_Absorptance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Layers     : Layer_Array;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result
   is
      T : constant Slab_Result :=
        Stack_Terms (Pol, Ambient, Layers, Exit_Index, Wavelength, Angle);
   begin
      return
        (if T.Ok
         then Real_Value (1.0 - T.R - T.T)
         else (Ok => False, Failure => T.Failure));
   end Incoherent_Stack_Absorptance;

   ---------------------------------------------------------------------------
   --  Uncertain forms
   ---------------------------------------------------------------------------

   type Vec is array (1 .. 6) of Real;
   type Name_Ref is access constant String;
   type Name_List is array (Positive range <>) of Name_Ref;

   N1 : aliased constant String := "front_reflectance";
   N2 : aliased constant String := "front_transmittance";
   N3 : aliased constant String := "front_reflectance_back";
   N4 : aliased constant String := "front_transmittance_back";
   N5 : aliased constant String := "back_reflectance";
   N6 : aliased constant String := "internal";

   IT1 : aliased constant String := "layer.index.re";
   IT2 : aliased constant String := "layer.index.im";
   IT3 : aliased constant String := "layer.thickness";
   IT4 : aliased constant String := "tangential_index";
   IT5 : aliased constant String := "wavelength";

   T_N1 : aliased constant String := "front_transmittance";
   T_N4 : aliased constant String := "back_transmittance";

   function Finite (V : Real) return Boolean
   is (V - V = 0.0);

   --  Std_Dev and Rho checks, before any other work.
   function Check_Spread (U : Vec; N : Positive; Rho : Real) return Status is
   begin
      for I in 1 .. N loop
         if not Finite (U (I)) or else U (I) < 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      if not Finite (Rho)
        or else Rho > 1.0
        or else Rho < -1.0
        or else Rho * Real (N - 1) < -1.0
      then
         return
           (Ok      => False,
            Failure => Invalid ("correlation", "not a correlation matrix"));
      end if;
      return (Ok => True);
   end Check_Spread;

   --  Std_Dev of the sum of G (I) x (I): the full gradient, 1 on the diagonal of the
   --  correlation matrix and Rho elsewhere.
   function Deviation (G, U : Vec; N : Positive; Rho : Real) return Real is
      Sum : Real := 0.0;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            Sum :=
              Sum
              + G (I) * U (I) * G (J) * U (J) * (if I = J then 1.0 else Rho);
         end loop;
      end loop;
      return Fn.Sqrt (Real'Max (Sum, 0.0));
   end Deviation;

   function Finish
     (Nominal : Real;
      G, V, U : Vec;
      N       : Positive;
      Rho     : Real;
      Names   : Name_List) return Cascade_Measured_Result
   is
      Nt : Ang.Note := (others => <>);
      Gr : Cascade_Gradient := [others => 0.0];
   begin
      for I in 1 .. N loop
         if U (I) > 0.0 and then not Finite (G (I)) then
            return
              (Ok   => True,
               Item => Ang.Make_Unavailable (Names (I).all),
               Grad => Gr);
         end if;
      end loop;
      --  The limit of 0 first, then the limit of 1, as the Rust core does.
      for I in 1 .. N loop
         if U (I) > 0.0 and then V (I) - 2.0 * U (I) <= 0.0 then
            Nt := (Kind => Ang.Near_Limit, Detail => To_Text (Names (I).all));
            exit;
         end if;
      end loop;
      if Ang."=" (Nt.Kind, Ang.Clear) then
         for I in 1 .. N loop
            if U (I) > 0.0 and then V (I) + 2.0 * U (I) >= 1.0 then
               Nt :=
                 (Kind => Ang.Near_Limit, Detail => To_Text (Names (I).all));
               exit;
            end if;
         end loop;
      end if;
      declare
         Sd : constant Real := Deviation (G, U, N, Rho);
      begin
         if not Finite (Sd) then
            return
              (Ok   => True,
               Item =>
                 Ang.Make_Unavailable
                   ("input uncertainty gives a nonfinite std_dev"),
               Grad => Gr);
         end if;
         for I in 1 .. N loop
            Gr (I) := G (I);
         end loop;
         return
           (Ok => True, Item => Ang.Make_Output (Nominal, Sd, Nt), Grad => Gr);
      end;
   end Finish;

   function Cascade_Reflectance
     (Front_Reflectance        : Measured;
      Front_Transmittance      : Measured;
      Front_Reflectance_Back   : Measured;
      Front_Transmittance_Back : Measured;
      Back_Reflectance         : Measured;
      Internal                 : Measured;
      Rho                      : Real := 0.0) return Cascade_Measured_Result
   is
      A : constant array (1 .. 6) of Measured :=
        [Front_Reflectance,
         Front_Transmittance,
         Front_Reflectance_Back,
         Front_Transmittance_Back,
         Back_Reflectance,
         Internal];
      U : Vec;
      V : Vec;
   begin
      for I in 1 .. 6 loop
         U (I) := A (I).Std_Dev;
         V (I) := A (I).Value;
      end loop;
      declare
         S : constant Status := Check_Spread (U, 6, Rho);
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
      end;
      declare
         Plain : constant Result :=
           Cascade_Reflectance (V (1), V (2), V (3), V (4), V (5), V (6));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            A2  : constant Real := V (6) * V (6);
            Den : constant Real := 1.0 - (V (3) * V (5)) * A2;
            Num : constant Real := (V (2) * V (4)) * (V (5) * A2);
            Q   : constant Real := Num / Den;
            G   : constant Vec :=
              [1.0,
               (V (4) * (V (5) * A2)) / Den,
               Q * (V (5) * A2) / Den,
               (V (2) * (V (5) * A2)) / Den,
               ((V (2) * V (4)) * A2) / Den + Q * (V (3) * A2) / Den,
               (2.0 * V (6))
               * ((V (2) * V (4)) * V (5))
               / Den
               + Q * (2.0 * V (6)) * (V (3) * V (5)) / Den];
         begin
            return
              Finish
                (Plain.Value,
                 G,
                 V,
                 U,
                 6,
                 Rho,
                 [N1'Access,
                  N2'Access,
                  N3'Access,
                  N4'Access,
                  N5'Access,
                  N6'Access]);
         end;
      end;
   end Cascade_Reflectance;

   function Cascade_Transmittance
     (Front_Transmittance    : Measured;
      Front_Reflectance_Back : Measured;
      Back_Reflectance       : Measured;
      Back_Transmittance     : Measured;
      Internal               : Measured;
      Rho                    : Real := 0.0) return Cascade_Measured_Result
   is
      A : constant array (1 .. 5) of Measured :=
        [Front_Transmittance,
         Front_Reflectance_Back,
         Back_Reflectance,
         Back_Transmittance,
         Internal];
      U : Vec := [others => 0.0];
      V : Vec := [others => 0.0];
   begin
      for I in 1 .. 5 loop
         U (I) := A (I).Std_Dev;
         V (I) := A (I).Value;
      end loop;
      declare
         S : constant Status := Check_Spread (U, 5, Rho);
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
      end;
      declare
         Plain : constant Result :=
           Cascade_Transmittance (V (1), V (2), V (3), V (4), V (5));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            A2  : constant Real := V (5) * V (5);
            Den : constant Real := 1.0 - (V (2) * V (3)) * A2;
            T   : constant Real := Plain.Value;
            G   : constant Vec :=
              [(V (4) * V (5)) / Den,
               T * (V (3) * A2) / Den,
               T * (V (2) * A2) / Den,
               (V (1) * V (5)) / Den,
               (V (1) * V (4))
               / Den
               + T * (2.0 * V (5)) * (V (2) * V (3)) / Den,
               0.0];
         begin
            return
              Finish
                (T,
                 G,
                 V,
                 U,
                 5,
                 Rho,
                 [T_N1'Access, N3'Access, N5'Access, T_N4'Access, N6'Access]);
         end;
      end;
   end Cascade_Transmittance;

   function Internal_Transmittance
     (L                            : Measured_Layer;
      Tangential_Index, Wavelength : Measured;
      Rho                          : Real := 0.0)
      return Internal_Measured_Result
   is
      A     : constant array (1 .. 5) of Measured :=
        [L.Index_Re, L.Index_Im, L.Thickness, Tangential_Index, Wavelength];
      U     : Vec := [others => 0.0];
      V     : Vec := [others => 0.0];
      Names : constant Name_List :=
        [IT1'Access, IT2'Access, IT3'Access, IT4'Access, IT5'Access];
   begin
      for I in 1 .. 5 loop
         U (I) := A (I).Std_Dev;
         V (I) := A (I).Value;
      end loop;
      declare
         S : constant Status := Check_Spread (U, 5, Rho);
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
      end;
      declare
         Plain : constant Result :=
           Internal_Transmittance
             ((Index => (Re => V (1), Im => V (2)), Thickness => V (3)),
              V (4),
              V (5));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            N   : constant Complex := (Re => V (1), Im => V (2));
            Q   : constant Complex := Q_Of (N, V (4));
            --  dq = (N dN - xi dxi) / q, so the slopes of Im q follow.
            Nq  : constant Complex := N / Q;
            Xq  : constant Complex := (Re => -V (4), Im => 0.0) / Q;
            K   : constant Real := 4.0 * Pi * V (3) / V (5);
            Gq  : constant Vec := [Nq.Im, Nq.Re, 0.0, Xq.Im, 0.0, 0.0];
            Nom : constant Real := Plain.Value;
            G   : Vec;
         begin
            G (1) := -Nom * K * Gq (1);
            G (2) := -Nom * K * Gq (2);
            G (3) := -Nom * (4.0 * Pi / V (5)) * Q.Im;
            G (4) := -Nom * K * Gq (4);
            G (5) := Nom * (4.0 * Pi * V (3) / (V (5) * V (5))) * Q.Im;
            G (6) := 0.0;
            declare
               Gr : Internal_Gradient := [others => 0.0];
               Nt : Ang.Note := (others => <>);
            begin
               for I in 1 .. 5 loop
                  if not Finite (G (I)) then
                     return
                       (Ok   => True,
                        Item => Ang.Make_Unavailable (Names (I).all),
                        Grad => Gr);
                  end if;
               end loop;
               for I in 1 .. 5 loop
                  if U (I) > 0.0 and then V (I) - 2.0 * U (I) <= 0.0 then
                     Nt :=
                       (Kind   => Ang.Near_Limit,
                        Detail => To_Text (Names (I).all));
                     exit;
                  end if;
               end loop;
               declare
                  Sd : constant Real := Deviation (G, U, 5, Rho);
               begin
                  if not Finite (Sd) then
                     return
                       (Ok   => True,
                        Item =>
                          Ang.Make_Unavailable
                            ("input uncertainty gives a nonfinite std_dev"),
                        Grad => Gr);
                  end if;
                  for I in 1 .. 5 loop
                     Gr (I) := G (I);
                  end loop;
                  return
                    (Ok   => True,
                     Item => Ang.Make_Output (Nom, Sd, Nt),
                     Grad => Gr);
               end;
            end;
         end;
      end;
   end Internal_Transmittance;

   ---------------------------------------------------------------------------
   --  Bare slab: the chain rule over the interface, internal and cascade forms
   ---------------------------------------------------------------------------

   type Vec7 is array (1 .. 7) of Real;
   type Slots is array (1 .. 4) of Natural;

   SN1 : aliased constant String := "ambient";
   SN2 : aliased constant String := "slab.index.re";
   SN3 : aliased constant String := "slab.index.im";
   SN4 : aliased constant String := "slab.thickness";
   SN5 : aliased constant String := "exit";
   SN6 : aliased constant String := "wavelength";
   SN7 : aliased constant String := "angle";

   S_Names : constant Name_List :=
     [SN1'Access,
      SN2'Access,
      SN3'Access,
      SN4'Access,
      SN5'Access,
      SN6'Access,
      SN7'Access];

   --  d/dx of a function of (inc re, inc im, tr re, tr im, xi); Map names the input of
   --  the slab (0 for a constant) behind each of the four index parts; Dxi is d xi / dx.
   function Pull
     (Gi : P.Interface_Gradient; Map : Slots; Dxi : Vec7) return Vec7
   is
      R : Vec7 := [others => 0.0];
   begin
      for K in 1 .. 4 loop
         if Map (K) /= 0 then
            R (Map (K)) := R (Map (K)) + Gi (K);
         end if;
      end loop;
      for I in 1 .. 7 loop
         R (I) := R (I) + Gi (5) * Dxi (I);
      end loop;
      return R;
   end Pull;

   function Slab_Run
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Slab       : Measured_Layer;
      Exit_Index : Measured;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real;
      Want_R     : Boolean) return Slab_Measured_Result
   is
      A : constant array (1 .. 7) of Measured :=
        [Ambient,
         Slab.Index_Re,
         Slab.Index_Im,
         Slab.Thickness,
         Exit_Index,
         Wavelength,
         Angle];
      U : Vec7;
      V : Vec7;

      procedure Check_Inputs (Failure : out Error; Bad : out Boolean) is
      begin
         Bad := True;
         for I in 1 .. 7 loop
            if not Finite (U (I)) or else U (I) < 0.0 then
               Failure :=
                 Invalid ("std_dev", "must be finite and not negative");
               return;
            end if;
         end loop;
         if not Finite (Rho)
           or else Rho > 1.0
           or else Rho < -1.0
           or else Rho * 6.0 < -1.0
         then
            Failure := Invalid ("correlation", "not a correlation matrix");
            return;
         end if;
         Failure := No_Value_Error ("none");
         Bad := False;
      end Check_Inputs;

      Failure : Error;
      Bad     : Boolean;
   begin
      for I in 1 .. 7 loop
         U (I) := A (I).Std_Dev;
         V (I) := A (I).Value;
      end loop;
      Check_Inputs (Failure, Bad);
      if Bad then
         return (Ok => False, Failure => Failure);
      end if;
      declare
         Layer_V : constant Layer :=
           (Index => (Re => V (2), Im => V (3)), Thickness => V (4));
         Plain   : constant Result :=
           (if Want_R
            then Slab_Reflectance (Pol, V (1), Layer_V, V (5), V (6), V (7))
            else
              Slab_Transmittance (Pol, V (1), Layer_V, V (5), V (6), V (7)));
         Xi      : constant Real := V (1) * Fn.Sin (V (7));
         Dxi     : constant Vec7 :=
           [Fn.Sin (V (7)), 0.0, 0.0, 0.0, 0.0, 0.0, V (1) * Fn.Cos (V (7))];
         Gone    : constant Slab_Measured_Result :=
           (Ok      => False,
            Failure =>
              No_Value_Error ("a slope of the slab has no direction"));

         function Pm (X : Real) return P.Measured
         is (Value => X, Std_Dev => 0.0);
         function Pc (Re, Im : Real) return P.Measured_Complex
         is (Re => Pm (Re), Im => Pm (Im));
         function Z (X : Real) return Measured
         is (Value => X, Std_Dev => 0.0);

         N0 : constant P.Measured_Complex := Pc (V (1), 0.0);
         Ns : constant P.Measured_Complex := Pc (V (2), V (3));
         Ne : constant P.Measured_Complex := Pc (V (5), 0.0);
         Xm : constant P.Measured := Pm (Xi);

         function Bad (R : P.Interface_Measured_Result) return Boolean
         is (not R.Ok
             or else P.Ang."="
                       (P.Ang.Note_Of (R.Item).Kind, P.Ang.Unavailable));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Fr : constant P.Interface_Measured_Result :=
              P.Interface_Reflectance (Pol, N0, Ns, Xm);
            Ft : constant P.Interface_Measured_Result :=
              P.Interface_Transmittance (Pol, N0, Ns, Xm);
            Br : constant P.Interface_Measured_Result :=
              P.Interface_Reflectance (Pol, Ns, N0, Xm);
            Bt : constant P.Interface_Measured_Result :=
              P.Interface_Transmittance (Pol, Ns, N0, Xm);
            Er : constant P.Interface_Measured_Result :=
              P.Interface_Reflectance (Pol, Ns, Ne, Xm);
            Et : constant P.Interface_Measured_Result :=
              P.Interface_Transmittance (Pol, Ns, Ne, Xm);
            It : constant Internal_Measured_Result :=
              Internal_Transmittance
                ((Index_Re  => Z (V (2)),
                  Index_Im  => Z (V (3)),
                  Thickness => Z (V (4))),
                 Z (Xi),
                 Z (V (6)));

            function Unusable return Boolean
            is (Bad (Fr)
                or else Bad (Ft)
                or else Bad (Br)
                or else Bad (Bt)
                or else Bad (Er)
                or else Bad (Et)
                or else not It.Ok
                or else Ang."=" (Ang.Note_Of (It.Item).Kind, Ang.Unavailable));

         begin
            if Unusable then
               return Gone;
            end if;
            declare
               Gfr  : constant Vec7 := Pull (Fr.Grad, [1, 0, 2, 3], Dxi);
               Gft  : constant Vec7 := Pull (Ft.Grad, [1, 0, 2, 3], Dxi);
               Gbr  : constant Vec7 := Pull (Br.Grad, [2, 3, 1, 0], Dxi);
               Gbt  : constant Vec7 := Pull (Bt.Grad, [2, 3, 1, 0], Dxi);
               Ger  : constant Vec7 := Pull (Er.Grad, [2, 3, 5, 0], Dxi);
               Get  : constant Vec7 := Pull (Et.Grad, [2, 3, 5, 0], Dxi);
               Gint : Vec7 :=
                 [2      => It.Grad (1),
                  3      => It.Grad (2),
                  4      => It.Grad (3),
                  6      => It.Grad (5),
                  others => 0.0];
               Cas  : Cascade_Measured_Result;
               G    : Vec7 := [others => 0.0];
               Nt   : Ang.Note := (others => <>);
               Gr   : Slab_Gradient := [others => 0.0];
               Sum  : Real := 0.0;
               Gc   : array (1 .. 6) of Vec7 := [others => [others => 0.0]];
               Nc   : Positive;

               function First_Nonfinite return Natural is
               begin
                  for I in 1 .. 7 loop
                     if not Finite (G (I)) then
                        return I;
                     end if;
                  end loop;
                  return 0;
               end First_Nonfinite;

               procedure Find_Note is
               begin
                  for I in 1 .. 7 loop
                     if U (I) > 0.0
                       and then (V (I) - 2.0 * U (I) <= 0.0
                                 or else (I = 7
                                          and then V (I) + 2.0 * U (I)
                                                   >= Pi * 0.5))
                     then
                        Nt :=
                          (Kind   => Ang.Near_Limit,
                           Detail => To_Text (S_Names (I).all));
                        exit;
                     end if;
                  end loop;
               end Find_Note;

            begin
               for I in 1 .. 7 loop
                  Gint (I) := Gint (I) + It.Grad (4) * Dxi (I);
               end loop;
               if Want_R then
                  Cas :=
                    Cascade_Reflectance
                      (Z (P.Ang.Value (Fr.Item)),
                       Z (P.Ang.Value (Ft.Item)),
                       Z (P.Ang.Value (Br.Item)),
                       Z (P.Ang.Value (Bt.Item)),
                       Z (P.Ang.Value (Er.Item)),
                       Z (Ang.Value (It.Item)));
                  Gc := [Gfr, Gft, Gbr, Gbt, Ger, Gint];
                  Nc := 6;
               else
                  Cas :=
                    Cascade_Transmittance
                      (Z (P.Ang.Value (Ft.Item)),
                       Z (P.Ang.Value (Br.Item)),
                       Z (P.Ang.Value (Er.Item)),
                       Z (P.Ang.Value (Et.Item)),
                       Z (Ang.Value (It.Item)));
                  Gc := [Gft, Gbr, Ger, Get, Gint, [others => 0.0]];
                  Nc := 5;
               end if;
               if not Cas.Ok
                 or else Ang."=" (Ang.Note_Of (Cas.Item).Kind, Ang.Unavailable)
               then
                  return Gone;
               end if;
               for I in 1 .. 7 loop
                  for K in 1 .. Nc loop
                     G (I) := G (I) + Cas.Grad (K) * Gc (K) (I);
                  end loop;
               end loop;
               declare
                  Bad_I : constant Natural := First_Nonfinite;
               begin
                  if Bad_I /= 0 then
                     return
                       (Ok   => True,
                        Item => Ang.Make_Unavailable (S_Names (Bad_I).all),
                        Grad => Gr);
                  end if;
               end;
               Find_Note;
               for I in 1 .. 7 loop
                  for J in 1 .. 7 loop
                     if U (I) > 0.0 and then U (J) > 0.0 then
                        Sum :=
                          Sum
                          + G (I)
                            * U (I)
                            * G (J)
                            * U (J)
                            * (if I = J then 1.0 else Rho);
                     end if;
                  end loop;
               end loop;
               declare
                  Sd : constant Real := Fn.Sqrt (Real'Max (Sum, 0.0));
               begin
                  if not Finite (Sd) then
                     return
                       (Ok   => True,
                        Item =>
                          Ang.Make_Unavailable
                            ("input uncertainty gives a nonfinite std_dev"),
                        Grad => Gr);
                  end if;
                  for I in 1 .. 7 loop
                     Gr (I) := G (I);
                  end loop;
                  return
                    (Ok   => True,
                     Item => Ang.Make_Output (Plain.Value, Sd, Nt),
                     Grad => Gr);
               end;
            end;
         end;
      end;
   end Slab_Run;

   function Slab_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Slab       : Measured_Layer;
      Exit_Index : Measured;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Slab_Measured_Result
   is (Slab_Run
         (Pol, Ambient, Slab, Exit_Index, Wavelength, Angle, Rho, True));

   function Slab_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Slab       : Measured_Layer;
      Exit_Index : Measured;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Slab_Measured_Result
   is (Slab_Run
         (Pol, Ambient, Slab, Exit_Index, Wavelength, Angle, Rho, False));

end Ricemath_Thinfilm.Incoherent;
