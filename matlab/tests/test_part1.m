function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and wrappers of part 1; run by run_tests.m.
    %
    % The expected bits come from one Rust run: the file named by RICEMATH_MATERIALS_OPTICAL_RESULTS,
    % written by the example fixture_results, holds native results as hexadecimal IEEE bits.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function x = hex_to_double(text)
%!  parts = strsplit(text, ',');
%!  x = zeros(1, numel(parts));
%!  for i = 1:numel(parts)
%!    x(i) = typecast(flipud(uint8(sscanf(parts{i}, '%2x'))).', 'double');
%!  end
%!endfunction

%!function [args, vals] = row_of(index, type)
%!  lines = strsplit(fileread(getenv('RICEMATH_MATERIALS_OPTICAL_RESULTS')), "\n");
%!  head = sprintf("R\t%s\t%d\t", type, index);
%!  for i = 1:numel(lines)
%!    c = strsplit(lines{i}, "\t");
%!    if strncmp(lines{i}, head, numel(head)) && strcmp(c{7}, '0')
%!      args = hex_to_double(c{5});
%!      vals = hex_to_double(c{6});
%!      return
%!    end
%!  end
%!  error('no successful row for function %d', index);
%!endfunction

%!function id = error_id(varargin)
%!  id = '';
%!  try
%!    ricemath.materialsoptical.photon_energy_ev(varargin{:});
%!  catch err
%!    id = err.identifier;
%!  end
%!endfunction

%!test
%! # Given three rows of different modules, when the wrappers run, then the bits equal Rust.
%! [a, v] = row_of(2, 'f64');
%! r = ricemath.materialsoptical.conrady(a(1), a(2), a(3), a(4));
%! assert(typecast(r, 'uint64'), typecast(v(1), 'uint64'));
%! [a, v] = row_of(6, 'f64');
%! r = ricemath.materialsoptical.herzberger_derivatives(a(1), a(2:7));
%! assert(size(r), [1 3]);
%! assert(typecast(r(:).', 'uint64'), typecast(v, 'uint64'));
%! [a, v] = row_of(29, 'f64');
%! r = ricemath.materialsoptical.drude(a(1), a(2), a(3), a(4));
%! assert(typecast([real(r), imag(r)], 'uint64'), typecast(v, 'uint64'));

%!test
%! # Given single inputs, when conrady runs, then the result is single and equals the f32 row.
%! [a, v] = row_of(2, 'f32');
%! s = num2cell(single(a));
%! r = ricemath.materialsoptical.conrady(s{:});
%! assert(class(r), 'single');
%! assert(double(r), v(1));

%!test
%! # Given a matrix input, when the wrapper runs, then the shape is kept and each element agrees.
%! r = ricemath.materialsoptical.photon_energy_ev(reshape(1:6, 3, 2));
%! assert(size(r), [3 2]);
%! assert(r(3, 2), ricemath.materialsoptical.photon_energy_ev(6));

%!test
%! # Given a character or a negative input, when the wrapper runs, then it throws its identifier.
%! assert(error_id('a'), 'ricemath:materialsoptical:invalid_input');
%! assert(strncmp(error_id(-1), 'ricemath:materialsoptical:', 26));

%!test
%! # Given Cargo.toml and the generator list, then the version agrees and each name has a wrapper.
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.materialsoptical.version(), tok{1});
%! [status, out] = system(['python3 -I "' root '/tools/matlab/gen_mex.py" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! folder = fullfile(root, 'matlab', 'generated', '+ricemath', '+materialsoptical');
%! for i = 1:numel(names)
%!   assert(exist(fullfile(folder, [names{i} '.m']), 'file'), 2);
%! end
%! assert(numel(ricemath_materialsoptical_mex('functions')), numel(names));
