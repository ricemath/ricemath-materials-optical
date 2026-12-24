function [out, err] = nk_from_permittivity(epsilon, varargin)
% NK_FROM_PERMITTIVITY Refractive index n + i k from permittivity.
%
%   out = ricemath.materialsoptical.nk_from_permittivity(epsilon, varargin)
%   [out, err] = ricemath.materialsoptical.nk_from_permittivity(epsilon, varargin)
%
% Inputs:
%   epsilon - complex array; unit: see the summary above
%   varargin - measured call only: eps_re and eps_im as numbers or structs.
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
    [out, err] = ricemath_materialsoptical_call('nk_from_permittivity', epsilon, varargin{:});
else
    out = ricemath_materialsoptical_call('nk_from_permittivity', epsilon, varargin{:});
end
end
