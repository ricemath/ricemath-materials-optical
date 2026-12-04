function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the checkout.
    %   archive = build_pkg(out_dir, mex_file) returns the tar.gz filename.
    %   mex_file must be built for the destination Octave and platform.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = external_directory(out_dir, root);
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'build_pkg:mex', 'MEX file not found');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '^Version: (\S+)', 'tokens', 'once', 'lineanchors');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    crate_version = regexp(cargo, '^version\s*=\s*"([^"]+)"', ...
                           'tokens', 'once', 'lineanchors');
    assert(strcmp(version{1}, crate_version{1}), 'build_pkg:version', ...
           'DESCRIPTION version differs from Cargo.toml');
    [status, names] = system(['python3 -I "' root '/tools/matlab/gen_mex.py" --list']);
    assert(status == 0, 'build_pkg:list', 'Could not list the generated API');
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-materialsoptical-' version{1}];
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    write_text(fullfile(package, 'COPYING'), ...
               [fileread(fullfile(root, 'LICENSE-MIT')) newline ...
                fileread(fullfile(root, 'LICENSE-APACHE'))]);
    index = sprintf('ricemath-materialsoptical >> Optical material models\nModels and utilities\n');
    functions = [strsplit(strtrim(names), newline), {'version'}];
    for i = 1:numel(functions)
        index = [index sprintf(' ricemath.materialsoptical.%s\n', functions{i})];
    end
    write_text(fullfile(package, 'INDEX'), index);
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function directory = external_directory(directory, root)
    % Resolve existing parents before creating any output, including symlinks.
    directory = make_absolute_filename(directory);
    parent = directory;
    suffix = '';
    while ~exist(parent, 'dir')
        [parent, leaf, ext] = fileparts(parent);
        assert(~isempty(leaf), 'build_pkg:path', 'Invalid output directory');
        suffix = fullfile([leaf ext], suffix);
    end
    parts = strsplit(suffix, filesep);
    assert(~any(strcmp(parts, '..')), 'build_pkg:path', ...
           'Output directory must not traverse a missing parent');
    directory = fullfile(canonicalize_file_name(parent), suffix);
    root = canonicalize_file_name(root);
    assert(~strcmp(directory, root) && ~strncmp(directory, [root filesep], numel(root) + 1), ...
           'build_pkg:tree', 'Output directory must be outside the checkout');
end

function write_text(file, text)
    % Close each staging file even if writing fails.
    fid = fopen(file, 'w');
    assert(fid >= 0, 'build_pkg:write', 'Cannot open staging file');
    cleanup = onCleanup(@() fclose(fid));
    fprintf(fid, '%s', text);
end
