function [out, err] = brendel_bormann(omega, omega_p, f0, gamma0, oscillators)
% BRENDEL_BORMANN Brendel-Bormann permittivity; all frequencies use one common unit.
%
%   out = ricemath.materialsoptical.brendel_bormann(omega, omega_p, f0, gamma0, oscillators)
%   [out, err] = ricemath.materialsoptical.brendel_bormann(omega, omega_p, f0, gamma0, oscillators)
%
% Inputs:
%   omega - real array, scalar or the common size; unit: see the summary above
%   omega_p - real array, scalar or the common size; unit: see the summary above
%   f0 - real array, scalar or the common size; unit: see the summary above
%   gamma0 - real array, scalar or the common size; unit: see the summary above
%   oscillators - real vector of rows of 4; an empty vector is allowed; unit: see the summary above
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
    [out, err] = ricemath_materialsoptical_call('brendel_bormann', omega, omega_p, f0, gamma0, oscillators);
else
    out = ricemath_materialsoptical_call('brendel_bormann', omega, omega_p, f0, gamma0, oscillators);
end
end
