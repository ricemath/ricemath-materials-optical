function out = lorentz(omega, eps_inf, oscillators)
% LORENTZ Oscillator permittivity with triples.
%
%   out = ricemath.materialsoptical.lorentz(omega, eps_inf, oscillators)
%
% Inputs:
%   omega - real array, scalar or the common size; unit: see the summary above
%   eps_inf - real array, scalar or the common size; unit: see the summary above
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
out = ricemath_materialsoptical_call('lorentz', omega, eps_inf, oscillators);
end
