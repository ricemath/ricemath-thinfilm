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
