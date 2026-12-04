function [out, err] = group_index(lambda, n, dn_dlambda)
% GROUP_INDEX Group index.
%
%   out = ricemath.materialsoptical.group_index(lambda, n, dn_dlambda)
%   [out, err] = ricemath.materialsoptical.group_index(lambda, n, dn_dlambda)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   n - real array, scalar or the common size; unit: see the summary above
%   dn_dlambda - real array, scalar or the common size; unit: see the summary above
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
    [out, err] = ricemath_materialsoptical_call('group_index', lambda, n, dn_dlambda);
else
    out = ricemath_materialsoptical_call('group_index', lambda, n, dn_dlambda);
end
end
