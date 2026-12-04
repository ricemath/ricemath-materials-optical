function out = material(index)
% MATERIAL Look up a built-in material; absent records have present = 0.
%
%   out = ricemath.materialsoptical.material(index)
%
% Inputs:
%   index - real index; unit: see the summary above
%
% Outputs:
%   out - material struct, or [] when the record is absent.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('material', index);
end
