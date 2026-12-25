function failures = run_tests()
    % RUN_TESTS Run every MATLAB binding test and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for k = 1:numel(files)
        name = fullfile(files(k).folder, files(k).name);
        [passed, total] = test(name, 'quiet');
        if passed < total
            fprintf('FAILED %s: %d of %d tests passed\n', name, passed, total);
            test(name, 'verbose');
        end
        failures = failures + total - passed;
    end
end
