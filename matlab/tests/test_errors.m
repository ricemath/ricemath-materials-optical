function test_errors()
    % TEST_ERRORS Check both public error forms and optional detail fields.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! # Given invalid input or a pole, when both forms run, then status and Display agree.
%! calls = {@() ricemath.materialsoptical.photon_energy_ev(-1), ...
%!          @() ricemath.materialsoptical.sellmeier(1, 0, [1 1])};
%! for i = 1:numel(calls)
%!   [r, err] = calls{i}();
%!   assert(isempty(r));
%!   if i == 1
%!     assert(err.status, 257);
%!     assert(err.kind_name, 'invalid_input');
%!     assert(err.field, 'lambda_um');
%!     assert(err.reason, 'must be finite and greater than 0');
%!     assert(err.message, ['invalid input lambda_um: ' err.reason]);
%!   else
%!     assert(err.status, 2);
%!     assert(err.kind_name, 'no_value');
%!     assert(err.message, ['no value: ' err.reason]);
%!   end
%!   assert(~isfield(err, 'expected'));
%!   caught = false;
%!   try
%!     r = calls{i}();
%!   catch ex
%!     caught = true;
%!     assert(ex.identifier, ['ricemath:materialsoptical:' err.kind_name]);
%!     assert(ex.message, err.message);
%!   end
%!   assert(caught);
%! end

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
%! fail('ricemath.materialsoptical.parse_tabulated(text, 0)', err.message);
%! for capacity = {-1, NaN, Inf, 0.5, sparse(1), [1 2]}
%!   [r, err] = ricemath.materialsoptical.parse_tabulated(text, capacity{1});
%!   assert(isempty(r));
%!   assert(err.kind_name, 'invalid_input');
%! end
