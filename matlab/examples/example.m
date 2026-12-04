% Example calls with test coefficients, not a material fit.
% Copyright (c) 2026 Kevin J. Rice
n = ricemath.materialsoptical.sellmeier(2, 0, [1.25 1]);
fprintf('Sellmeier n=%.12g\n', n);
epsilon = ricemath.materialsoptical.drude(1, 1, 2, 1);
fprintf('Drude eps=%.12g + i %.12g\n', real(epsilon), imag(epsilon));
ng = ricemath.materialsoptical.group_index(1, 1.5, -0.2);
fprintf('Group index=%.12g\n', ng);
energy = ricemath.materialsoptical.photon_energy_ev(single(2));
fprintf('Photon energy single=%.12g eV\n', energy);
[r, err] = ricemath.materialsoptical.photon_energy_ev(-1);
fprintf('Failure status=%.12g field=%s: %s\n', err.status, err.field, err.message);
