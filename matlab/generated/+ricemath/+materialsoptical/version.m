function out = version()
% VERSION Crate version of the C library.
%
%   out = ricemath.materialsoptical.version()
%
% Inputs:
%   none
%
% Outputs:
%   out - character vector, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('version');
end
