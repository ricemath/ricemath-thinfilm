function test_errors()
    % TEST_ERRORS Both output forms preserve core errors and call-owned details.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! for precision = {@double, @single}
%!     cast = precision{1};
%!     [result, err] = ricemath.thinfilm.brewster_angle(cast(-1), cast(1.5));
%!     assert(isempty(result));
%!     assert(err.status, 257);
%!     assert(err.kind_name, 'invalid_input');
%!     assert(err.field, 'incident');
%!     assert(err.reason, 'must be greater than 0');
%!     assert(err.position, 0);
%!     assert(err.message, 'invalid input incident: must be greater than 0');
%!     assert(~isfield(err, 'expected'));
%!     try
%!         ricemath.thinfilm.brewster_angle(cast(-1), cast(1.5));
%!         error('test:missing', 'Expected invalid input');
%!     catch thrown
%!         assert(thrown.identifier, ['ricemath:thinfilm:' err.kind_name]);
%!         assert(thrown.message, err.message);
%!     end
%!     [result, err] = ricemath.thinfilm.critical_angle(cast(1), cast(1.5));
%!     assert(isempty(result));
%!     assert(err.status, 2);
%!     assert(err.kind_name, 'no_value');
%!     assert(err.message, ['no value: ' err.reason]);
%!     assert(~isfield(err, 'position'));
%!     try
%!         ricemath.thinfilm.critical_angle(cast(1), cast(1.5));
%!         error('test:missing', 'Expected no value');
%!     catch thrown
%!         assert(thrown.identifier, 'ricemath:thinfilm:no_value');
%!         assert(thrown.message, err.message);
%!     end
%!     [result, err] = ricemath.thinfilm.brewster_angle(cast(1), cast(1.5));
%!     assert(~isempty(result) && isempty(err));
%! end

%!test
%! layers = struct('index', struct('re', ones(65, 1), 'im', zeros(65, 1)), ...
%!                 'thickness', ones(65, 1));
%! [result, err] = ricemath.thinfilm.stack_reflectance(0, 1, layers, ...
%!     struct('re', 1.5, 'im', 0), 500, 0);
%! assert(isempty(result));
%! assert(err.status, 1025);
%! assert(err.field, 'layers_len');
%! assert(err.position, 3);
%! assert(err.expected, uint64(64));
%! assert(err.found, uint64(65));
%! assert(~isfield(err, 'index') && ~isfield(err, 'expected_value'));
%! assert(err.message, 'invalid input layers_len: must be at most 64');
%! [result, err] = ricemath.thinfilm.brewster_angle([1 -1], 1.5);
%! assert(isempty(result) && ~isempty(err));
%! assert(~isfield(err, 'expected') && ~isfield(err, 'found'));
