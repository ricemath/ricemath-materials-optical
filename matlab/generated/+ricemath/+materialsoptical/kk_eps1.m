function [out, err] = kk_eps1(energy, eps_inf, table)
% KK_EPS1 Kramers-Kronig real permittivity from energy, eps2 pairs.
%
%   out = ricemath.materialsoptical.kk_eps1(energy, eps_inf, table)
%   [out, err] = ricemath.materialsoptical.kk_eps1(energy, eps_inf, table)
%
% Inputs:
%   energy - real array, scalar or the common size; unit: see the summary above
%   eps_inf - real array, scalar or the common size; unit: see the summary above
%   table - real vector of rows of 2; an empty vector is allowed; unit: see the summary above
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%   err - [] on success; on a C status, out is [] and err holds status,
%   kind_name, message and the set fields of the detail.
%
% Errors:
%   One output throws ricemath:materialsoptical:<kind name>.
%   The message uses the Rust display words. Two outputs do not throw.
%
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [out, err] = ricemath_materialsoptical_call('kk_eps1', energy, eps_inf, table);
else
    out = ricemath_materialsoptical_call('kk_eps1', energy, eps_inf, table);
end
end
