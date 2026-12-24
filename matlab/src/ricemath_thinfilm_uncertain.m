function [out, err] = ricemath_thinfilm_uncertain(name, kinds, output, args, outputs, labels)
    % RICEMATH_THINFILM_UNCERTAIN Call the core uncertain calculation for value/std_dev structs.
    % A scalar struct with the fields value and std_dev stands for one input; a plain number is
    % exact (std_dev 0). The inputs count as independent. The formulas stay in the C core.
    % Copyright (c) 2026 Kevin J. Rice
    lead = 0;
    values = [];
    devs = [];
    inputs = {};
    for k = 1:numel(kinds)
        label = labels{k};
        value = args{k};
        if any(strcmp(label, {'polarization', 'pairs', 'order'}))
            if isstruct(value) || ~isnumeric(value) || ~isscalar(value)
                error('ricemath:thinfilm:arguments', ...
                      '%s must be a plain number, not a struct', label);
            end
            lead = double(value);
            continue
        end
        switch kinds{k}
            case '1'
                [values, devs, inputs] = add(values, devs, inputs, value, label);
            case 'complex'
                [values, devs, inputs] = add(values, devs, inputs, value.re, [label '.re']);
                [values, devs, inputs] = add(values, devs, inputs, value.im, [label '.im']);
            case 'layer'
                [values, devs, inputs] = add(values, devs, inputs, value.index.re, ...
                                             [label '.index.re']);
                [values, devs, inputs] = add(values, devs, inputs, value.index.im, ...
                                             [label '.index.im']);
                [values, devs, inputs] = add(values, devs, inputs, value.thickness, ...
                                             [label '.thickness']);
            otherwise
                error('ricemath:thinfilm:arguments', '%s does not take uncertain inputs', name);
        end
    end
    [parts, err] = ricemath_thinfilm_mex('propagate', name, lead, values(:), devs(:));
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ' err.field ': ' err.reason];
        else
            err.message = [strrep(err.kind_name, '_', ' ') ': ' err.reason];
        end
        out = [];
        if outputs < 2
            error(['ricemath:thinfilm:' err.kind_name], '%s', err.message);
        end
        return
    end
    out = build_result(parts, output, inputs);
end

function [values, devs, inputs] = add(values, devs, inputs, item, label)
    % ADD Append one input component: its nominal value and standard deviation.
    if isstruct(item)
        if ~isscalar(item)
            error('ricemath:thinfilm:arguments', '%s: an array of structs is not supported', label);
        end
        if ~isfield(item, 'value') || ~isfield(item, 'std_dev')
            error('ricemath:thinfilm:arguments', ...
                  '%s: a struct needs the fields value and std_dev', label);
        end
        number = item.value;
        spread = item.std_dev;
        if ~isnumeric(spread) || ~isreal(spread) || ~isscalar(spread) || ...
           ~(spread >= 0) || isinf(spread)
            error('ricemath:thinfilm:bad_std_dev', ...
                  'std_dev of %s is negative, infinite or NaN', label);
        end
    else
        number = item;
        spread = 0;
    end
    if ~isnumeric(number) || ~isreal(number) || ~isscalar(number) || issparse(number)
        error('ricemath:thinfilm:arguments', ...
              '%s: an uncertain call takes real scalar numbers', label);
    end
    values(end + 1) = double(number);
    devs(end + 1) = double(spread);
    inputs{end + 1} = label;
end

function out = build_result(parts, output, inputs)
    % BUILD_RESULT Shape value, std_dev and gradient like the plain result; gather notes.
    count = numel(parts{1});
    if strcmp(output, 'complex')
        names = {'re', 'im'};
    elseif count == 1
        names = {'value'};
    else
        names = arrayfun(@(k) sprintf('output_%d', k), 1:count, 'UniformOutput', false);
    end
    unavailable = struct();
    near = {};
    for k = 1:count
        note = parts{3}(k);
        kind = mod(note, 256);
        position = floor(note / 256);
        input = '';
        if position >= 1
            input = inputs{position};
        end
        if kind == 2
            unavailable.(names{k}) = ['a jump at a seam leaves this output without ' ...
                                      'a finite uncertainty (near ' input ')'];
        elseif kind == 1 && ~any(strcmp(input, near))
            near{end + 1} = input;
        end
    end
    for k = 1:numel(near)
        warning('ricemath:thinfilm:near_limit', ...
                'near_limit: the two-standard-deviation interval of %s reaches a limit or seam', ...
                near{k});
    end
    if strcmp(output, 'complex')
        out.value = struct('re', parts{1}(1), 'im', parts{1}(2));
        out.std_dev = struct('re', parts{2}(1), 'im', parts{2}(2));
    elseif count == 1
        out.value = parts{1};
        out.std_dev = parts{2};
    else
        out.value = reshape(parts{1}, 1, 1, count);
        out.std_dev = reshape(parts{2}, 1, 1, count);
    end
    out.gradient = parts{4};
    out.unavailable = unavailable;
    out.near_limit = near;
    out.inputs = inputs;
end
