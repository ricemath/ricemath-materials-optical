function test_shapes()
    % TEST_SHAPES Slice and buffer wrappers preserve Rust bits and reject bad lengths.
    % Expected bits are from one Rust fixture_results run, supplied by the gate.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function x = decode_bits(text)
%!  parts = strsplit(text, ',');
%!  x = zeros(1, numel(parts));
%!  for j = 1:numel(parts)
%!    x(j) = typecast(flipud(uint8(sscanf(parts{j}, '%2x'))).', 'double');
%!  end
%!endfunction

%!test
%! # Given successful Rust rows, when all 24 wrappers run, then their bits match Rust.
%! names = {'brendel_bormann', 'cauchy', 'herzberger', 'cauchy_derivatives', ...
%!          'herzberger_derivatives', 'gas', 'retro', 'exotic', 'gas_derivatives', ...
%!          'retro_derivatives', 'exotic_derivatives', 'parse_tabulated', 'lorentz', ...
%!          'drude_lorentz', 'polynomial', 'formula4', 'polynomial_derivatives', ...
%!          'formula4_derivatives', 'sellmeier', 'sellmeier2', 'sellmeier_derivatives', ...
%!          'evaluate', 'interpolate_nk', 'kk_eps1'};
%! ids = [0 1 3 4 6 11 12 13 14 15 16 18 31 32 33 38 34 39 35 36 37 40 44 45];
%! lines = strsplit(fileread(getenv('RICEMATH_MATERIALS_OPTICAL_RESULTS')), "\n");
%! for n = 1:numel(names)
%!   for precision = {'f64', 'f32'}
%!     if n == 12 && strcmp(precision{1}, 'f32'), continue; end
%!     prefix = sprintf("R\t%s\t%d\t", precision{1}, ids(n));
%!     found = false;
%!     matching = lines(strncmp(lines, prefix, numel(prefix)));
%!     for line = matching
%!       c = strsplit(line{1}, "\t");
%!       if ~strcmp(c{7}, '0'), continue; end
%!       a = decode_bits(c{5});
%!       expected = decode_bits(c{6});
%!       if n == 12
%!         args = {char(a(2:end))}; expected = expected(2:end);
%!       elseif n == 22
%!         args = {a(1), a(3:end), a(2)};
%!       elseif any(n == [1 14])
%!         args = [num2cell(a(1:4)), {a(5:end)}];
%!       elseif any(n == [3 5 7 8 10 11 16 18 23])
%!         args = {a(1), a(2:end)};
%!       else
%!         args = {a(1), a(2), a(3:end)};
%!       end
%!       if strcmp(precision{1}, 'f32'), args = cellfun(@single, args, 'UniformOutput', false); end
%!       r = feval(['ricemath.materialsoptical.' names{n}], args{:});
%!       if n == 12, assert(size(r), [numel(expected), 1]); end
%!       if any(n == [1 13 14 23]), r = [real(r), imag(r)]; end
%!       assert(typecast(double(r(:).'), 'uint64'), typecast(expected, 'uint64'));
%!       found = true; break
%!     end
%!     assert(found, ['no successful Rust row for ' names{n}]);
%!   end
%! end

%!test
%! # Given a bad row length, when a slice wrapper runs, then its identifier names invalid_input.
%! try
%!   ricemath.materialsoptical.cauchy(1, 1, [1 2 3]);
%!   error('test:missing_error', 'bad length accepted');
%! catch err
%!   assert(err.identifier, 'ricemath:materialsoptical:invalid_input');
%! end
%! assert(ricemath.materialsoptical.cauchy(1, 2, []), 2);
%! assert(size(ricemath.materialsoptical.cauchy([1; 2], 2, [])), [2 1]);

%!test
%! # Given malformed vectors and formula numbers, when called, then invalid_input is raised.
%! calls = {@() ricemath.materialsoptical.herzberger(1, [1 2]), ...
%!          @() ricemath.materialsoptical.cauchy(1, 1, ones(2)), ...
%!          @() ricemath.materialsoptical.cauchy(1, 1, sparse([1 2])), ...
%!          @() ricemath.materialsoptical.evaluate(NaN, [], 1), ...
%!          @() ricemath.materialsoptical.evaluate(1.5, [], 1), ...
%!          @() ricemath.materialsoptical.parse_tabulated(1)};
%! for call = calls
%!   try
%!     call{1}(); error('test:missing_error', 'bad argument accepted');
%!   catch err
%!     assert(err.identifier, 'ricemath:materialsoptical:invalid_input');
%!   end
%! end
