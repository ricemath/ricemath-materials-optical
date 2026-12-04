function [out, err] = parse_tabulated(text, varargin)
% PARSE_TABULATED Parse UTF-8 table bytes into caller rows and write their count.
%
%   out = ricemath.materialsoptical.parse_tabulated(text, varargin)
%   [out, err] = ricemath.materialsoptical.parse_tabulated(text, varargin)
%
% Inputs:
%   text - character vector; unit: see the summary above
%   varargin - optional row capacity; default is the UTF-8 byte count.
%
% Outputs:
%   out - real column of the written rows.
%   err - [] on success; on a C status, out is [] and err holds status,
%   kind_name, message and the set fields of the detail.
%
% Errors:
%   One output throws ricemath:materialsoptical:<kind name>.
%   The message uses the Rust display words. Two outputs do not throw.
%
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [out, err] = ricemath_materialsoptical_call('parse_tabulated', text, varargin{:});
else
    out = ricemath_materialsoptical_call('parse_tabulated', text, varargin{:});
end
end
