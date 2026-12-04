function out = version()
% VERSION Crate version of the C library.
%
%   out = ricemath.materialsoptical.version()
%
% Outputs:
%   out - character vector, the version text
%
% Errors:
%   none
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('version');
end
