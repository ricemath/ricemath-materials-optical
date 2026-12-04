function out = refractive_index(material, lambda_um)
% REFRACTIVE_INDEX Evaluate a material record at a wavelength in micrometres.
%
%   out = ricemath.materialsoptical.refractive_index(material, lambda_um)
%
% Inputs:
%   material - struct: name, formula, coefficients, range_um, references; unit: see the summary above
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
out = ricemath_materialsoptical_call('refractive_index', material, lambda_um);
end
