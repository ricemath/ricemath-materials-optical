function test_replay()
    % TEST_REPLAY Replay every native result through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_MATERIALS_OPTICAL_RESULTS');
    assert(~isempty(path), 'RICEMATH_MATERIALS_OPTICAL_RESULTS must name native results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    names = ricemath_materialsoptical_mex('functions');
    seen = false(size(names));
    differences = 0;
    count = 0;
    for line = 1:numel(lines) - 1
        c = strsplit(lines{line}, '\t');
        assert(numel(c) == 8 && strcmp(c{1}, 'R'), 'invalid result row');
        id = str2double(c{3}) + 1;
        name = names{id};
        seen(id) = true;
        count = count + 1;
        try
            args = replay_args(id - 1, replay_decode(c{5}), strcmp(c{2}, 'f32'));
            [r, err] = feval(['ricemath.materialsoptical.' name], args{:});
            status = 0;
            field = '-';
            values = [];
            if isempty(err)
                values = replay_values(id - 1, r);
            else
                status = err.status;
                if ~isempty(err.field)
                    field = err.field;
                end
            end
            assert(status == str2double(c{7}), 'status differs');
            assert(strcmp(field, c{8}), 'detail field differs');
            assert(strcmp(replay_bits(values), c{6}), 'result bits differ');
        catch ex
            if differences < 10
                fprintf('line %d, %s: %s\n', line, name, ex.message);
            end
            differences = differences + 1;
        end
    end
    ending = sscanf(lines{end}, 'END %d');
    assert(isscalar(ending) && ending == count, 'END count differs');
    assert(all(seen), 'a bound function has no fixture row');
    fprintf('Octave replay: %d rows, %d functions, %d differences\n', ...
            count, numel(names), differences);
    assert(differences == 0, 'native replay differs');
end

function values = replay_decode(text)
    values = [];
    if strcmp(text, '-')
        return
    end
    parts = strsplit(text, ',');
    values = zeros(1, numel(parts));
    for j = 1:numel(parts)
        values(j) = hex2num(parts{j});
    end
end

function text = replay_bits(values)
    text = '-';
    if ~isempty(values)
        text = strjoin(cellstr(num2hex(double(values(:)))).', ',');
    end
end

function args = replay_args(id, a, narrow)
    if any(id == [17 42])
        text = '';
        if ~isempty(a)
            text = native2unicode(uint8(a), 'UTF-8');
        end
        args = {text};
    elseif id == 18
        args = {native2unicode(uint8(a(2:end)), 'UTF-8'), a(1)};
    elseif any(id == [0 32])
        args = [num2cell(a(1:4)), {a(5:end)}];
    elseif any(id == [1 4 11 14 31 33 34 35 36 37 45])
        args = {a(1), a(2), a(3:end)};
    elseif any(id == [3 6 12 13 15 16 38 39 44])
        args = {a(1), a(2:end)};
    elseif id == 40
        args = {a(1), a(3:end), a(2)};
    elseif id == 43
        args = {ricemath.materialsoptical.material(a(1)), a(2)};
    elseif id == 19
        args = {complex(a(1), a(2))};
    else
        args = num2cell(a);
    end
    if narrow && ~any(id == [17 18 41 42 43])
        args = cellfun(@single, args, 'UniformOutput', false);
    elseif narrow && id == 43
        args{2} = single(args{2});
    end
end

function values = replay_values(id, r)
    if id == 17
        values = [r.formula r.range_um r.coefficients r.count ...
                  double(unicode2native(r.references, 'UTF-8'))];
    elseif id == 18
        values = [numel(r) / 3 double(r(:).')];
    elseif any(id == [41 42])
        values = replay_material(r);
    elseif any(id == [0 19 20 29 30 31 32 44])
        values = double([real(r) imag(r)]);
    else
        values = double(r(:).');
    end
end

function values = replay_material(r)
    values = 0;
    if ~isempty(r)
        name = double(unicode2native(r.name, 'UTF-8'));
        refs = double(unicode2native(r.references, 'UTF-8'));
        values = [1 r.formula r.range_um numel(r.coefficients) ...
                  r.coefficients numel(name) name refs];
    end
end

%!test
%! # Given native results, when replay runs, then all statuses, bits and fields agree.
%! test_replay();

%!test
%! # Given an unset results variable, when replay runs, then the failure names it.
%! saved = getenv('RICEMATH_MATERIALS_OPTICAL_RESULTS');
%! unwind_protect
%!   unsetenv('RICEMATH_MATERIALS_OPTICAL_RESULTS');
%!   fail('test_replay()', 'RICEMATH_MATERIALS_OPTICAL_RESULTS');
%! unwind_protect_cleanup
%!   setenv('RICEMATH_MATERIALS_OPTICAL_RESULTS', saved);
%! end_unwind_protect
