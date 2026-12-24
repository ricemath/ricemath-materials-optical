*> Given measured inputs, when the -U entries of the COBOL binding call the C _propagate
*> functions, then value, std_dev and gradient agree with tests/data/uncertain_reference.tsv,
*> the nominal value has the plain result's bits, covariance and exact inputs follow the
*> full covariance sum, and invalid input, limit, seam and unavailable cases give the
*> status and notes of the C library. Run from the repository root.
identification division.
program-id. uncertain-test.
environment division.
input-output section.
file-control.
    select fin assign to dynamic ws-path organization is line sequential.
data division.
file section.
fd fin.
01 rec pic x(16384).
working-storage section.
copy "ricematherr.cpy".
copy "ricemathrec.cpy".
copy "ricemathunc.cpy".
01 ws-path pic x(200) value "tests/data/uncertain_reference.tsv".
01 eof-flag pic x value "N".
01 f-fn pic x(64).
01 f-mat pic x(16).
01 f-args pic x(4096).
01 f-sd pic x(4096).
01 f-comp pic x(16).
01 f-val pic x(128).
01 f-grad pic x(4096).
01 f-sigma pic x(128).
01 f-tol pic x(32).
01 txt pic x(4096).
01 tok pic x(128).
01 ptr binary-long.
01 tlen binary-long.
01 n binary-long.
01 i binary-long.
01 j binary-long.
01 w comp-2 occurs 32.
01 args comp-2 occurs 8.
01 sds comp-2 occurs 8.
01 grad comp-2 occurs 8.
01 na binary-long.
01 cmp binary-long.
01 tol comp-2.
01 want comp-2.
01 sigma comp-2.
01 base-len binary-long.
01 plain comp-2.
01 plain-bits redefines plain binary-double unsigned.
01 got-bits binary-double unsigned.
01 got-d redefines got-bits comp-2.
01 pst binary-long.
01 one comp-2.
01 pk comp-2.
01 plam comp-2.
01 pout comp-2.
01 pout-bits redefines pout binary-double unsigned.
01 bad-bits binary-double unsigned.
01 bad-d redefines bad-bits comp-2.
01 midx binary-double unsigned.
01 nullp usage pointer.
01 var comp-2.
01 d1 comp-2.
01 d2 comp-2.
01 seen binary-long value 0.
01 fails binary-long value 0.
01 kind binary-long.
01 line-no binary-long value 0.
procedure division.
main.
    set nullp to null
    perform reference-table
    perform covariance-and-exact
    perform invalid-inputs
    perform limit-warning
    perform corner-and-seam
    perform unavailable-output
    display "uncertain: rows=" seen " failures=" fails
    if fails > 0 or seen < 100
        display "uncertain failed"
        move 1 to return-code
    end-if
    stop run.

fail-check.
    add 1 to fails
    display "FAIL " function trim(tok).

*> tok -> one: the exact double of the decimal text (the C library reads it; NUMVAL-F is not
*> exact and a nominal at a range limit needs the exact bits).
parse-one.
    move low-value to tok(128:1)
    call "sscanf" using by reference tok z"%lf" by reference one returning pst.

*> txt -> w(1..n)
parse-list.
    move 0 to n
    compute tlen = function length(function trim(txt trailing))
    move 1 to ptr
    perform until ptr > tlen
        move spaces to tok
        unstring txt(1:tlen) delimited by "," into tok with pointer ptr
        add 1 to n
        perform parse-one
        move one to w(n)
    end-perform.

reference-table.
    open input fin
    perform until eof-flag = "Y"
        read fin
            at end move "Y" to eof-flag
            not at end
                add 1 to line-no
                if rec(1:1) not = "#" and rec(1:8) not = "function" and rec not = spaces
                    perform reference-row
                end-if
        end-read
    end-perform
    close fin.

