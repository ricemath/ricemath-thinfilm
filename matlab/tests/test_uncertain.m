function test_uncertain()
    % TEST_UNCERTAIN Proof of tests/features/uncertain_matlab.feature.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function item = rec(number, spread, exact)
%!    if exact
%!        item = number;
%!    else
%!        item = struct('value', number, 'std_dev', spread);
%!    end
%!endfunction

%!function info = describe(name)
%!    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%!    text = fileread(fullfile(root, 'matlab', 'generated', '+ricemath', '+thinfilm', [name '.m']));
%!    pattern = ['ricemath_thinfilm_call\(''\w+'', \{([^}]*)\}, ''(\w+)'', ' ...
%!               'varargin, nargout, \{([^}]*)\}'];
%!    token = regexp(text, pattern, 'tokens', 'once');
%!    pick = @(piece) regexp(piece, '''([^'']*)''', 'tokens');
%!    kinds = cellfun(@(entry) entry{1}, pick(token{1}), 'UniformOutput', false);
%!    labels = cellfun(@(entry) entry{1}, pick(token{3}), 'UniformOutput', false);
%!    info = struct('kinds', {kinds}, 'output', token{2}, 'labels', {labels});
%!endfunction

%!function args = build(info, flat, devs, lead, exact)
%!    k = 0;
%!    args = cell(1, numel(info.kinds));
%!    for i = 1:numel(info.kinds)
%!        if any(strcmp(info.labels{i}, {'polarization', 'pairs', 'order'}))
%!            args{i} = lead;
%!            continue
%!        end
%!        switch info.kinds{i}
%!            case '1'
%!                k = k + 1;
%!                args{i} = rec(flat(k), devs(k), exact);
%!            case 'complex'
%!                args{i} = struct('re', rec(flat(k + 1), devs(k + 1), exact), ...
%!                                 'im', rec(flat(k + 2), devs(k + 2), exact));
%!                k = k + 2;
%!            case 'layer'
%!                args{i} = struct('index', struct('re', rec(flat(k + 1), devs(k + 1), exact), ...
%!                                                 'im', rec(flat(k + 2), devs(k + 2), exact)), ...
%!                                 'thickness', rec(flat(k + 3), devs(k + 3), exact));
%!                k = k + 3;
%!        end
%!    end
%!endfunction

%!function x = part(x, component, output)
%!    if strcmp(output, 'complex')
%!        names = {'re', 'im'};
%!        x = x.(names{component + 1});
%!    else
%!        x = x(component + 1);
%!    end
%!endfunction

%!function same = same_bits(a, b)
%!    same = isequal(typecast(a, 'uint64'), typecast(b, 'uint64'));
%!endfunction

%!function result = call_named(name, args)
%!    result = feval(['ricemath.thinfilm.' name], args{:});
%!endfunction

%!function rows = read_rows()
%!    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%!    lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%!    rows = {};
%!    for k = 1:numel(lines)
%!        if isempty(lines{k}) || lines{k}(1) == '#'
%!            continue
%!        end
%!        rows{end + 1} = strsplit(lines{k}, "\t");
%!    end
%!endfunction

% Scenario 'Plain calls do not change'
%!test
%! assert(ricemath.thinfilm.brewster_angle(1, 1.5), atan2(1.5, 1), 4 * eps);
%! plain = ricemath.thinfilm.brewster_angle(1, 1.5);
%! assert(isnumeric(plain) && isscalar(plain) && isa(plain, 'double'));
%! assert(isnumeric(ricemath.thinfilm.brewster_angle(single(1), single(1.5))));
%! assert(class(ricemath.thinfilm.brewster_angle(single(1), single(1.5))), 'single');
%! [result, err] = ricemath.thinfilm.brewster_angle(-1, 1.5);
%! assert(err.message, 'invalid input incident: must be greater than 0');
%! one = struct('re', 1, 'im', 0);
%! two = struct('re', 1.5, 'im', 0);
%! assert(isfield(ricemath.thinfilm.fresnel_reflection(0, one, two, 0.3), 're'));
%! try
%!     ricemath.thinfilm.brewster_angle('a', 1.5);
%!     error('test:missing', 'expected an error');
%! catch thrown
%!     assert(thrown.identifier, 'ricemath:thinfilm:arguments');
%! end

% Scenario 'Uncertain calls agree with the reference'
%!test
%! rows = read_rows();
%! checked = 0;
%! for r = 1:numel(rows)
%!     row = rows{r};
%!     if str2double(row{6}) ~= 0
%!         continue
%!     end
%!     name = row{1};
%!     component = str2double(row{2});
%!     flat = cellfun(@str2double, strsplit(row{4}, ';'));
%!     devs = cellfun(@str2double, strsplit(row{5}, ';'));
%!     want = cellfun(@str2double, strsplit(row{7}, ';'));
%!     want_sd = str2double(row{8});
%!     info = describe(name);
%!     if any(strcmp(info.labels, 'pairs'))
%!         leads = 1:40;
%!     elseif any(strcmp(info.labels, 'order'))
%!         leads = 1:6;
%!     else
%!         leads = double(row{3} == 'P');
%!     end
%!     found = false;
%!     for lead = leads
%!         try
%!             result = call_named(name, build(info, flat, devs, lead, false));
%!         catch
%!             continue
%!         end
%!         grad = result.gradient(component + 1, :);
%!         if numel(grad) ~= numel(want) || any(abs(grad - want) > 1e-9 * (1 + abs(want)))
%!             continue
%!         end
%!         sd = part(result.std_dev, component, info.output);
%!         assert(abs(sd - want_sd) <= 1e-9 * (1 + abs(want_sd)), [name ' std_dev']);
%!         plain = call_named(name, build(info, flat, devs, lead, true));
%!         got = part(result.value, component, info.output);
%!         assert(same_bits(got, part(plain, component, info.output)), [name ' value bits']);
%!         found = true;
%!         break
%!     end
%!     assert(found, [name ' component agrees']);
%!     checked = checked + 1;
%! end
%! assert(checked > 0);

