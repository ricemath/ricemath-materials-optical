function test_docs(doc)
    % TEST_DOCS Keep the documented script, output, and API names checked.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        doc = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    section = regexp(doc, '## Quick start\n([\s\S]*?)\n## Functions', 'tokens', 'once');
    assert(~isempty(section), 'Missing Quick start section');
    script = regexp(section{1}, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    output = regexp(section{1}, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(script) && ~isempty(output), 'Missing example script or expected output');
    file = fullfile(root, 'matlab', 'examples', 'example.m');
    compare_lines(fileread(file), script{1}, 'example script');
    actual = evalc('eval(fileread(file))');
    compare_lines(actual, output{1}, 'example output');
    functions = regexp(doc, '## Functions\n([\s\S]*?)\n## Errors', 'tokens', 'once');
    assert(~isempty(functions), 'Missing Functions section');
    pairs = regexp(functions{1}, '```matlab\n([\s\S]*?)```\s*```text\n([\s\S]*?)```', 'tokens');
    assert(numel(pairs) >= 45, 'Every function needs an example');
    for k = 1:numel(pairs)
        compare_lines(evalc(pairs{k}{1}), pairs{k}{2}, sprintf('function example %d', k));
    end
    [status, names] = system(['python3 -I "' root '/tools/matlab/gen_mex.py" --list']);
    assert(status == 0, 'Could not list the generated API');
    for name = strsplit(strtrim(names), '\n')
        assert(~isempty(strfind(doc, ['`' name{1} '('])), ['undocumented function ' name{1}]);
    end
end

function compare_lines(actual, expected, label)
    % Identify the first differing line, including missing or extra trailing lines.
    a = strsplit(actual, '\n', 'collapsedelimiters', false);
    e = strsplit(expected, '\n', 'collapsedelimiters', false);
    for i = 1:max(numel(a), numel(e))
        assert(i <= numel(a) && i <= numel(e), sprintf('%s line %d missing', label, i));
        assert(strcmp(a{i}, e{i}), sprintf('%s line %d: expected <%s>, got <%s>', ...
                                           label, i, e{i}, a{i}));
    end
end

%!test
%! # Given the document, when the example runs, then script, output and API coverage match.
%! test_docs();

%!test
%! # Given one changed document output line, when checked, then failure names that line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(doc, marker);
%! changed = regexprep(doc(start:end), '(?<=```text\n)[^\n]*', 'changed output', 'once');
%! doc = [doc(1:start - 1) changed];
%! caught = false;
%! try
%!   test_docs(doc);
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'example output line 1')));
%! end
%! assert(caught);
