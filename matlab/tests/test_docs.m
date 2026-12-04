function test_docs(document)
    % TEST_DOCS Keep the documented script, output and API coverage executable.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    block = regexp(document, '```matlab\n([^`]+)```', 'tokens');
    assert(any(cellfun(@(entry) strcmp(entry{1}, script), block)), ...
           'Documented MATLAB block differs from matlab/examples/example.m');
    expected = regexp(document, ...
                      '<!-- expected output of matlab/examples/example.m -->\s*```text\n([^`]+)```', ...
                      'tokens', 'once');
    assert(~isempty(expected), 'Missing documented example output');
    actual = evalc(script);
    wanted = strsplit(expected{1}, '\n', 'collapsedelimiters', false);
    got = strsplit(actual, '\n', 'collapsedelimiters', false);
    assert(numel(got), numel(wanted), 'Example output line count differs');
    for k = 1:numel(wanted)
        assert(strcmp(got{k}, wanted{k}), ...
               'Example output line %d: expected "%s", got "%s"', k, wanted{k}, got{k});
    end
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(listed));
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['`ricemath.thinfilm.' names{k} '('])), ...
               'Undocumented function: %s', names{k});
    end
end

%!test
%! test_docs();

%!test
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! changed = [document(1:start - 1) strrep(document(start:end), 'Brewster:', 'Changed:')];
%! try
%!     test_docs(changed);
%!     error('test:missing', 'Changed example output was accepted');
%! catch err
%!     assert(~isempty(strfind(err.message, 'Example output line 1:')));
%! end
