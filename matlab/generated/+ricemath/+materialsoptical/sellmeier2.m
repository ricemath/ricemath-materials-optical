function [out, err] = sellmeier2(lambda, a, terms)
% SELLMEIER2 Index model; derivatives return `[n, dn, d2n]`.
%
%   out = ricemath.materialsoptical.sellmeier2(lambda, a, terms)
%   [out, err] = ricemath.materialsoptical.sellmeier2(lambda, a, terms)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   a - real array, scalar or the common size; unit: see the summary above
%   terms - real vector of rows of 2; an empty vector is allowed; unit: see the summary above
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
    [out, err] = ricemath_materialsoptical_call('sellmeier2', lambda, a, terms);
else
    out = ricemath_materialsoptical_call('sellmeier2', lambda, a, terms);
end
end
