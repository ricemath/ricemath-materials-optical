function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and wrappers of part 1; run by run_tests.m.
    %
    % The expected bits come from one Rust run: the file named by the variable
    % RICEMATH_MATERIALS_OPTICAL_RESULTS, written by the example fixture_results, holds the
    % native results of every fixture row as hexadecimal IEEE bits.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function x = hex_to_double(text)
%!  parts = strsplit(text, ',');
%!  x = zeros(1, numel(parts));
%!  for i = 1:numel(parts)
%!    bytes = uint8(sscanf(parts{i}, '%2x'));
%!    x(i) = typecast(flipud(bytes(:)).', 'double');
%!  end
%!endfunction

%!function [args, vals] = row_of(index, type)
%!  path = getenv('RICEMATH_MATERIALS_OPTICAL_RESULTS');
%!  assert(~isempty(path), 'RICEMATH_MATERIALS_OPTICAL_RESULTS is not set');
%!  lines = strsplit(fileread(path), "\n");
%!  head = sprintf("R\t%s\t%d\t", type, index);
%!  for i = 1:numel(lines)
%!    if strncmp(lines{i}, head, numel(head))
%!      c = strsplit(lines{i}, "\t");
%!      if strcmp(c{7}, '0')
%!        args = hex_to_double(c{5});
%!        vals = hex_to_double(c{6});
%!        return
%!      end
%!    end
%!  end
%!  error('no successful row for function %d', index);
%!endfunction

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('test_part1'))));
%!endfunction

%!test
%! # Given a conrady row, when the wrapper runs, then the bits equal the Rust bits.
%! [a, v] = row_of(2, 'f64');
%! r = ricemath.materialsoptical.conrady(a(1), a(2), a(3), a(4));
%! assert(typecast(r, 'uint64'), typecast(v(1), 'uint64'));

%!test
%! # Given a herzberger_derivatives row, when the wrapper runs, then n, dn, d2n equal the bits.
%! [a, v] = row_of(6, 'f64');
%! r = ricemath.materialsoptical.herzberger_derivatives(a(1), a(2:7));
%! assert(size(r), [1 3]);
%! assert(typecast(r(:).', 'uint64'), typecast(v, 'uint64'));

%!test
%! # Given a drude row, when the wrapper runs, then the complex result equals the bits.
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
%! x = reshape(1:6, 3, 2);
%! r = ricemath.materialsoptical.photon_energy_ev(x);
%! assert(size(r), [3 2]);
%! assert(r(2, 1), ricemath.materialsoptical.photon_energy_ev(2));
%! assert(r(3, 2), ricemath.materialsoptical.photon_energy_ev(6));

%!test
%! # Given a character input, when the wrapper runs, then it throws invalid_input.
%! id = '';
%! try
%!   ricemath.materialsoptical.photon_energy_ev('a');
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:materialsoptical:invalid_input');

%!test
%! # Given a negative wavelength, when the C library refuses it, then the identifier has the kind.
%! id = '';
%! try
%!   ricemath.materialsoptical.photon_energy_ev(-1);
%! catch err
%!   id = err.identifier;
%! end
%! assert(strncmp(id, 'ricemath:materialsoptical:', 26));

%!test
%! # Given Cargo.toml, when read, then its version equals the version of the C library.
%! text = fileread(fullfile(repo_root(), 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.materialsoptical.version(), tok{1});

%!test
%! # Given the generator list, when each name is looked up, then its wrapper file exists.
%! root = repo_root();
%! gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, out] = system(['python3 -I "' gen '" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! folder = fullfile(root, 'matlab', 'generated', '+ricemath', '+materialsoptical');
%! for i = 1:numel(names)
%!   assert(exist(fullfile(folder, [names{i} '.m']), 'file'), 2);
%! end
%! assert(numel(ricemath_materialsoptical_mex('functions')), numel(names));
