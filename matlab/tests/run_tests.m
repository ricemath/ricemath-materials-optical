function failures = run_tests()
    % RUN_TESTS Run test() on every test_*.m file of this folder.
    %
    % Outputs:
    %   failures - number of %!test blocks that failed (0 when all pass)
    %
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for i = 1:numel(files)
        [passed, total] = test(files(i).name(1:end-2), 'quiet');
        printf('%s: %d of %d passed\n', files(i).name, passed, total);
        failures = failures + (total - passed);
    end
end
