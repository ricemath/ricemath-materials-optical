function [out, err] = photon_energy_ev(lambda_um)
% PHOTON_ENERGY_EV Photon energy in eV from wavelength in um.
%
%   out = ricemath.materialsoptical.photon_energy_ev(lambda_um)
%   [out, err] = ricemath.materialsoptical.photon_energy_ev(lambda_um)
%
% Inputs:
%   lambda_um - real array, scalar or the common size; unit: um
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
    [out, err] = ricemath_materialsoptical_call('photon_energy_ev', lambda_um);
else
    out = ricemath_materialsoptical_call('photon_energy_ev', lambda_um);
end
end
