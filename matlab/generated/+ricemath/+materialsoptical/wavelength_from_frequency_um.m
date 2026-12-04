function [out, err] = wavelength_from_frequency_um(frequency_thz)
% WAVELENGTH_FROM_FREQUENCY_UM Wavelength in um from frequency in THz.
%
%   out = ricemath.materialsoptical.wavelength_from_frequency_um(frequency_thz)
%   [out, err] = ricemath.materialsoptical.wavelength_from_frequency_um(frequency_thz)
%
% Inputs:
%   frequency_thz - real array, scalar or the common size; unit: THz
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%   err - [] on success; on a C status, out is [] and err holds status,
%   kind_name, message and the set fields of the detail.
%
% Errors:
%   One output throws ricemath:materialsoptical:<kind name>.
%   The message uses the Rust display words. Two outputs do not throw.
%
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [out, err] = ricemath_materialsoptical_call('wavelength_from_frequency_um', frequency_thz);
else
    out = ricemath_materialsoptical_call('wavelength_from_frequency_um', frequency_thz);
end
end
