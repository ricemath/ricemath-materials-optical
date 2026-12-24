identification division.
program-id. quickstart.
data division.
working-storage section.
copy "ricematherr.cpy".
copy "ricemathrec.cpy".
01 wavelength comp-2.
01 energy comp-2.
01 shown pic -9.9999999.
01 rc binary-long.
01 kind binary-long.
01 nullp usage pointer.
procedure division.
main.
    set nullp to null
    move 0.5 to wavelength
    call "rm_materialsoptical_photon_energy_ev" using by value wavelength
        by reference energy by value nullp returning rc
    move energy to shown
    display "photon energy at 0.5 um: " shown " eV, status " rc
    move -0.5 to wavelength
    call "rm_materialsoptical_photon_energy_ev" using by value wavelength
        by reference energy by value nullp returning rc
    compute kind = function mod(rc, 256)
    display "wavelength -0.5 um: status " rc ", kind " kind
    stop run.
