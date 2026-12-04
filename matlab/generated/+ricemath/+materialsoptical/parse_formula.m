function [out, err] = parse_formula(text)
% PARSE_FORMULA Parse the first formula from UTF-8 bytes; references borrow text.
%
%   out = ricemath.materialsoptical.parse_formula(text)
%   [out, err] = ricemath.materialsoptical.parse_formula(text)
%
% Inputs:
%   text - character vector; unit: see the summary above
%
% Outputs:
%   out - struct: formula, range_um, coefficients, count, references.
%   err - [] on success; on a C status, out is [] and err holds status,
%   kind_name, message and the set fields of the detail.
%
% Errors:
%   One output throws ricemath:materialsoptical:<kind name>.
%   The message uses the Rust display words. Two outputs do not throw.
%
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [out, err] = ricemath_materialsoptical_call('parse_formula', text);
else
    out = ricemath_materialsoptical_call('parse_formula', text);
end
end
