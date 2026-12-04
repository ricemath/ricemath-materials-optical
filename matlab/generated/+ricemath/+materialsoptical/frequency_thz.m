function out = frequency_thz(lambda_um)
% FREQUENCY_THZ Frequency in THz from wavelength in um.
%
%   out = ricemath.materialsoptical.frequency_thz(lambda_um)
%
% Inputs:
%   lambda_um - real array, scalar or the common size; unit: um
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('frequency_thz', lambda_um);
end
