function [out, err] = drude(omega, eps_inf, omega_p, gamma)
% DRUDE Drude permittivity.
%
%   out = ricemath.materialsoptical.drude(omega, eps_inf, omega_p, gamma)
%   [out, err] = ricemath.materialsoptical.drude(omega, eps_inf, omega_p, gamma)
%
% Inputs:
%   omega - real array, scalar or the common size; unit: see the summary above
%   eps_inf - real array, scalar or the common size; unit: see the summary above
%   omega_p - real array, scalar or the common size; unit: see the summary above
%   gamma - real array, scalar or the common size; unit: see the summary above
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
    [out, err] = ricemath_materialsoptical_call('drude', omega, eps_inf, omega_p, gamma);
else
    out = ricemath_materialsoptical_call('drude', omega, eps_inf, omega_p, gamma);
end
end
