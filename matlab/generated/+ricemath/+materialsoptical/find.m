function [out, err] = find(name)
% FIND Find a material by exact UTF-8 name; absent records have present = 0.
%
%   out = ricemath.materialsoptical.find(name)
%   [out, err] = ricemath.materialsoptical.find(name)
%
% Inputs:
%   name - character vector; unit: see the summary above
%
% Outputs:
%   out - material struct, or [] when the record is absent.
%   err - [] on success; on a C status, out is [] and err holds status,
%   kind_name, message and the set fields of the detail.
%
% Errors:
%   One output throws ricemath:materialsoptical:<kind name>.
%   The message uses the Rust display words. Two outputs do not throw.
%
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [out, err] = ricemath_materialsoptical_call('find', name);
else
    out = ricemath_materialsoptical_call('find', name);
end
end
