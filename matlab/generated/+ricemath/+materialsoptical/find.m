function out = find(name)
% FIND Find a material by exact UTF-8 name; absent records have present = 0.
%
%   out = ricemath.materialsoptical.find(name)
%
% Inputs:
%   name - character vector; unit: see the summary above
%
% Outputs:
%   out - material struct, or [] when the record is absent.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('find', name);
end
