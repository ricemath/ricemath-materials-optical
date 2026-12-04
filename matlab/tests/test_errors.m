function test_errors()
    % TEST_ERRORS Check both public error forms and optional detail fields.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! # Given invalid input, when both output forms run, then status and Display agree.
%! [r, err] = ricemath.materialsoptical.photon_energy_ev(-1);
%! assert(isempty(r));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'lambda_um');
%! assert(err.reason, 'must be finite and greater than 0');
%! assert(err.message, 'invalid input lambda_um: must be finite and greater than 0');
%! assert(~isfield(err, 'expected'));
%! caught = false;
%! try
%!   r = ricemath.materialsoptical.photon_energy_ev(-1);
%! catch ex
%!   caught = true;
%!   assert(ex.identifier, ['ricemath:materialsoptical:' err.kind_name]);
%!   assert(ex.message, err.message);
%! end
%! assert(caught);

%!test
%! # Given a pole, when both forms run, then no_value retains its reason.
%! [r, err] = ricemath.materialsoptical.sellmeier(1, 0, [1 1]);
%! assert(isempty(r));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(err.message, ['no value: ' err.reason]);
%! caught = false;
%! try
%!   r = ricemath.materialsoptical.sellmeier(1, 0, [1 1]);
%! catch ex
%!   caught = true;
%!   assert(ex.identifier, 'ricemath:materialsoptical:no_value');
%!   assert(ex.message, err.message);
%! end
%! assert(caught);

%!test
%! # Given valid input, when two outputs run, then err is empty and result is unchanged.
%! [r, err] = ricemath.materialsoptical.photon_energy_ev(1);
%! assert(isempty(err));
%! assert(r, ricemath.materialsoptical.photon_energy_ev(1));

%!test
%! # Given a short buffer, when the parser runs, then both forms preserve C detail.
%! text = sprintf('DATA:\n  - type: tabulated nk\n    data: |\n        1 2 3\n');
%! [r, err] = ricemath.materialsoptical.parse_tabulated(text, 0);
%! assert(isempty(r));
%! assert(err.status, 769);
%! assert(err.field, 'out');
%! assert(~isempty(err.reason));
%! caught = false;
%! try
%!   r = ricemath.materialsoptical.parse_tabulated(text, 0);
%! catch ex
%!   caught = true;
%!   assert(ex.identifier, 'ricemath:materialsoptical:invalid_input');
%!   assert(ex.message, err.message);
%! end
%! assert(caught);
%! for capacity = {-1, NaN, Inf, 0.5, sparse(1), [1 2]}
%!   [r, err] = ricemath.materialsoptical.parse_tabulated(text, capacity{1});
%!   assert(isempty(r));
%!   assert(err.kind_name, 'invalid_input');
%! end
