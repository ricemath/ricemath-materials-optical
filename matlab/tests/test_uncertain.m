function test_uncertain()
    % TEST_UNCERTAIN Check measured structs against the shared reference table.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = reference_rows()
%!  file = fullfile('tests', 'data', 'uncertain_reference.tsv');
%!  lines = strsplit(fileread(file), "\n");
%!  rows = {};
%!  for i = 1:numel(lines)
%!    f = strsplit(lines{i}, "\t");
%!    if numel(f) == 9 && ~strcmp(f{1}, 'function') && lines{i}(1) ~= '#' ...
%!        && strcmp(f{1}(end-1:end), '_u')
%!      rows{end + 1} = f; %#ok<AGROW>
%!    end
%!  end
%!endfunction

%!function args = measured_args(f)
%!  v = str2double(strsplit(f{3}, ','));
%!  s = str2double(strsplit(f{4}, ','));
%!  args = cell(1, numel(v));
%!  for i = 1:numel(v)
%!    if s(i) == 0
%!      args{i} = v(i);
%!    else
%!      args{i} = struct('value', v(i), 'std_dev', s(i));
%!    end
%!  end
%!endfunction

%!function assert_close(got, want, tol)
%!  assert(abs(got - want) <= tol * abs(want) + 1e-13);
%!endfunction

%!test
%! # Given the shared reference rows, when the struct calls run, then value, std_dev and
%! # gradient agree.
%! rows = reference_rows();
%! assert(numel(rows) > 10);
%! for i = 1:numel(rows)
%!   f = rows{i};
%!   name = f{1}(1:end-2);
%!   args = measured_args(f);
%!   if strcmp(name, 'refractive_index')
%!     args = [{ricemath.materialsoptical.material(str2double(f{2}))}, args];
%!   end
%!   r = ricemath.materialsoptical.(name)(args{:});
%!   c = str2double(f{5}) + 1;
%!   tol = str2double(f{9});
%!   assert_close(r.value(c), str2double(f{6}), tol);
%!   assert_close(r.std_dev(c), str2double(f{8}), tol);
%!   g = str2double(strsplit(f{7}, ','));
%!   for j = 1:numel(g)
%!     assert_close(r.gradient(c, j), g(j), tol);
%!   end
%! end

%!test
%! # Given exact numbers in a struct call, when it runs, then nominal bits equal the plain result.
%! r = ricemath.materialsoptical.photon_energy_ev(struct('value', 1.5, 'std_dev', 0));
%! assert(r.value, ricemath.materialsoptical.photon_energy_ev(1.5));
%! assert(r.std_dev, 0);
%! assert(r.unavailable, struct());

%!test
%! # Given invalid deviations and struct arrays, when the calls run, then each is an error.
%! bad = {struct('value', 1.5, 'std_dev', -1), struct('value', 1.5, 'std_dev', NaN)};
%! for i = 1:numel(bad)
%!   try
%!     ricemath.materialsoptical.photon_energy_ev(bad{i});
%!     assert(false);
%!   catch ex
%!     assert(~isempty(strfind(ex.message, 'std_dev')));
%!   end
%! end
%! try
%!   ricemath.materialsoptical.photon_energy_ev(repmat(struct('value', 1, 'std_dev', 0), 1, 2));
%!   assert(false);
%! catch ex
%!   assert(~isempty(strfind(ex.message, 'struct arrays')));
%! end

%!test
%! # Given a pole, when a measured call runs, then the single output gives an error.
%! try
%!   ricemath.materialsoptical.photon_energy_ev(struct('value', -1, 'std_dev', 0.1));
%!   assert(false);
%! catch ex
%!   assert(strncmp(ex.identifier, 'ricemath:materialsoptical:', 26));
%! end

%!test
%! # Given an input at a range limit, when the call runs, then near_limit names the input.
%! m = ricemath.materialsoptical.material(0);
%! lastwarn('');
%! edge = struct('value', m.range_um(1), 'std_dev', 0.01);
%! r = ricemath.materialsoptical.refractive_index(m, edge);
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:materialsoptical:near_limit');
%! assert(~isempty(strfind(msg, 'lambda_um')));
%! assert(isfinite(r.value) && isfinite(r.std_dev));
%! assert(isstruct(r.unavailable));
