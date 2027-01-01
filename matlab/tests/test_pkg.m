function test_pkg()
    % TEST_PKG Install only into a temporary prefix and restore package settings.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    previous_path = path();
    addpath(fullfile(root, 'matlab', 'pkg'));
    path_cleanup = onCleanup(@() path(previous_path));
    entries = strsplit(path(), pathsep());
    path(strjoin(cellfun(@make_absolute_filename, entries, ...
                         'UniformOutput', false), pathsep()));
    folder = tempname();
    mkdir(folder);
    folder_cleanup = onCleanup(@() rmdir(folder, 's'));
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    settings_cleanup = onCleanup(@() restore_settings(prefix, archprefix, local_list));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    mex_file = which('ricemath_thinfilm_mex');
    try
        build_pkg(fullfile(root, 'matlab', 'pkg', 'forbidden-output'), mex_file);
        error('test:missing', 'Checkout output was accepted');
    catch err
        assert(err.identifier, 'ricemath:thinfilm:package');
    end
    assert(exist(fullfile(root, 'matlab', 'pkg', 'forbidden-output'), 'dir'), 0);
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('install', '-local', archive);
    package_cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-thinfilm'));
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_thinfilm_mex ricemath_thinfilm_call;
    pkg('load', 'ricemath-thinfilm');
    assert(strncmp(which('ricemath_thinfilm_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.thinfilm.brewster_angle'), folder, numel(folder)));
    assert(strncmp(which('ricemath.thinfilm.uncertain_note_text'), folder, numel(folder)));
    assert(ricemath.thinfilm.uncertain_note_text(0), 'ok');
    angle = ricemath.thinfilm.brewster_angle(1, 1.5);
    assert(abs(angle - atan(1.5)) < 1e-14);
    assert(isa(ricemath.thinfilm.brewster_angle(single(1), single(1.5)), 'single'));
    assert(ricemath.thinfilm.version(), ...
           regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                  'version = "([^"]+)"', 'tokens', 'once'){1});
    clear package_cleanup;
    clear settings_cleanup;
    clear folder_cleanup;
    clear path_cleanup;
end

function restore_settings(prefix, archprefix, local_list)
    % RESTORE_SETTINGS Leave the caller's package registry and prefix untouched.
    clear pkg;
    pkg('prefix', prefix, archprefix);
    if exist(local_list, 'file') == 2
        pkg('local_list', local_list);
    end
end

%!test
%! test_pkg();
