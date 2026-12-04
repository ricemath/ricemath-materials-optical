function [out, err] = group_velocity_dispersion(lambda, d2n_dlambda2)
% GROUP_VELOCITY_DISPERSION Group velocity dispersion.
%
%   out = ricemath.materialsoptical.group_velocity_dispersion(lambda, d2n_dlambda2)
%   [out, err] = ricemath.materialsoptical.group_velocity_dispersion(lambda, d2n_dlambda2)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   d2n_dlambda2 - real array, scalar or the common size; unit: see the summary above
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
    [out, err] = ricemath_materialsoptical_call('group_velocity_dispersion', lambda, d2n_dlambda2);
else
    out = ricemath_materialsoptical_call('group_velocity_dispersion', lambda, d2n_dlambda2);
end
end
