function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an Octave binary package outside the source checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = output_path(out_dir);
    if strcmp(out_dir, root) || strncmp(out_dir, [root filesep], numel(root) + 1)
        error('ricemath:thinfilm:package', 'Package output must be outside the checkout');
    end
    if exist(mex_file, 'file') == 0
        error('ricemath:thinfilm:package', 'MEX file does not exist');
    end
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    crate_version = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                           'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, crate_version{1}), 'Package version differs from Cargo.toml');
    mkdir(out_dir);
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-thinfilm-' version{1}];
    package = fullfile(stage, name);
    mkdir(package);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'inst'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath', '+thinfilm', '*.m'), ...
             fullfile(package, 'inst', '+ricemath', '+thinfilm'));
    copyfile(mex_file, fullfile(package, 'inst', ['ricemath_thinfilm_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quote = char(39);
    quoted = [quote strrep(generator, quote, [quote '"' quote '"' quote]) quote];
    [status, listed] = system(['python3 -I ' quoted ' --list']);
    assert(status == 0, 'Could not list generated functions');
    names = [strsplit(strtrim(listed)) {'uncertain_note_text'}];
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'Could not create package INDEX');
    index_cleanup = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-thinfilm >> Thin-film optics\nOptics\n');
    for k = 1:numel(names)
        fprintf(index, ' ricemath.thinfilm.%s\n', names{k});
    end
    clear index_cleanup;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function resolved = output_path(folder)
    % OUTPUT_PATH Resolve existing ancestors before creating any output folder.
    folder = make_absolute_filename(folder);
    suffix = {};
    while exist(folder, 'dir') == 0
        [parent, leaf, extension] = fileparts(folder);
        assert(~strcmp(parent, folder), 'No existing output ancestor');
        assert(~strcmp([leaf extension], '..'), 'Output parent traversal must already exist');
        suffix = [{[leaf extension]} suffix];
        folder = parent;
    end
    resolved = fullfile(canonicalize_file_name(folder), suffix{:});
end
