function [out, err] = herzberger_derivatives(lambda, c)
% HERZBERGER_DERIVATIVES Herzberger index and wavelength derivatives `[n, dn, d2n]`.
%
%   out = ricemath.materialsoptical.herzberger_derivatives(lambda, c)
%   [out, err] = ricemath.materialsoptical.herzberger_derivatives(lambda, c)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   c - real vector of 6 coefficients; unit: see the summary above
%
% Outputs:
%   out - real array with a last dimension of 3, in the input shape; a single input gives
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
    [out, err] = ricemath_materialsoptical_call('herzberger_derivatives', lambda, c);
else
    out = ricemath_materialsoptical_call('herzberger_derivatives', lambda, c);
end
end
