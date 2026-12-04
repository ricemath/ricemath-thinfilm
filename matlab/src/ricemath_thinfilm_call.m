function [out, err] = ricemath_thinfilm_call(name, kinds, output, args, outputs)
    % RICEMATH_THINFILM_CALL Broadcast real components and select C precision.
    % Copyright (c) 2026 Kevin J. Rice
    assert(numel(args) == numel(kinds), 'ricemath:thinfilm:arguments', 'Wrong argument count');
    flat = flatten_inputs(kinds, args);
    slices = strncmp(output, 'slice_', 6);
    [flat, shape] = broadcast(flat, slices);
    [parts, err] = ricemath_thinfilm_mex(name, flat{:});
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
    if strcmp(output, 'complex') || strcmp(output, 'slice_complex')
        out = struct('re', parts{1}, 'im', parts{2});
    elseif numel(parts) == 1
        out = parts{1};
    else
        out = cat(ndims(shape) + 1, parts{:});
    end
end

function flat = flatten_inputs(kinds, args)
    % FLATTEN_INPUTS Keep slice components intact and unpack fixed inputs.
    flat = {};
    for k = 1:numel(kinds)
        value = args{k};
        switch kinds{k}
            case 'layers'
                flat = [flat {value.index.re, value.index.im, value.thickness}];
            case 'vector'
                assert(isvector(value) || isempty(value), ...
                       'ricemath:thinfilm:arguments', 'Expected a real vector');
                flat{end + 1} = value(:);
            case 'layer'
                flat = [flat {value.index.re, value.index.im, value.thickness}];
            case 'complex'
                flat = [flat {value.re, value.im}];
            case '1'
                flat{end + 1} = value;
            otherwise
                assert(isvector(value) && numel(value) == str2double(kinds{k}), ...
                       'ricemath:thinfilm:arguments', 'Expected a fixed-size vector');
                flat = [flat num2cell(value(:)')];
        end
    end
end

function [flat, shape] = broadcast(flat, slices)
    % BROADCAST Normalize mixed precision and array shapes; scalars pass directly.
    shape = 0;
    classes = cellfun(@class, flat, 'UniformOutput', false);
    uniform = all(cellfun(@isscalar, flat)) && ...
              (all(strcmp(classes, 'double')) || all(strcmp(classes, 'single')));
    if ~uniform
        precision = 'double';
        for k = 1:numel(flat)
            assert(isnumeric(flat{k}) && isreal(flat{k}) && ~issparse(flat{k}), ...
                   'ricemath:thinfilm:arguments', 'Expected real full numeric input');
            if ~slices
                shape = shape + zeros(size(flat{k}));
            end
            if isa(flat{k}, 'single')
                precision = 'single';
            end
        end
        for k = 1:numel(flat)
            if slices
                flat{k} = cast(flat{k}, precision);
                continue
            end
            dimensions = size(flat{k});
            dimensions(end + 1:ndims(shape)) = 1;
            flat{k} = cast(repmat(flat{k}, size(shape) ./ max(1, dimensions)), precision);
        end
    end
end
