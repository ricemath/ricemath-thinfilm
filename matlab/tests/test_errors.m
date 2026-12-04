function test_errors()
    % TEST_ERRORS Both output forms preserve C errors and core Display text.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! for precision = {@double, @single}
%!     cast_input = precision{1};
%!     try
%!         ricemath.thinfilm.brewster_angle(cast_input(-1), cast_input(1));
%!         error('test:missing', 'Expected invalid input');
%!     catch err
%!         assert(err.identifier, 'ricemath:thinfilm:invalid_input');
%!         assert(err.message, 'invalid input incident: must be greater than 0');
%!     end
%! end

%!test
%! for precision = {@double, @single}
%!     cast_input = precision{1};
%!     [result, err] = ricemath.thinfilm.brewster_angle(cast_input(-1), cast_input(1));
%!     assert(isempty(result));
%!     assert(err.status, 257);
%!     assert(err.kind_name, 'invalid_input');
%!     assert(err.message, 'invalid input incident: must be greater than 0');
%!     assert(err.field, 'incident');
%!     assert(err.reason, 'must be greater than 0');
%! end

%!test
%! [result, err] = ricemath.thinfilm.critical_angle(1, 2);
%! assert(isempty(result));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(isempty(err.field));
%! assert(err.message, ['no value: ' err.reason]);

%!test
%! [result, err] = ricemath.thinfilm.brewster_angle(1, 2);
%! assert(isempty(err));
%! expected = ricemath.thinfilm.brewster_angle(1, 2);
%! assert(typecast(result, 'uint64'), typecast(expected, 'uint64'));
