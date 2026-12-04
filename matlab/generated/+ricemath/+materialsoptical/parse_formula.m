function out = parse_formula(text)
% PARSE_FORMULA Parse the first formula from UTF-8 bytes; references borrow text.
%
%   out = ricemath.materialsoptical.parse_formula(text)
%
% Inputs:
%   text - character vector; unit: see the summary above
%
% Outputs:
%   out - struct: formula, range_um, coefficients, count, references.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('parse_formula', text);
end
