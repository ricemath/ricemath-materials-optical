function test_docs()
    % TEST_DOCS Keep the documented script, output, and API names checked.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function compare_lines(actual, expected, label)
%!  a = strsplit(actual, '\n', 'collapsedelimiters', false);
%!  e = strsplit(expected, '\n', 'collapsedelimiters', false);
%!  for i = 1:max(numel(a), numel(e))
%!    assert(i <= numel(a) && i <= numel(e), sprintf('%s line %d missing', label, i));
%!    assert(strcmp(a{i}, e{i}), sprintf('%s line %d: expected <%s>, got <%s>', ...
%!           label, i, e{i}, a{i}));
%!  end
%!endfunction

%!test
%! # Given the document, when the example runs, then its script and output match line by line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! section = regexp(doc, '## Example\n([\s\S]*)', 'tokens', 'once');
%! script = regexp(section{1}, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! output = regexp(section{1}, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
%! file = fullfile(root, 'matlab', 'examples', 'example.m');
%! compare_lines(fileread(file), script{1}, 'example script');
%! actual = evalc('eval(fileread(file))');
%! compare_lines(actual, output{1}, 'example output');
%! [status, names] = system(['python3 -I "' root '/tools/matlab/gen_mex.py" --list']);
%! assert(status, 0);
%! for name = strsplit(strtrim(names), '\n')
%!   assert(~isempty(strfind(doc, ['`' name{1} '('])), ['undocumented function ' name{1}]);
%! end

%!test
%! # Given one changed output line, when compared, then the failure names that line.
%! caught = false;
%! try
%!   compare_lines(sprintf('first\nchanged\n'), sprintf('first\nsecond\n'), 'example output');
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'example output line 2')));
%! end
%! assert(caught);
