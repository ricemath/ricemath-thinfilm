function out = ricemath_thinfilm_call(name, kinds, output, args)
    % RICEMATH_THINFILM_CALL Broadcast real components and select C precision.
    % Copyright (c) 2026 Kevin J. Rice
    assert(numel(args) == numel(kinds), 'ricemath:thinfilm:arguments', 'Wrong argument count');
    flat = {};
    for k = 1:numel(kinds)
        value = args{k};
        switch kinds{k}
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
    shape = 0;
    precision = 'double';
    for k = 1:numel(flat)
        assert(isnumeric(flat{k}) && isreal(flat{k}) && ~issparse(flat{k}), ...
               'ricemath:thinfilm:arguments', 'Expected real full numeric input');
        shape = shape + zeros(size(flat{k}));
        if isa(flat{k}, 'single')
            precision = 'single';
        end
    end
    for k = 1:numel(flat)
        dimensions = size(flat{k});
        dimensions(end + 1:ndims(shape)) = 1;
        flat{k} = cast(repmat(flat{k}, size(shape) ./ max(1, dimensions)), precision);
    end
    parts = ricemath_thinfilm_mex(name, flat{:});
    if strcmp(output, 'complex')
        out = struct('re', parts{1}, 'im', parts{2});
    elseif numel(parts) == 1
        out = parts{1};
    else
        out = cat(ndims(shape) + 1, parts{:});
    end
end
