function out = parse_tabulated(text)
% PARSE_TABULATED Parse UTF-8 table bytes into caller rows and write their count.
%
%   out = ricemath.materialsoptical.parse_tabulated(text)
%
% Inputs:
%   text - character vector; unit: see the summary above
%
% Outputs:
%   out - real column of the written rows.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('parse_tabulated', text);
end
