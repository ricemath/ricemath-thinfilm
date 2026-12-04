function test_shapes()
    % TEST_SHAPES Slice lengths, column buffers and native Rust bit parity.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! assert(exist('matlab/generated/+ricemath/+thinfilm/stack_reflectance.m', 'file'), 2);

%!test
%! % Expected bits come from one native Rust fixture_results run in the gate.
%! names = {'stack_reflection', 'stack_transmission', 'stack_reflectance', ...
%!     'stack_transmittance', 'stack_absorptance', 'tristimulus', ...
%!     'stack_ellipsometric_angles', 'incoherent_stack_reflectance', ...
%!     'incoherent_stack_transmittance', 'incoherent_stack_absorptance', ...
%!     'stack_layer_absorptance', 'stack_layer_absorptances', ...
%!     'stack_flux_at', 'stack_absorption_density'};
%! ids = [24:29 37 44:46 50:53];
%! checked = [];
%! rows = regexp(fileread(getenv('RICEMATH_THINFILM_RESULTS')), '(?m)^R\t[^\n]+', 'match');
%! for k = 1:numel(rows)
%!     row = strsplit(rows{k}, '\t');
%!     id = str2double(row{3});
%!     key = id + 100 * strcmp(row{2}, 'f32');
%!     if ~ismember(id, ids) || ~strcmp(row{7}, '0') || ismember(key, checked)
%!         continue;
%!     end
%!     parts = cell(1, 2);
%!     for p = 1:2
%!         if strcmp(row{p + 4}, '-')
%!             parts{p} = [];
%!             continue;
%!         end
%!         words = strsplit(row{p + 4}, ';');
%!         parts{p} = cellfun(@(word) typecast(bitor(bitshift(uint64(hex2dec(word(1:8))), ...
%!             32), uint64(hex2dec(word(9:16)))), 'double'), words);
%!         if strcmp(row{2}, 'f32')
%!             parts{p} = single(parts{p});
%!         end
%!     end
%!     a = parts{1};
%!     if id == 29
%!         n = double(a(1));
%!         args = {a(2:n + 1), a(n + 3:2 * n + 2), ...
%!             a(2 * n + 4:3 * n + 3), a(3 * n + 4:end)};
%!     else
%!         start = 3 - (id == 37);
%!         n = double(a(start));
%!         layers = struct('index', struct('re', a(start + 1:3:start + 3 * n), ...
%!             'im', a(start + 2:3:start + 3 * n)), ...
%!             'thickness', a(start + 3:3:start + 3 * n));
%!         tail = start + 3 * n + 1;
%!         if ismember(id, 44:46)
%!             args = [num2cell(a(1:start - 1)), {layers}, num2cell(a(tail:end))];
%!         else
%!             substrate = struct('re', a(tail), 'im', a(tail + 1));
%!             args = [num2cell(a(1:start - 1)), {layers, substrate}, ...
%!                 num2cell(a(tail + 2:end))];
%!         end
%!     end
%!     call = str2func(['ricemath.thinfilm.' names{find(ids == id)}]);
%!     result = call(args{:});
%!     if isstruct(result)
%!         result = [result.re result.im];
%!     end
%!     if id == 51
%!         assert(size(result), [n 1]);
%!     end
%!     assert(typecast(result(:), 'uint8'), typecast(parts{2}(:), 'uint8'));
%!     checked(end + 1) = id + 100 * strcmp(row{2}, 'f32');
%! end
%! assert(sort(unique(checked)), sort([ids ids + 100]));

%!test
%! try
%!     ricemath.thinfilm.tristimulus([1 2], 1, [1 2], [1 2]);
%!     error('test:missing', 'Expected length error');
%! catch err
%!     assert(err.identifier, 'ricemath:thinfilm:arguments');
%! end
%! layers = struct('index', struct('re', [1 2], 'im', 0), 'thickness', [1 2]);
%! try
%!     ricemath.thinfilm.stack_reflectance(0, 1, layers, struct('re', 1.5, 'im', 0), 500, 0);
%!     error('test:missing', 'Expected length error');
%! catch err
%!     assert(err.identifier, 'ricemath:thinfilm:arguments');
%! end

%!test
%! empty = struct('index', struct('re', [], 'im', []), 'thickness', []);
%! substrate = struct('re', 1.5, 'im', 0);
%! result = ricemath.thinfilm.stack_layer_absorptances(0, 1, empty, substrate, 500, 0);
%! assert(size(result), [0 1]);
%! result = ricemath.thinfilm.stack_reflectance(0, 1, empty, substrate, 500, 0);
%! expected = ricemath.thinfilm.interface_reflectance(0, ...
%!     struct('re', 1, 'im', 0), substrate, 0);
%! assert(typecast(result, 'uint64'), typecast(expected, 'uint64'));
%! for n = [64 65]
%!     layers = struct('index', struct('re', 1.5 * ones(n, 1), 'im', zeros(n, 1)), ...
%!         'thickness', ones(n, 1));
%!     try
%!         result = ricemath.thinfilm.stack_layer_absorptances(0, 1, layers, substrate, 500, 0);
%!         assert(n, 64);
%!         assert(size(result), [64 1]);
%!     catch err
%!         assert(n, 65);
%!         assert(err.identifier, 'ricemath:thinfilm:invalid_input');
%!     end
%! end

%!test
%! % Direct gateway calls must reject matrices and unequal component lengths.
%! for args = {{ones(2), ones(2), ones(2), ones(2)}, {[], 1, [], []}}
%!     try
%!         ricemath_thinfilm_mex('tristimulus', args{1}{:});
%!         error('test:missing', 'Expected shape error');
%!     catch err
%!         assert(err.identifier, 'ricemath:thinfilm:arguments');
%!     end
%! end
%! try
%!     ricemath.thinfilm.tristimulus([], [], [], []);
%!     error('test:missing', 'Expected core error for empty spectrum');
%! catch err
%!     assert(err.identifier, 'ricemath:thinfilm:invalid_input');
%! end
