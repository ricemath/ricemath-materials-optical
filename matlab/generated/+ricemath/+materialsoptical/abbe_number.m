function out = abbe_number(n_d, n_f, n_c)
% ABBE_NUMBER Abbe number.
%
%   out = ricemath.materialsoptical.abbe_number(n_d, n_f, n_c)
%
% Inputs:
%   n_d - real array, scalar or the common size; unit: see the summary above
%   n_f - real array, scalar or the common size; unit: see the summary above
%   n_c - real array, scalar or the common size; unit: see the summary above
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('abbe_number', n_d, n_f, n_c);
end
