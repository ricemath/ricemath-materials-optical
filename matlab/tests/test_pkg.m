function test_pkg()
    % TEST_PKG Build and load a package using only temporary install state.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, saved_path, prefix, archprefix, local_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_materialsoptical_mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_materialsoptical_mex;
    pkg('load', 'ricemath-materialsoptical');
    assert(strncmp(which('ricemath_materialsoptical_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.materialsoptical.photon_energy_ev'), folder, numel(folder)));
    assert(ricemath.materialsoptical.photon_energy_ev(1), ...
           ricemath.materialsoptical.photon_energy_ev(2) * 2);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '^Version: (\S+)', 'tokens', 'once', 'lineanchors');
    assert(ricemath.materialsoptical.version(), version{1});
end

function restore_package(folder, saved_path, prefix, archprefix, local_list)
    % Restore all process state even if installation or a test assertion fails.
    if strcmp(pkg('local_list'), fullfile(folder, 'packages'))
        installed = pkg('list');
        if any(cellfun(@(p) strcmp(p.name, 'ricemath-materialsoptical'), installed))
            pkg('unload', 'ricemath-materialsoptical');
            pkg('uninstall', '-local', 'ricemath-materialsoptical');
        end
    end
    clear ricemath_materialsoptical_mex;
    pkg('prefix', prefix, archprefix);
    if exist(local_list, 'file')
        pkg('local_list', local_list);
    else
        clear pkg;
        pkg('prefix', prefix, archprefix);
    end
    path(saved_path);
    rmdir(folder, 's');
end

%!test
%! # Given a built MEX file, when installed and loaded, then only temporary package paths are used.
%! test_pkg();