% Scenario 'Structs mix with plain numbers'
%!test
%! r = @(v, s) struct('value', v, 'std_dev', s);
%! mixed = ricemath.thinfilm.fresnel_reflection(0, struct('re', r(1, 0.01), 'im', 0), ...
%!                                             struct('re', 1.5, 'im', 0), 0.3);
%! full = ricemath.thinfilm.fresnel_reflection(0, struct('re', r(1, 0.01), 'im', r(0, 0)), ...
%!                                             struct('re', r(1.5, 0), 'im', r(0, 0)), r(0.3, 0));
%! assert(isequal(mixed, full));
%! exact = ricemath.thinfilm.brewster_angle(struct('value', 1, 'std_dev', 0), ...
%!                                           struct('value', 1.5, 'std_dev', 0));
%! assert(exact.std_dev, 0);
%! assert(same_bits(exact.value, ricemath.thinfilm.brewster_angle(1, 1.5)));
%! assert(isempty(fieldnames(exact.unavailable)));
%! assert(isempty(exact.near_limit));

% Scenario outline 'Invalid uncertain input gives an error'
%!test
%! good = struct('value', 1, 'std_dev', 0.001);
%! bad = {-1, Inf, -Inf, NaN};
%! for k = 1:numel(bad)
%!     try
%!         ricemath.thinfilm.brewster_angle(struct('value', 1, 'std_dev', bad{k}), 1.5);
%!         error('test:missing', 'expected an error');
%!     catch thrown
%!         assert(thrown.identifier, 'ricemath:thinfilm:bad_std_dev');
%!         assert(~isempty(strfind(thrown.message, 'std_dev')));
%!     end
%! end
%! try
%!     ricemath.thinfilm.brewster_angle([good good], 1.5);
%!     error('test:missing', 'expected an error');
%! catch thrown
%!     assert(~isempty(strfind(thrown.message, 'array of structs')));
%! end
%! try
%!     ricemath.thinfilm.brewster_angle(struct('value', -1, 'std_dev', 0.1), 1.5);
%!     error('test:missing', 'expected an error');
%! catch thrown
%!     assert(thrown.identifier, 'ricemath:thinfilm:invalid_input');
%!     assert(thrown.message, 'invalid input incident: must be greater than 0');
%! end

% Scenario outline 'Near a limit or corner gives a warning'
%!test
%! lastwarn('');
%! result = ricemath.thinfilm.brewster_angle(struct('value', 0.001, 'std_dev', 0.1), 1.5);
%! [message, identifier] = lastwarn();
%! assert(identifier, 'ricemath:thinfilm:near_limit');
%! assert(~isempty(strfind(message, 'incident')));
%! assert(result.near_limit, {'incident'});
%! assert(isfinite(result.value) && isfinite(result.std_dev));
%! lastwarn('');
%! far = ricemath.thinfilm.brewster_angle(struct('value', 1, 'std_dev', 0.001), 1.5);
%! assert(lastwarn(), '');
%! assert(isempty(far.near_limit));
%! corner = ricemath.thinfilm.rho_from_angles(struct('value', 0, 'std_dev', 0.001), ...
%!                                             struct('value', 1, 'std_dev', 0.001));
%! assert(any(strcmp(corner.near_limit, 'psi')));

% Scenario outline 'A jump makes an output unavailable'
%!test
%! rows = read_rows();
%! seen = false;
%! for pi_over = [0.001 -0.001]
%!     rp = struct('re', 1, 'im', struct('value', 0, 'std_dev', 0.001));
%!     rs = struct('re', struct('value', -1 + pi_over, 'std_dev', 0.001), 'im', 0);
%!     result = ricemath.thinfilm.ellipsometric_angles(rp, rs);
%!     names = fieldnames(result.unavailable);
%!     if ~isempty(names)
%!         seen = true;
%!         assert(any(isnan(reshape(result.value, 1, []))));
%!         assert(any(~isnan(reshape(result.value, 1, []))));
%!         assert(~isempty(result.unavailable.(names{1})));
%!     end
%! end
%! assert(seen);

% Scenario 'The page shows the plain call first'
%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! page = fileread(fullfile(root, 'docs', 'matlab.md'));
%! plain = strfind(page, '## Quick start');
%! section = strfind(page, '## Uncertainty');
%! assert(~isempty(plain) && ~isempty(section) && plain(1) < section(1));
%! tail = page(section(1):end);
%! words = {'Plain calls do not change', 'independent', 'gradient', 'Uncertain', ...
%!          'cannot be recognized'};
%! for needle = words
%!     assert(~isempty(strfind(tail, needle{1})), needle{1});
%! end
%! assert(isempty(strfind(page(1:section(1)), 'uncertain')));
