*> Given every row of the repository fixtures, when each function that COBOL can
*> call is called (f64 and, through a COMP-1 overlay, f32), then the status and
*> the values agree with the row. Run from the repository root (cobol/gate.sh does).
identification division.
program-id. replay.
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
01 ws-path pic x(200).
01 eof-flag pic x value "N".
01 single-flag pic x value "N".
01 sym pic x(96).
01 f-fn pic x(64).
01 f-args pic x(8192).
01 f-err pic x(64).
01 f-o pic x(2048).
01 f-sc pic x(2048).
01 txt pic x(8192).
01 tok pic x(64).
01 ptr binary-long.
01 tlen binary-long.
01 n binary-long.
01 i binary-long.
01 na binary-long.
01 nexp binary-long.
01 nout binary-long.
01 nsc binary-long.
01 w comp-2 occurs 64.
01 a comp-2 occurs 64.
01 expv comp-2 occurs 8.
01 scv comp-2 occurs 8.
01 fa comp-1 occurs 64.
01 flt.
   05 fle occurs 8.
      10 flv comp-1.
      10 filler pic x(4).
01 fld redefines flt.
   05 fde comp-2 occurs 8.
01 got comp-2 occurs 3.
01 out-d comp-2 occurs 3.
01 out-f comp-1 occurs 3.
01 st binary-long.
01 kind binary-long.
01 want-kind binary-long.
01 len-u binary-double unsigned.
01 idx-u binary-double unsigned.
01 fmt-u binary-char unsigned.
01 nullp usage pointer.
01 fp usage program-pointer.
01 pk.
   05 pk-re comp-1.
   05 pk-im comp-1.
01 pkd redefines pk comp-2.
01 symz pic x(100).
01 nan-bits binary-double unsigned value 9221120237041090560.
01 nan-val redefines nan-bits comp-2.
01 inf-bits binary-double unsigned value 9218868437227405312.
01 inf-val redefines inf-bits comp-2.
01 ninf-bits binary-double unsigned value 18442240474082181120.
01 ninf-val redefines ninf-bits comp-2.
01 dec-abs pic s9(8)v9(30).
01 bx binary-double unsigned.
01 rx redefines bx comp-2.
01 bq binary-double unsigned.
01 ry redefines bq comp-2.
01 n-exp binary-long.
01 tail-n binary-long.
01 dlo pic s9(8)v9(30).
01 dhi pic s9(8)v9(30).
01 diff comp-2.
01 tol comp-2.
01 rel comp-2.
01 rows binary-long value 0.
01 fails binary-long value 0.
01 calls binary-long value 0.
01 skipped binary-long value 0.
01 rejects binary-long value 0.
01 ok-row pic x.
procedure division.
main.
    set nullp to null
    move "tests/fixtures/values.tsv" to ws-path
    move "N" to single-flag
    perform process-file
    move "tests/fixtures/values_f32.tsv" to ws-path
    move "Y" to single-flag
    perform process-file
    display "cobol replay: rows=" rows " calls=" calls " rejects=" rejects
        " failures=" fails " not-callable-or-not-replayed=" skipped
    if fails > 0 or calls < 100 or rejects < 1
        display "replay failed"
        move 1 to return-code
    end-if
    stop run.

process-file.
    move "N" to eof-flag
    open input fin
    perform until eof-flag = "Y"
        read fin
            at end move "Y" to eof-flag
            not at end
                if rec(1:1) not = "#" and rec(1:9) not = "function" and rec not = spaces
                    perform process-row
                end-if
        end-read
    end-perform
    close fin.

*> txt -> w(1..n): comma list; "-" gives n = 0
parse-list.
    move 0 to n
    if txt(1:2) = "- " or txt = spaces
        exit paragraph
    end-if
    compute tlen = function length(function trim(txt trailing))
    move 1 to ptr
    perform until ptr > tlen
        move spaces to tok
        unstring txt(1:tlen) delimited by "," into tok with pointer ptr
        add 1 to n
        evaluate function trim(tok)
        when "nan" move nan-val to w(n)
        when "inf" move inf-val to w(n)
        when "-inf" move ninf-val to w(n)
        when other perform decimal-to-double
        end-evaluate
    end-perform.

*> GnuCOBOL truncates a decimal when it makes a double. Step to the next double up in size
*> when the decimal is closer to it, so each argument is the nearest double, as in the reference.
decimal-to-double.
    compute rx = function abs(function numval-f(tok))
    if rx >= 0.000000001 and rx < 100000000
        move 0 to n-exp
        inspect tok tallying n-exp for all "e" all "E"
        if n-exp = 0
            compute dec-abs = function abs(function numval(tok))
        else
            compute dec-abs = rx
        end-if
        move bx to bq
        add 1 to bq
        compute dlo = dec-abs - rx
        compute dhi = ry - dec-abs
        if dhi < dlo
            move ry to rx
        end-if
    end-if
    if tok(1:1) = "-"
        compute w(n) = 0 - rx
    else
        move rx to w(n)
    end-if.

