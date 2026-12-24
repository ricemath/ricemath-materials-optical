*> Given the reference rows of tests/data/ and tests/fixtures/exact.tsv, when each function that
*> replay.cob does not cover is called through its C name (derivatives, optical units, Tauc-Lorentz,
*> Kramers-Kronig, parse_formula, parse_tabulated, find), then the status kind and the values agree
*> with the row at the bound k * (eps * scale + tiny) of the row. Run from the repository root.
identification division.
program-id. calls.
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
01 sym pic x(96).
01 f-fn pic x(64).
01 f-args pic x(12000).
01 f-err pic x(64).
01 f-o pic x(2048).
01 f-sc pic x(2048).
01 f-k pic x(32).
01 txt pic x(12000).
01 tok pic x(64).
01 ptr binary-long.
01 tlen binary-long.
01 n binary-long.
01 i binary-long.
01 na binary-long.
01 nexp binary-long.
01 nsc binary-long.
01 nout binary-long.
01 w comp-2 occurs 64.
01 a comp-2 occurs 64.
01 expv comp-2 occurs 8.
01 scv comp-2 occurs 8.
01 got comp-2 occurs 3.
01 out-d comp-2 occurs 3.
01 st binary-long.
01 kind binary-long.
01 want-kind binary-long.
01 len-u binary-double unsigned.
01 nullp usage pointer.
01 diff comp-2.
01 tol comp-2.
01 kf comp-2.
01 ok-row pic x.
01 rows binary-long value 0.
01 calls binary-long value 0.
01 rejects binary-long value 0.
01 fails binary-long value 0.
01 tbuf pic x(16384).
01 tpos binary-long.
01 tn binary-long.
01 v1 pic x(32).
01 v2 pic x(32).
01 v3 pic x(16384).
01 cap-x pic x(16).
01 cap binary-double unsigned.
01 written binary-double unsigned.
01 want-n binary-double unsigned.
01 want-f binary-double unsigned.
01 tab comp-2 occurs 192.
01 dec-abs pic s9(8)v9(30).
01 bx binary-double unsigned.
01 rx redefines bx comp-2.
01 bq binary-double unsigned.
01 ry redefines bq comp-2.
01 n-exp binary-long.
01 dlo pic s9(8)v9(30).
01 dhi pic s9(8)v9(30).
01 nan-bits binary-double unsigned value 9221120237041090560.
01 nan-val redefines nan-bits comp-2.
01 inf-bits binary-double unsigned value 9218868437227405312.
01 inf-val redefines inf-bits comp-2.
01 ninf-bits binary-double unsigned value 18442240474082181120.
01 ninf-val redefines ninf-bits comp-2.
01 nm-buf pic x(256) based.
01 nm-copy pic x(256).
01 nm-len binary-double unsigned.
01 save-formula binary-char unsigned.
01 save-len binary-double unsigned.
procedure division.
main.
    set nullp to null
    move "tests/data/cauchy_derivatives.tsv" to ws-path
    perform process-file
    move "tests/data/polynomial_derivatives.tsv" to ws-path
    perform process-file
    move "tests/data/forms_derivatives.tsv" to ws-path
    perform process-file
    move "tests/data/optical_units.tsv" to ws-path
    perform process-file
    move "tests/data/tauc_lorentz.tsv" to ws-path
    perform process-file
    move "tests/data/kk_table.tsv" to ws-path
    perform process-file
    move "tests/fixtures/exact.tsv" to ws-path
    perform process-file
    perform find-all
    display "cobol calls: rows=" rows " calls=" calls " rejects=" rejects " failures=" fails
    if fails > 0 or calls < 100 or rejects < 20
        display "calls failed"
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
                if rec(1:1) not = "#" and rec(1:8) not = "function" and rec not = spaces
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
    move spaces to f-fn f-args f-err f-o f-sc f-k
    unstring rec delimited by x"09" into f-fn f-args f-err f-o f-sc f-k
    if f-fn(1:5) not = "parse" and f-fn(1:5) not = "mater" and f-fn(1:4) not = "find"
        add 1 to rows
        move spaces to sym
        string "rm_materialsoptical_" function trim(f-fn) delimited by size into sym
        move -1 to st
        move 0 to nout
        move f-args to txt
        perform parse-list
        move n to na
        perform varying i from 1 by 1 until i > na
            move w(i) to a(i)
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
        perform dispatch
        perform check-row
    else
        if f-fn(1:5) = "parse"
            perform call-text
        end-if
    end-if.