reference-row.
    move spaces to f-fn f-mat f-args f-sd f-comp f-val f-grad f-sigma f-tol
    unstring rec delimited by x"09" into f-fn f-mat f-args f-sd f-comp f-val f-grad f-sigma f-tol
    move f-args to txt
    perform parse-list
    move n to na
    perform varying i from 1 by 1 until i > na
        move w(i) to RM-U-VALUE(i)
        move w(i) to args(i)
    end-perform
    move f-sd to txt
    perform parse-list
    perform varying i from 1 by 1 until i > na
        move w(i) to RM-U-STD-DEV(i)
    end-perform
    compute cmp = function numval(f-comp)
    move f-grad to txt
    perform parse-list
    perform varying i from 1 by 1 until i > na
        move w(i) to grad(i)
    end-perform
    move f-tol to tok
    perform parse-one
    move one to tol
    compute tlen = function length(function trim(f-fn trailing))
    move "N" to RM-U-USE-CORR
    if f-fn(tlen - 9:10) = "_propagate"
        compute base-len = tlen - 10
        move "Y" to RM-U-USE-CORR
        perform varying i from 1 by 1 until i > na
            perform varying j from 1 by 1 until j > na
                if i = j
                    move 1.0 to RM-U-CORR((i - 1) * na + j)
                else
                    move 0.25 to RM-U-CORR((i - 1) * na + j)
                end-if
            end-perform
        end-perform
    else
        compute base-len = tlen - 2
    end-if
    move spaces to RM-U-SYM
    perform entry-name
    if f-fn(1:base-len) = "refractive_index"
        compute midx = function numval(f-mat)
        call "rm_materialsoptical_material" using by value midx by reference RM-OPTIONAL-MATERIAL
            by value nullp returning RM-U-STATUS
    end-if
    perform RM-CALL-U
    add 1 to seen
    move f-fn to tok
    if RM-U-STATUS not = 0
        display "status " RM-U-STATUS " mat " f-mat " args " RM-U-VALUE(1) " " function trim(RM-DETAIL-FIELD) " " function trim(RM-DETAIL-REASON)
        perform fail-check
        exit paragraph
    end-if
    move f-val to tok
    move f-val to tok
    perform parse-one
    move one to want
    move RM-U-OUT-VALUE(cmp + 1) to d1
    move "value " to tok(1:6)
    perform close-check
    move f-sigma to tok
    perform parse-one
    move one to want
    move RM-U-OUT-STD-DEV(cmp + 1) to d1
    move "std_dev" to tok(1:7)
    perform close-check
    perform varying i from 1 by 1 until i > na
        move grad(i) to want
        move RM-U-OUT-GRAD(cmp * na + i) to d1
        move "gradient" to tok(1:8)
        perform close-check
    end-perform.

*> d1 must be within tol of want (relative, with the absolute floor of the table)
close-check.
    compute d2 = function abs(d1 - want)
    if d2 > tol * function abs(want) + 0.0000000000001
        display "FAIL " function trim(f-fn) " " function trim(tok(1:8)) " got=" d1 " want=" want
        add 1 to fails
    end-if.

*> Table name to the -U entry constant of ricemathunc.cpy.
entry-name.
    evaluate f-fn(1:base-len)
    when "absorption_coefficient" move RM-ABSORPTION-COEFFICIENT-U to RM-U-SYM
    when "extinction_coefficient" move RM-EXTINCTION-COEFFICIENT-U to RM-U-SYM
    when "photon_energy_ev" move RM-PHOTON-ENERGY-EV-U to RM-U-SYM
    when "wavelength_um" move RM-WAVELENGTH-UM-U to RM-U-SYM
    when "wavenumber_per_cm" move RM-WAVENUMBER-PER-CM-U to RM-U-SYM
    when "wavelength_from_wavenumber_um" move RM-WAVELENGTH-FROM-WAVENUMBER-UM-U to RM-U-SYM
    when "frequency_thz" move RM-FREQUENCY-THZ-U to RM-U-SYM
    when "wavelength_from_frequency_um" move RM-WAVELENGTH-FROM-FREQUENCY-UM-U to RM-U-SYM
    when "permittivity_from_nk" move RM-PERMITTIVITY-FROM-NK-U to RM-U-SYM
    when "nk_from_permittivity" move RM-NK-FROM-PERMITTIVITY-U to RM-U-SYM
    when "drude" move RM-DRUDE-U to RM-U-SYM
    when "tauc_lorentz" move RM-TAUC-LORENTZ-U to RM-U-SYM
    when "conrady" move RM-CONRADY-U to RM-U-SYM
    when "conrady_derivatives" move RM-CONRADY-DERIVATIVES-U to RM-U-SYM
    when "group_index" move RM-GROUP-INDEX-U to RM-U-SYM
    when "group_velocity_dispersion" move RM-GROUP-VELOCITY-DISPERSION-U to RM-U-SYM
    when "dispersion_parameter" move RM-DISPERSION-PARAMETER-U to RM-U-SYM
    when "abbe_number" move RM-ABBE-NUMBER-U to RM-U-SYM
    when "refractive_index" move RM-REFRACTIVE-INDEX-U to RM-U-SYM
    end-evaluate.

