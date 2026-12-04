function out = drude(omega, eps_inf, omega_p, gamma)
% DRUDE Drude permittivity.
%
%   out = ricemath.materialsoptical.drude(omega, eps_inf, omega_p, gamma)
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
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('drude', omega, eps_inf, omega_p, gamma);
end
