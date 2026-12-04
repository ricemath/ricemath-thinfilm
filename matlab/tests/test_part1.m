function test_part1()
    % TEST_PART1 Gateway precision, shape, errors and generated API checks.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! assert(strcmp(ricemath.thinfilm.version(), ...
%!     regexp(fileread('Cargo.toml'), 'version = "([^"]+)"', 'tokens', 'once'){1}));
%! names = ricemath_thinfilm_mex('functions');
%! [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(listed))), sort(names(:)'));
%! for k = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+thinfilm', [names{k} '.m']), 'file'), 2);
%! end

%!test
%! result = ricemath.thinfilm.brewster_angle([1; 1.2], [1.4 1.5 1.6]);
%! assert(size(result), [2 3]);
%! for i = 1:2
%!     for j = 1:3
%!         expected = ricemath.thinfilm.brewster_angle([1; 1.2](i), [1.4 1.5 1.6](j));
%!         assert(typecast(result(i, j), 'uint64'), typecast(expected, 'uint64'));
%!     end
%! end
%! assert(isa(ricemath.thinfilm.brewster_angle(single(1), 1.5), 'single'));

%!test
%! try
%!     ricemath.thinfilm.brewster_angle(-1, 1.5);
%!     error('test:missing', 'Expected invalid input');
%! catch err
%!     assert(err.identifier, 'ricemath:thinfilm:invalid_input');
%!     assert(~isempty(strfind(err.message, 'incident')));
%! end
