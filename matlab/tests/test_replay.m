function test_replay()
    % TEST_REPLAY Replay native Rust results through every named public wrapper.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_THINFILM_RESULTS');
    assert(~isempty(path), 'RICEMATH_THINFILM_RESULTS must name the native fixture results');
    catalog = regexp(fileread('wasm/src/lib.rs'), 'names! \{([^}]+)\}', 'tokens', 'once');
    names = regexp(catalog{1}, 'c"([a-z_0-9]+)"', 'tokens');
    names = cellfun(@(item) item{1}, names, 'UniformOutput', false);
    bound = ricemath_thinfilm_mex('functions');
    assert(isequal(sort(names), sort(bound(~strcmp(bound, 'version')))));
    kinds = cell(size(names));
    calls = cell(size(names));
    for k = 1:numel(names)
        calls{k} = str2func(['ricemath.thinfilm.' names{k}]);
        source = fileread(fullfile('matlab/generated/+ricemath/+thinfilm', [names{k} '.m']));
        descriptor = regexp(source, '\{([^{}]+)\}', 'tokens', 'once');
        tokens = regexp(descriptor{1}, '''([^'']+)''', 'tokens');
        kinds{k} = cellfun(@(item) item{1}, tokens, 'UniformOutput', false);
    end
    text = strtrim(fileread(path));
    lines = strsplit(text, '\n');
    seen = false(2, numel(names));
    count = 0;
    differences = 0;
    ended = false;
    started = tic();
    for line = 1:numel(lines)
        if ended
            error('Row after END');
        end
        if strncmp(lines{line}, 'END ', 4)
            assert(sscanf(lines{line}, 'END %d'), count);
            ended = true;
            continue
        end
        row = read_row(lines{line});
        id = str2double(row{3}) + 1;
        single_precision = strcmp(row{2}, 'f32');
        seen(1 + single_precision, id) = true;
        values = [];
        if ~strcmp(row{5}, '-')
            values = hex2num(reshape(strrep(row{5}, ';', ''), 16, [])')';
        end
        if single_precision
            values = single(values);
        end
        args = unpack(kinds{id}, values);
        [result, err] = calls{id}(args{:});
        status = 0;
        field = '-';
        if ~isempty(err)
            status = err.status;
            if ~isempty(err.field)
                field = err.field;
            end
        elseif isstruct(result)
            result = [result.re result.im];
        end
        expected_status = c_status(str2double(row{7}), kinds{id}, names{id});
        if status ~= expected_status || ~strcmp(encode(result), row{6}) || ~strcmp(field, row{8})
            differences = differences + 1;
            if differences <= 10
                fprintf('Difference line %d, %s %s: %s\n', line, row{2}, names{id}, row{4});
            end
        end
        count = count + 1;
    end
    fprintf('MATLAB replay: %d rows, %d differences, %.3f seconds\n', ...
            count, differences, toc(started));
    assert(ended, 'Missing END');
    assert(all(seen(:)), 'Every bound function needs a fixture line in both precisions');
    assert(differences, 0);
end

function row = read_row(line)
    % READ_ROW Validate the record tag and precision before indexing arguments.
    row = strsplit(line, '\t');
    if numel(row) ~= 8 || ~strcmp(row{1}, 'R') || ~any(strcmp(row{2}, {'f64', 'f32'}))
        error('Malformed R row');
    end
end

function status = c_status(status, kinds, name)
    % C_STATUS C counts layers_len; shared stack errors leave layer/depth unpositioned.
    position = floor(status / 256);
    kind = mod(status, 256);
    if any(strcmp(name, {'stack_layer_absorptance', 'stack_flux_at', ...
                         'stack_absorption_density'})) && position > 6
        status = kind;
    else
        added = sum(strcmp(kinds(1:max(0, position - 1)), 'layers'));
        status = kind + 256 * (position + added);
    end
end

function text = encode(values)
    % ENCODE Compare widened f32 and f64 values, including NaN payloads, by bits.
    text = '-';
    if ~isempty(values)
        words = num2hex(double(values(:)));
        text = reshape([words repmat(';', size(words, 1), 1)]', 1, []);
        text(end) = [];
    end
end

function args = unpack(kinds, values)
    % UNPACK Reconstruct public structs and vectors from numbered-call arguments.
    args = cell(size(kinds));
    at = 1;
    for k = 1:numel(kinds)
        kind = kinds{k};
        switch kind
            case 'layers'
                count = double(values(at));
                at = at + 1;
                data = reshape(values(at:at + 3 * count - 1), 3, count);
                args{k} = struct('index', struct('re', data(1, :), 'im', data(2, :)), ...
                                 'thickness', data(3, :));
                at = at + 3 * count;
            case 'vector'
                if k < numel(kinds)
                    count = double(values(at));
                    at = at + 1;
                else
                    count = numel(values) - at + 1;
                end
                args{k} = values(at:at + count - 1);
                at = at + count;
            case {'complex', 'layer'}
                value = struct('re', values(at), 'im', values(at + 1));
                at = at + 2;
                if strcmp(kind, 'layer')
                    value = struct('index', value, 'thickness', values(at));
                    at = at + 1;
                end
                args{k} = value;
            otherwise
                count = str2double(kind);
                args{k} = values(at:at + count - 1);
                at = at + count;
        end
    end
    if at ~= numel(values) + 1
        error('Malformed argument list');
    end
end

%!test
%! test_replay();
%!test
%! previous = getenv('RICEMATH_THINFILM_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_THINFILM_RESULTS', previous));
%! setenv('RICEMATH_THINFILM_RESULTS', '');
%! try
%!     test_replay();
%!     error('test:missing', 'Expected missing environment variable');
%! catch err
%!     assert(~isempty(strfind(err.message, 'RICEMATH_THINFILM_RESULTS')));
%! end
