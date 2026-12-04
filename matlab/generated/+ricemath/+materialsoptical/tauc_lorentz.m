function out = tauc_lorentz(energy, eps_inf, a, e0, c, eg)
% TAUC_LORENTZ Tauc-Lorentz permittivity.
%
%   out = ricemath.materialsoptical.tauc_lorentz(energy, eps_inf, a, e0, c, eg)
%
% Inputs:
%   energy - real array, scalar or the common size; unit: see the summary above
%   eps_inf - real array, scalar or the common size; unit: see the summary above
%   a - real array, scalar or the common size; unit: see the summary above
%   e0 - real array, scalar or the common size; unit: see the summary above
%   c - real array, scalar or the common size; unit: see the summary above
%   eg - real array, scalar or the common size; unit: see the summary above
%
% Outputs:
%   out - complex array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('tauc_lorentz', energy, eps_inf, a, e0, c, eg);
end
