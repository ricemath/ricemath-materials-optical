function out = nk_from_permittivity(epsilon)
% NK_FROM_PERMITTIVITY Refractive index n + i k from permittivity.
%
%   out = ricemath.materialsoptical.nk_from_permittivity(epsilon)
%
% Inputs:
%   epsilon - complex array; unit: see the summary above
%
% Outputs:
%   out - complex array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('nk_from_permittivity', epsilon);
end
