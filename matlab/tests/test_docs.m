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
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker '\s*```text\n([^`]+)```'], 'tokens', 'once');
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
    check_example_blocks(document, numel(names));
end

function check_example_blocks(document, count)
    % CHECK_EXAMPLE_BLOCKS Run each Example block and compare its output with the next block.
    pattern = '\*\*(?:Example|Error example):\*\*\s*```matlab\n([^`]+)```\s*```text\n([^`]+)```';
    blocks = regexp(document, pattern, 'tokens');
    assert(numel(blocks) == count + 1, ...
           'Each function needs one example, and the quick start one more');
    for k = 1:numel(blocks)
        code = regexprep(blocks{k}{1}, '(^|\n)  ', '$1');
        actual = strtrim(evalc(code));
        wanted = strtrim(regexprep(blocks{k}{2}, '(^|\n)  ', '$1'));
        assert(strcmp(actual, wanted), ...
               'Example %d: expected "%s", got "%s"', k, wanted, actual);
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