dispatch.
    evaluate function trim(f-fn)
    when "wavenumber_per_cm"
        move 1 to nout
        call "rm_materialsoptical_wavenumber_per_cm" using by value a(1) by reference out-d(1) by value nullp returning st
    when "wavelength_from_wavenumber_um"
        move 1 to nout
        call "rm_materialsoptical_wavelength_from_wavenumber_um" using by value a(1) by reference out-d(1) by value nullp returning st
    when "frequency_thz"
        move 1 to nout
        call "rm_materialsoptical_frequency_thz" using by value a(1) by reference out-d(1) by value nullp returning st
    when "wavelength_from_frequency_um"
        move 1 to nout
        call "rm_materialsoptical_wavelength_from_frequency_um" using by value a(1) by reference out-d(1) by value nullp returning st
    when "extinction_coefficient"
        move 1 to nout
        call "rm_materialsoptical_extinction_coefficient" using by value a(1) a(2) by reference out-d(1) by value nullp returning st
    when "cauchy_derivatives" when "gas_derivatives" when "polynomial_derivatives"
        compute len-u = (na - 2) / 2
        move 3 to nout
        evaluate function trim(f-fn)
        when "cauchy_derivatives"
            call "rm_materialsoptical_cauchy_derivatives" using by value a(1) a(2) by reference a(3) by value len-u by reference out-d(1) by value nullp returning st
        when "gas_derivatives"
            call "rm_materialsoptical_gas_derivatives" using by value a(1) a(2) by reference a(3) by value len-u by reference out-d(1) by value nullp returning st
        when "polynomial_derivatives"
            call "rm_materialsoptical_polynomial_derivatives" using by value a(1) a(2) by reference a(3) by value len-u by reference out-d(1) by value nullp returning st
        end-evaluate
    when "conrady_derivatives"
        move 3 to nout
        call "rm_materialsoptical_conrady_derivatives" using by value a(1) a(2) a(3) a(4) by reference out-d(1) by value nullp returning st
    when "herzberger_derivatives"
        move 3 to nout
        call "rm_materialsoptical_herzberger_derivatives" using by value a(1) by reference a(2) out-d(1) by value nullp returning st
    when "retro_derivatives"
        move 3 to nout
        call "rm_materialsoptical_retro_derivatives" using by value a(1) by reference a(2) out-d(1) by value nullp returning st
    when "exotic_derivatives"
        move 3 to nout
        call "rm_materialsoptical_exotic_derivatives" using by value a(1) by reference a(2) out-d(1) by value nullp returning st
    when "formula4_derivatives"
        move 3 to nout
        call "rm_materialsoptical_formula4_derivatives" using by value a(1) by reference a(2) out-d(1) by value nullp returning st
    when "tauc_lorentz"
        move 2 to nout
        call "rm_materialsoptical_tauc_lorentz" using by value a(1) a(2) a(3) a(4) a(5) a(6) by reference rm-complex by value nullp returning st
        move rm-re to out-d(1)
        move rm-im to out-d(2)
    when "kk_eps1"
        move 1 to nout
        compute len-u = (na - 2) / 2
        call "rm_materialsoptical_kk_eps1" using by value a(1) a(2) by reference a(3) by value len-u by reference out-d(1) by value nullp returning st
    when other
        move -1 to nout
    end-evaluate
    perform varying i from 1 by 1 until i > 3
        move out-d(i) to got(i)
    end-perform.

check-row.
    move "Y" to ok-row
    if nout = -1
        display "UNKNOWN FUNCTION " function trim(f-fn)
        move "N" to ok-row
    else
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
            compute kf = function numval-f(f-k)
            if st not = 0 or nexp not = nout
                move "N" to ok-row
            else
                perform varying i from 1 by 1 until i > nout
                    compute diff = function abs(got(i) - expv(i))
                    compute tol = kf * (2.220446049250313E-16 * scv(i) + 2.2250738585072014E-308)
                    if diff > tol
                        move "N" to ok-row
                    end-if
                end-perform
            end-if
        end-if
    end-if
    if ok-row = "N"
        add 1 to fails
        display "FAIL " function trim(f-fn) " status=" st " got=" got(1) " want=" expv(1) " args=" function trim(f-args)(1:100)
    end-if.