set-photon.
    move RM-PHOTON-ENERGY-EV-U to RM-U-SYM
    move "N" to RM-U-USE-CORR.

set-absorption.
    move RM-ABSORPTION-COEFFICIENT-U to RM-U-SYM
    move 0.01 to RM-U-VALUE(1)
    move 0.001 to RM-U-STD-DEV(1)
    move 0.8 to RM-U-VALUE(2)
    move 0.02 to RM-U-STD-DEV(2).

covariance-and-exact.
    perform set-absorption
    move 1.0 to RM-U-CORR(1)
    move 0.5 to RM-U-CORR(2)
    move 0.5 to RM-U-CORR(3)
    move 1.0 to RM-U-CORR(4)
    move "Y" to RM-U-USE-CORR
    perform RM-CALL-U
    move "correlated call" to tok
    if RM-U-STATUS not = 0 perform fail-check end-if
    compute var = RM-U-OUT-GRAD(1) ** 2 * RM-U-STD-DEV(1) ** 2
        + RM-U-OUT-GRAD(2) ** 2 * RM-U-STD-DEV(2) ** 2
        + 2 * 0.5 * RM-U-OUT-GRAD(1) * RM-U-OUT-GRAD(2) * RM-U-STD-DEV(1) * RM-U-STD-DEV(2)
    move 0.000000000001 to tol
    move var to want
    compute d1 = RM-U-OUT-STD-DEV(1) ** 2
    move "full covariance sum" to f-fn
    move "std_dev" to tok
    perform close-check
*> The omitted correlation is the identity.
    move "N" to RM-U-USE-CORR
    perform RM-CALL-U
    move RM-U-OUT-STD-DEV(1) to d1
    move 1.0 to RM-U-CORR(2)
    move 0.0 to RM-U-CORR(2)
    move 0.0 to RM-U-CORR(3)
    move "Y" to RM-U-USE-CORR
    perform RM-CALL-U
    move "identity correlation" to tok
    if RM-U-OUT-STD-DEV(1) not = d1 perform fail-check end-if
*> One exact input adds no variance.
    move 0.0 to RM-U-STD-DEV(1)
    move "N" to RM-U-USE-CORR
    perform RM-CALL-U
    compute want = function abs(RM-U-OUT-GRAD(2)) * RM-U-STD-DEV(2)
    move RM-U-OUT-STD-DEV(1) to d1
    move "exact input" to f-fn
    move "std_dev" to tok
    perform close-check
*> Wholly exact inputs.
    move 0.0 to RM-U-STD-DEV(2)
    perform RM-CALL-U
    move "wholly exact" to tok
    if RM-U-STATUS not = 0 or RM-U-OUT-STD-DEV(1) not = 0 or RM-U-OUT-NOTE(1) not = 0
        perform fail-check
    end-if
*> Plain call and measured nominal value have the same bits.
    move 0.01 to pk
    move 0.8 to plam
    call "rm_materialsoptical_absorption_coefficient" using by value pk plam
        by reference pout by value nullp returning pst
    move "plain bits" to tok
    move RM-U-OUT-VALUE(1) to got-d
    if pst not = 0 or got-bits not = pout-bits perform fail-check end-if.