process-row.
    add 1 to rows
    move spaces to f-fn f-args f-err f-o f-sc
    unstring rec delimited by x"09" into f-fn f-args f-err f-o f-sc
    move f-args to txt
    perform parse-list
    move n to na
    perform varying i from 1 by 1 until i > na
        move w(i) to a(i)
        move w(i) to fa(i)
    end-perform
    perform varying i from 1 by 1 until i > 8 or i > na
        move w(i) to flv(i)
    end-perform
    move f-o to txt
    perform parse-list
    move n to nexp
    perform varying i from 1 by 1 until i > nexp or i > 8
        move w(i) to expv(i)
    end-perform
    move f-sc to txt
    perform parse-list
    move n to nsc
    perform varying i from 1 by 1 until i > nsc or i > 8
        move w(i) to scv(i)
    end-perform
    move spaces to sym
    if single-flag = "Y"
        string "rm_materialsoptical_" function trim(f-fn) "_f32" delimited by size into sym
    else
        string "rm_materialsoptical_" function trim(f-fn) delimited by size into sym
    end-if
    move -1 to st
    move 0 to nout
    move spaces to symz
    string function trim(sym) x"00" delimited by size into symz
    call "dlsym" using by value 0 by reference symz returning fp
    perform dispatch
    if nout = -1
        add 1 to skipped
    else
        perform check-row
    end-if.

dispatch.
    evaluate function trim(f-fn)
    when "conrady" when "group_index" when "group_velocity_dispersion"
    when "dispersion_parameter" when "abbe_number" when "absorption_coefficient"
    when "photon_energy_ev" when "wavelength_um"
        perform call-scalars
    when "permittivity_from_nk" when "drude"
        perform call-scalars-complex
    when "nk_from_permittivity"
        perform call-nk-from-eps
    when "sellmeier" when "sellmeier2" when "cauchy" when "polynomial" when "gas"
        perform call-pairs
    when "sellmeier_derivatives"
        perform call-pairs-derivatives
    when "herzberger" when "retro" when "exotic" when "formula4"
        perform call-coefficients
    when "lorentz" when "drude_lorentz" when "brendel_bormann"
        perform call-oscillators
    when "interpolate_nk"
        perform call-table
    when "evaluate"
        perform call-evaluate
    when "refractive_index"
        perform call-refractive-index
    when other
        move -1 to nout
    end-evaluate.

*> Scalars BY VALUE, one real result. A float travels as the low four bytes of a
*> COMP-2 (the overlay FDE over FLV), because CALL widens a COMP-1 to double.
call-scalars.
    move 1 to nout
    if single-flag = "Y"
        evaluate na
        when 1 call fp using by value fde(1) by reference out-f(1) by value nullp returning st
        when 2 call fp using by value fde(1) fde(2) by reference out-f(1) by value nullp returning st
        when 3 call fp using by value fde(1) fde(2) fde(3) by reference out-f(1) by value nullp returning st
        when other move -1 to nout
        end-evaluate
        move out-f(1) to got(1)
    else
        evaluate na
        when 1 call fp using by value a(1) by reference out-d(1) by value nullp returning st
        when 2 call fp using by value a(1) a(2) by reference out-d(1) by value nullp returning st
        when 3 call fp using by value a(1) a(2) a(3) by reference out-d(1) by value nullp returning st
        when 4 call fp using by value a(1) a(2) a(3) a(4) by reference out-d(1) by value nullp returning st
        when other move -1 to nout
        end-evaluate
        move out-d(1) to got(1)
    end-if.

call-scalars-complex.
    move 2 to nout
    if single-flag = "Y"
        if na = 2
            call fp using by value fde(1) fde(2) by reference rm-complex-f32 by value nullp returning st
            move rm-re-f32 to got(1)
            move rm-im-f32 to got(2)
        else
            move -1 to nout
        end-if
    else
        evaluate na
        when 2 call fp using by value a(1) a(2) by reference rm-complex by value nullp returning st
        when 4 call fp using by value a(1) a(2) a(3) a(4) by reference rm-complex by value nullp returning st
        when other move -1 to nout
        end-evaluate
        move rm-re to got(1)
        move rm-im to got(2)
    end-if.

*> A struct of two doubles by value travels in two floating registers, as two
*> doubles by value; a struct of two floats travels in one register.
call-nk-from-eps.
    move 2 to nout
    if single-flag = "Y"
        move fa(1) to pk-re
        move fa(2) to pk-im
        call fp using by value pkd by reference rm-complex-f32 by value nullp returning st
        move rm-re-f32 to got(1)
        move rm-im-f32 to got(2)
    else
        call fp using by value a(1) a(2) by reference rm-complex by value nullp returning st
        move rm-re to got(1)
        move rm-im to got(2)
    end-if.

