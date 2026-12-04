function [out, err] = version()
% VERSION Crate version of the C library.
%
%   out = ricemath.materialsoptical.version()
%   [out, err] = ricemath.materialsoptical.version()
%
% Inputs:
%   none
%
% Outputs:
%   out - character vector, in the input shape; a single input gives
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
    [out, err] = ricemath_materialsoptical_call('version');
else
    out = ricemath_materialsoptical_call('version');
end
end
