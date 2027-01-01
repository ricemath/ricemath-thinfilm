function test_note_text()
    % TEST_NOTE_TEXT Decode the C note kinds, positions and unknown codes.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! lookup = @ricemath.thinfilm.uncertain_note_text;
%! assert(lookup(0), 'ok');
%! near = 'near_limit: the two-standard-deviation interval of an input reaches a limit or seam';
%! unavailable = 'unavailable: a jump at a seam leaves this output without a finite uncertainty';
%! for position = [0 1 63]
%!     assert(lookup(256 * position), 'ok');
%!     assert(lookup(256 * position + 1), near);
%!     assert(lookup(256 * position + 2), unavailable);
%! end
%! assert(lookup(3), 'unknown note');
%! assert(lookup(-1), 'unknown note');
%! assert(lookup(-2147483648), 'ok');
%! assert(lookup(2147483647), 'unknown note');

%!test
%! bad = {[], [1 2], NaN, Inf, 0.5, 2147483648, -2147483649, '1', 1i, sparse(1)};
%! for k = 1:numel(bad)
%!     try
%!         ricemath.thinfilm.uncertain_note_text(bad{k});
%!         error('test:missing', 'Expected an argument error');
%!     catch err
%!         assert(err.identifier, 'ricemath:thinfilm:arguments');
%!     end
%! end
