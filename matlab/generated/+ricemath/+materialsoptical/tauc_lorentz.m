function [out, err] = tauc_lorentz(energy, eps_inf, a, e0, c, eg)
% TAUC_LORENTZ Tauc-Lorentz permittivity.
%
%   out = ricemath.materialsoptical.tauc_lorentz(energy, eps_inf, a, e0, c, eg)
%   [out, err] = ricemath.materialsoptical.tauc_lorentz(energy, eps_inf, a, e0, c, eg)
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
%   err - [] on success; on a C status, out is [] and err holds status,
%   kind_name, message and the set fields of the detail.
%
% Errors:
%   One output throws ricemath:materialsoptical:<kind name>.
%   The message uses the Rust display words. Two outputs do not throw.
%
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [out, err] = ricemath_materialsoptical_call('tauc_lorentz', energy, eps_inf, a, e0, c, eg);
else
    out = ricemath_materialsoptical_call('tauc_lorentz', energy, eps_inf, a, e0, c, eg);
end
end