*> Text rows of exact.tsv: args = text, or cap,text for parse_tabulated. The text has
*> \\ \n \t \r escapes. The value is formula|count|... or count|... ; the first two fields are compared.
call-text.
    move spaces to v1 v2 v3
    unstring rec delimited by x"09" into f-fn f-args f-err v3
    move spaces to tbuf
    move 1 to tn
    move 1 to tpos
    move spaces to sym
    string "rm_materialsoptical_" function trim(f-fn) delimited by size into sym
    if f-fn(1:14) = "parse_tabulate"
        unstring f-args delimited by "," into cap-x with pointer tpos
        compute cap = function numval(cap-x)
    end-if
    compute tlen = function length(function trim(f-args trailing))
    perform until tpos > tlen
        if f-args(tpos:1) = "\"
            add 1 to tpos
            evaluate f-args(tpos:1)
            when "n" move x"0a" to tbuf(tn:1)
            when "t" move x"09" to tbuf(tn:1)
            when "r" move x"0d" to tbuf(tn:1)
            when other move f-args(tpos:1) to tbuf(tn:1)
            end-evaluate
        else
            move f-args(tpos:1) to tbuf(tn:1)
        end-if
        add 1 to tn
        add 1 to tpos
    end-perform
    subtract 1 from tn
    move tn to len-u
    move "Y" to ok-row
    add 1 to rows
    move 0 to written
    if f-fn(1:14) = "parse_tabulate"
        call "rm_materialsoptical_parse_tabulated" using by reference tbuf by value len-u
            by reference tab(1) by value cap by reference written by value nullp returning st
    else
        call "rm_materialsoptical_parse_formula" using by reference tbuf by value len-u
            by reference rm-formula-entry by value nullp returning st
    end-if
    compute kind = function mod(st, 256)
    if function trim(f-err) not = "-"
        add 1 to rejects
        if kind not = 1
            move "N" to ok-row
        end-if
    else
        add 1 to calls
        unstring v3 delimited by "|" into v1 v2
        if st not = 0
            move "N" to ok-row
        else
            if f-fn(1:14) = "parse_tabulate"
                compute want-n = function numval(v1)
                if written not = want-n
                    move "N" to ok-row
                end-if
            else
                compute want-f = function numval(v1)
                compute want-n = function numval(v2)
                if rm-fe-formula not = want-f or rm-fe-count not = want-n
                    move "N" to ok-row
                end-if
            end-if
        end-if
    end-if
    if ok-row = "N"
        add 1 to fails
        display "FAIL " function trim(f-fn) " status=" st
    end-if.

*> find: every record of the library is found again by its own name, and an unknown name is absent.
find-all.
    move 0 to len-u
    perform until len-u > 12
        call "rm_materialsoptical_material" using by value len-u by reference rm-optional-material
            by value nullp returning st
        add 1 to rows
        if st = 0 and rm-mat-present = 1
            set address of nm-buf to rm-mat-name
            move rm-mat-name-len to nm-len
            move nm-buf(1:nm-len) to nm-copy
            move rm-mat-formula to save-formula
            move rm-mat-coefficients-len to save-len
            call "rm_materialsoptical_find" using by reference nm-copy by value nm-len
                by reference rm-optional-material by value nullp returning st
            add 1 to calls
            if st not = 0 or rm-mat-present not = 1 or rm-mat-formula not = save-formula
                or rm-mat-coefficients-len not = save-len
                add 1 to fails
                display "FAIL find " nm-copy(1:nm-len)
            end-if
        end-if
        add 1 to len-u
    end-perform
    move "no such material name" to nm-copy
    move 21 to nm-len
    call "rm_materialsoptical_find" using by reference nm-copy by value nm-len
        by reference rm-optional-material by value nullp returning st
    add 1 to rejects
    if st = 0 and rm-mat-present = 1
        add 1 to fails
        display "FAIL find accepted an unknown name"
    end-if.
