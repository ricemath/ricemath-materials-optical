function out = drude_lorentz(omega, omega_p, f0, gamma0, oscillators)
% DRUDE_LORENTZ Oscillator permittivity with triples.
%
%   out = ricemath.materialsoptical.drude_lorentz(omega, omega_p, f0, gamma0, oscillators)
%
% Inputs:
%   omega - real array, scalar or the common size; unit: see the summary above
%   omega_p - real array, scalar or the common size; unit: see the summary above
%   f0 - real array, scalar or the common size; unit: see the summary above
%   gamma0 - real array, scalar or the common size; unit: see the summary above
%   oscillators - real vector of rows of 3; an empty vector is allowed; unit: see the summary above
%
% Outputs:
%   out - complex array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('drude_lorentz', omega, omega_p, f0, gamma0, oscillators);
end
