function out = kk_eps1(energy, eps_inf, table)
% KK_EPS1 Kramers-Kronig real permittivity from energy, eps2 pairs.
%
%   out = ricemath.materialsoptical.kk_eps1(energy, eps_inf, table)
%
% Inputs:
%   energy - real array, scalar or the common size; unit: see the summary above
%   eps_inf - real array, scalar or the common size; unit: see the summary above
%   table - real vector of rows of 2; an empty vector is allowed; unit: see the summary above
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('kk_eps1', energy, eps_inf, table);
end