invalid-inputs.
    perform set-photon
    move 1.0 to RM-U-VALUE(1)
    move 0.0 to RM-U-OUT-VALUE(1)
    move 17.0 to RM-U-OUT-VALUE(1)
    perform varying i from 1 by 1 until i > 3
        evaluate i
        when 1 move -1.0 to RM-U-STD-DEV(1)
        when 2 move 9218868437227405312 to bad-bits
               move bad-d to RM-U-STD-DEV(1)
        when 3 move 9221120237041090560 to bad-bits
               move bad-d to RM-U-STD-DEV(1)
        end-evaluate
        move spaces to RM-DETAIL-FIELD
        perform RM-CALL-U
        move "bad std_dev kind" to tok
        compute kind = function mod(RM-U-STATUS, 256)
        if kind not = RM-INVALID-INPUT perform fail-check end-if
        move "bad std_dev names std_dev" to tok
        if RM-DETAIL-FIELD(1:7) not = "std_dev" perform fail-check end-if
    end-perform
    move "output unchanged on failure" to tok
    if RM-U-OUT-VALUE(1) not = 17.0 perform fail-check end-if
    move -1.0 to RM-U-VALUE(1)
    move 0.1 to RM-U-STD-DEV(1)
    move spaces to RM-DETAIL-FIELD
    perform RM-CALL-U
    move "bad nominal names the input" to tok
    if RM-U-STATUS = 0 or RM-DETAIL-FIELD(1:9) not = "lambda_um" perform fail-check end-if.

limit-warning.
    move 0 to midx
    call "rm_materialsoptical_material" using by value midx by reference RM-OPTIONAL-MATERIAL
        by value nullp returning RM-U-STATUS
    move RM-REFRACTIVE-INDEX-U to RM-U-SYM
    move "N" to RM-U-USE-CORR
    compute RM-U-VALUE(1) = RM-MAT-RANGE-UM(1) + 0.001
    move 0.01 to RM-U-STD-DEV(1)
    perform RM-CALL-U
    move RM-U-OUT-NOTE(1) to RM-U-NOTE-IN
    perform RM-NOTE-TEXT
    move "near_limit succeeds" to tok
    if RM-U-STATUS not = 0 perform fail-check end-if
    move "near_limit kind" to tok
    if function mod(RM-U-OUT-NOTE(1), 256) not = RM-NOTE-NEAR-LIMIT perform fail-check end-if
    move "note text" to tok
    if RM-U-NOTE-TEXT(1:10) not = "near_limit" perform fail-check end-if
    move "note names the input" to tok
    if RM-U-NOTE-TEXT(function length(function trim(RM-U-NOTE-TEXT)) - 9:10) not = "(input 1)"
        perform fail-check
    end-if
    move "full result" to tok
    if RM-U-OUT-STD-DEV(1) <= 0 perform fail-check end-if.

*> Tauc-Lorentz has a seam at energy = eg: a corner, so a near_limit note and a full result.
corner-and-seam.
    move RM-TAUC-LORENTZ-U to RM-U-SYM
    move "N" to RM-U-USE-CORR
    move 2.0 to RM-U-VALUE(1)
    move 0.01 to RM-U-STD-DEV(1)
    move 1.0 to RM-U-VALUE(2)
    move 100.0 to RM-U-VALUE(3)
    move 3.0 to RM-U-VALUE(4)
    move 1.0 to RM-U-VALUE(5)
    move 2.0 to RM-U-VALUE(6)
    move 0.01 to RM-U-STD-DEV(6)
    perform varying i from 2 by 1 until i > 5
        move 0.0 to RM-U-STD-DEV(i)
    end-perform
    perform RM-CALL-U
    move "seam call succeeds" to tok
    if RM-U-STATUS not = 0 perform fail-check end-if
    move "seam reports near_limit" to tok
    if function mod(RM-U-OUT-NOTE(1), 256) not = RM-NOTE-NEAR-LIMIT perform fail-check end-if
    move "seam keeps its gradient" to tok
    if RM-U-OUT-STD-DEV(1) <= 0 perform fail-check end-if.

*> The origin has no finite slope: every output is unavailable, so the call fails.
unavailable-output.
    move RM-NK-FROM-PERMITTIVITY-U to RM-U-SYM
    move "N" to RM-U-USE-CORR
    move 0.0 to RM-U-VALUE(1) RM-U-VALUE(2)
    move 0.01 to RM-U-STD-DEV(1) RM-U-STD-DEV(2)
    perform RM-CALL-U
    move "no output remains: the call fails" to tok
    if RM-U-STATUS = 0 perform fail-check end-if.

copy "ricemathuncp.cpy".
