function failures = run_tests()
    % RUN_TESTS Run test() on every test_*.m file of this folder.
    %
    %   failures = run_tests()
    %
    % Outputs:
    %   failures - number of %!test blocks that failed (0 when all pass)
    %
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for i = 1:numel(files)
        [~, name] = fileparts(files(i).name);
        [passed, total] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, passed, total);
        failures = failures + (total - passed);
    end
end
