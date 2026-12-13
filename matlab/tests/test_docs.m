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
    check_sections(document);
    check_examples(document);
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(listed));
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.thinfilm.' names{k} '('])), ...
               'Undocumented function: %s', names{k});
    end
end

function check_sections(document)
    % CHECK_SECTIONS Given the API, each function has a complete user section.
    names = ricemath_thinfilm_mex('functions');
    labels = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'};
    for k = 1:numel(names)
        pattern = ['### `' names{k} '`\n([\s\S]*?)(?=\n### |\n## |$)'];
        matches = regexp(document, pattern, 'tokens');
        assert(numel(matches) == 1, 'Missing function section: %s', names{k});
        section = matches{1};
        for j = 1:numel(labels)
            assert(~isempty(strfind(section{1}, ['**' labels{j} ':**'])), ...
                   'Missing %s for %s', labels{j}, names{k});
        end
        columns = '| Name | Type and size | Unit | Meaning | Limits |';
        assert(~isempty(strfind(section{1}, columns)), ...
               'Missing input table for %s', names{k});
        assert(~isempty(strfind(section{1}, '<!-- run-example -->')), ...
               'Missing executable example for %s', names{k});
    end
end

function check_examples(document)
    % CHECK_EXAMPLES Given the page, every marked call must print the shown output.
    pattern = '<!-- run-example -->\s*```matlab\n([\s\S]*?)```\s*```text\n([\s\S]*?)```';
    blocks = regexp(document, pattern, 'tokens');
    quick = strfind(document, '## Quick start');
    notes = strfind(document, '## Technical notes');
    examples = regexp(document(quick:notes - 1), '```matlab\n', 'match');
    assert(numel(examples), numel(blocks) + 1, 'Unpaired MATLAB example');
    names = ricemath_thinfilm_mex('functions');
    assert(numel(blocks), numel(names) + 2, 'Missing executable examples');
    for k = 1:numel(blocks)
        actual = evalc(blocks{k}{1});
        assert(strcmp(actual, blocks{k}{2}), 'Document example %d output differs', k);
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

%!test
%! % Given a missing function section, coverage must reject the document.
%! document = fileread('docs/matlab.md');
%! changed = strrep(document, '### `normal_index`', '### `omitted`');
%! try
%!     test_docs(changed);
%!     error('test:missing', 'Missing section was accepted');
%! catch err
%!     assert(~isempty(strfind(err.message, 'Missing function section: normal_index')));
%! end

%!test
%! % Given changed function output, extraction must detect the changed line.
%! document = fileread('docs/matlab.md');
%! start = strfind(document, '### `version`');
%! changed = [document(1:start - 1) strrep(document(start:end), '0.1.1', 'changed')];
%! try
%!     test_docs(changed);
%!     error('test:missing', 'Changed function output was accepted');
%! catch err
%!     assert(~isempty(strfind(err.message, 'output differs')));
%! end

%!test
%! % Given an unmarked function example, replay must reject incomplete coverage.
%! document = fileread('docs/matlab.md');
%! start = strfind(document, '### `version`');
%! markers = strfind(document, '<!-- run-example -->');
%! at = markers(find(markers > start, 1));
%! changed = [document(1:at - 1) '<!-- omitted -->' document(at + 20:end)];
%! try
%!     test_docs(changed);
%!     error('test:missing', 'Unmarked function example was accepted');
%! catch err
%!     assert(~isempty(strfind(err.message, 'Missing executable example for version')));
%! end
