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
01 comp binary-long.
01 tol comp-2.
01 want comp-2.
01 sigma comp-2.
01 base-len binary-long.
01 plain comp-2.
01 plain-bits redefines plain binary-double unsigned.
01 got-bits binary-double unsigned.
01 got-d redefines got-bits comp-2.
01 pst binary-long.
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

*> txt -> w(1..n)
parse-list.
    move 0 to n
    compute tlen = function length(function trim(txt trailing))
    move 1 to ptr
    perform until ptr > tlen
        move spaces to tok
        unstring txt(1:tlen) delimited by "," into tok with pointer ptr
        add 1 to n
        compute w(n) = function numval-f(tok)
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
    compute comp = function numval(f-comp)
    move f-grad to txt
    perform parse-list
    perform varying i from 1 by 1 until i > na
        move w(i) to grad(i)
    end-perform
    compute tol = function numval-f(f-tol)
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
    string "RM-" f-fn(1:base-len) delimited by size into RM-U-SYM
    perform name-to-entry
    if f-fn(1:base-len) = "refractive_index"
        compute midx = function numval(f-mat)
        call "rm_materialsoptical_material" using by value midx by reference RM-OPTIONAL-MATERIAL
            by value nullp returning RM-U-STATUS
    end-if
    perform RM-CALL-U
    add 1 to seen
    move f-fn to tok
    if RM-U-STATUS not = 0
        perform fail-check
        exit paragraph
    end-if
    move f-val to tok
    compute want = function numval-f(f-val)
    move RM-U-OUT-VALUE(comp + 1) to d1
    move "value " to tok(1:6)
    perform close-check
    compute want = function numval-f(f-sigma)
    move RM-U-OUT-STD-DEV(comp + 1) to d1
    move "std_dev" to tok(1:7)
    perform close-check
    perform varying i from 1 by 1 until i > na
        move grad(i) to want
        move RM-U-OUT-GRAD(comp * na + i) to d1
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

*> RM-U-SYM holds "RM-<name>"; turn it into the value of the -U constant.
name-to-entry.
    inspect RM-U-SYM converting "abcdefghijklmnopqrstuvwxyz_" to "ABCDEFGHIJKLMNOPQRSTUVWXYZ-"
    move function trim(RM-U-SYM) to tok
    move spaces to RM-U-SYM
    string function trim(tok) "-U" delimited by size into RM-U-SYM
    perform entry-name.

*> The constants are not data items: map the label to the symbol with the same evaluate
*> the library uses (a label that is not a -U entry leaves the symbol unchanged and fails).
entry-name.
    evaluate function trim(RM-U-SYM)