call-pairs.
    move 1 to nout
    compute len-u = (na - 2) / 2
    if single-flag = "Y"
        call fp using by value fde(1) fde(2) by reference fa(3) by value len-u
            by reference out-f(1) by value nullp returning st
        move out-f(1) to got(1)
    else
        call fp using by value a(1) a(2) by reference a(3) by value len-u
            by reference out-d(1) by value nullp returning st
        move out-d(1) to got(1)
    end-if.

call-pairs-derivatives.
    move 3 to nout
    compute len-u = (na - 2) / 2
    if single-flag = "Y"
        move -1 to nout
    else
        call fp using by value a(1) a(2) by reference a(3) by value len-u
            by reference out-d(1) by value nullp returning st
        move out-d(1) to got(1)
        move out-d(2) to got(2)
        move out-d(3) to got(3)
    end-if.

call-coefficients.
    move 1 to nout
    if single-flag = "Y"
        call fp using by value fde(1) by reference fa(2) out-f(1) by value nullp returning st
        move out-f(1) to got(1)
    else
        call fp using by value a(1) by reference a(2) out-d(1) by value nullp returning st
        move out-d(1) to got(1)
    end-if.

call-oscillators.
    move 2 to nout
*> The C call takes a count of whole oscillators: a row with a cut-short oscillator
*> (the fixture says InvalidInput:oscillators) has no count and is not replayed.
    if function trim(f-fn) = "lorentz"
        compute tail-n = function mod(na - 2, 3)
    else
        if function trim(f-fn) = "drude_lorentz"
            compute tail-n = function mod(na - 4, 3)
        else
            compute tail-n = function mod(na - 4, 4)
        end-if
    end-if
    if single-flag = "Y" or tail-n not = 0
        move -1 to nout
    else
        if function trim(f-fn) = "lorentz"
            compute len-u = (na - 2) / 3
            call fp using by value a(1) a(2) by reference a(3) by value len-u
                by reference rm-complex by value nullp returning st
        else
            if function trim(f-fn) = "drude_lorentz"
                compute len-u = (na - 4) / 3
            else
                compute len-u = (na - 4) / 4
            end-if
            call fp using by value a(1) a(2) a(3) a(4) by reference a(5) by value len-u
                by reference rm-complex by value nullp returning st
        end-if
        move rm-re to got(1)
        move rm-im to got(2)
    end-if.

call-table.
    move 2 to nout
    compute len-u = (na - 1) / 3
    if single-flag = "Y"
        move -1 to nout
    else
        call fp using by value a(1) by reference a(2) by value len-u
            by reference rm-complex by value nullp returning st
        move rm-re to got(1)
        move rm-im to got(2)
    end-if.

*> evaluate(formula, coefficients, count, lambda, out): the row has formula, lambda, then coefficients
call-evaluate.
    move 1 to nout
    compute fmt-u = a(1)
    compute len-u = na - 2
    if single-flag = "Y"
        move -1 to nout
    else
        call fp using by value fmt-u by reference a(3) by value len-u a(2)
            by reference out-d(1) by value nullp returning st
        move out-d(1) to got(1)
    end-if.

call-refractive-index.
    move 1 to nout
    compute idx-u = a(1)
    if single-flag = "Y"
        move -1 to nout
    else
        call "rm_materialsoptical_material" using by value idx-u by reference rm-optional-material
            by value nullp returning st
        if st = 0 and rm-mat-present = 1
            call fp using by reference rm-optional-material by value a(2) by reference out-d(1)
                by value nullp returning st
            move out-d(1) to got(1)
        end-if
    end-if.

check-row.
    move "Y" to ok-row
    if nout = 0
        exit paragraph
    end-if
    compute kind = function mod(st, 256)
    if function trim(f-err) not = "-"
        add 1 to rejects
        if f-err(1:7) = "NoValue"
            move 2 to want-kind
        else
            move 1 to want-kind
        end-if
        if kind not = want-kind
            move "N" to ok-row
        end-if
    else
        add 1 to calls
        if st not = 0 or nexp not = nout
            move "N" to ok-row
        else
            if single-flag = "Y"
                move 0.0001 to rel
            else
                move 0.000000001 to rel
            end-if
            perform varying i from 1 by 1 until i > nout
                compute diff = function abs(got(i) - expv(i))
                compute tol = rel * scv(i) + 1.0E-300
                if diff > tol
                    move "N" to ok-row
                end-if
            end-perform
        end-if
    end-if
    if ok-row = "N"
        add 1 to fails
        display "FAIL " function trim(f-fn) " status=" st " got=" got(1) " want=" expv(1) " " single-flag " " function trim(f-args)(1:120)
    end-if.
