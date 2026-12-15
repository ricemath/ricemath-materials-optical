generic
package Ricemath_Materials_Optical.Tabulated with
    SPARK_Mode => Off --  Interpolation uses floating arithmetic and logarithms.
is
   type Row3 is array (1 .. 3) of Real;
   type Row2 is array (1 .. 2) of Real;
   type Table3 is array (Positive range <>) of Row3;
   type Table2 is array (Positive range <>) of Row2;
   --  Rows are [lambda, n, k]; lambda and the table share one unit.
   --  Rules in order: lambda P; each row [P, N, N] (name table); at least
   --  2 rows (table); lambda strictly increasing (table); first <= lambda
   --  <= last (lambda, no extrapolation). No No_Value case.
   function Interpolate_Nk
     (Lambda : Real; Table : Table3) return Complex_Result;
   --  n = fma(n1 - n0, t, n0), k likewise, t = (lambda - l0) / (l1 - l0);
   --  the last wavelength gives the last row; a node gives its own row.
   --  Rows are [energy, eps2], one energy unit, loss zero outside the table.
   --  Rules in order: energy P; eps_inf F; each row [P, N] (table); at
   --  least 2 rows (table); energies strictly increasing (table).
   --  No_Value: an endpoint with positive loss, or a nonfinite result.
   function Kk_Eps1
     (Energy, Eps_Inf : Real; Table : Table2) return Real_Result;
   --  eps1 = eps_inf + (2/pi) PV integral x eps2(x) / (x^2 - energy^2) dx,
   --  dimensionless, for piecewise-linear eps2.
end Ricemath_Materials_Optical.Tabulated;
