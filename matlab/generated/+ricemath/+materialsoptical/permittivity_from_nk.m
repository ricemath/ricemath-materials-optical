function [out, err] = permittivity_from_nk(n, k)
% PERMITTIVITY_FROM_NK Permittivity from n and k.
%
%   out = ricemath.materialsoptical.permittivity_from_nk(n, k)
%   [out, err] = ricemath.materialsoptical.permittivity_from_nk(n, k)
%
% Inputs:
%   n - real array, scalar or the common size; unit: see the summary above
%   k - real array, scalar or the common size; unit: see the summary above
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
    [out, err] = ricemath_materialsoptical_call('permittivity_from_nk', n, k);
else
    out = ricemath_materialsoptical_call('permittivity_from_nk', n, k);
end
end
