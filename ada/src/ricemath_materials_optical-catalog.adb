with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Catalog is
   package Check is new Checks;
   function Material_At (Index : Natural) return Material_Access
   is (if Index in Materials'Range
       then Materials (Index)
       else null);
   function Find (Name : String) return Material_Access is
   begin
      for Item of Materials loop
         if Item.Name.all = Name then
            return Item;
         end if;
      end loop;
      return null;
   end Find;
   function Refractive_Index
     (Item : Material; Lambda_Um : Real) return Real_Result
   is
      L : constant Real_Result :=
        Check.Validate ("lambda_um", Lambda_Um, Check.F);
   begin
      if not L.Is_Ok then
         return L;
      end if;
      if not (Item.Range_Um (1) <= Long_Float (Lambda_Um)
              and then Long_Float (Lambda_Um) <= Item.Range_Um (2))
      then
         return
           Check.Real_Errors.Invalid
             ("lambda_um", "must be inside the material wavelength range");
      end if;
      if Item.Coefficients'Length > 17 then
         return
           Check.Real_Errors.Invalid
             ("coefficients", "must have at most 17 entries");
      end if;
      declare
         N : constant F64.Result :=
           Evaluate
             (Item.Formula, Item.Coefficients.all, Long_Float (Lambda_Um));
      begin
         if N.Is_Ok then
            return Check.Success (Real (N.Value));
         end if;
         return (False, N.Kind, N.Name_Length, N.Reason_Length, N.Failure);
      end;
   end Refractive_Index;
end Ricemath_Materials_Optical.Catalog;
