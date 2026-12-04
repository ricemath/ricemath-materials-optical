function [out, err] = abbe_number(n_d, n_f, n_c)
% ABBE_NUMBER Abbe number.
%
%   out = ricemath.materialsoptical.abbe_number(n_d, n_f, n_c)
%   [out, err] = ricemath.materialsoptical.abbe_number(n_d, n_f, n_c)
%
% Inputs:
%   n_d - real array, scalar or the common size; unit: see the summary above
%   n_f - real array, scalar or the common size; unit: see the summary above
%   n_c - real array, scalar or the common size; unit: see the summary above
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
    [out, err] = ricemath_materialsoptical_call('abbe_number', n_d, n_f, n_c);
else
    out = ricemath_materialsoptical_call('abbe_number', n_d, n_f, n_c);
end
end
