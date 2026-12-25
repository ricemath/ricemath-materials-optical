*> Measured inputs from COBOL: each -U entry calls a C _propagate function with arrays by
*> reference. Run from the repository root; cobol/gate.sh builds and runs it.
identification division.
program-id. uncertain-example.
data division.
working-storage section.
copy "ricematherr.cpy".
copy "ricemathrec.cpy".
copy "ricemathunc.cpy".
01 shown pic -9.9999999999.
01 idx binary-double unsigned.
01 nullp usage pointer.
procedure division.
main.
*> Absorption coefficient of k = 0.01 +- 0.001 at 0.8 um +- 0.02 um, correlation 0.5.
    move RM-ABSORPTION-COEFFICIENT-U to RM-U-SYM
    move RM-ABSORPTION-COEFFICIENT-N to RM-U-N
    move RM-ABSORPTION-COEFFICIENT-K to RM-U-K
    move 0.01 to RM-U-VALUE(1)
    move 0.001 to RM-U-STD-DEV(1)
    move 0.8 to RM-U-VALUE(2)
    move 0.02 to RM-U-STD-DEV(2)
    move 1.0 to RM-U-CORR(1)
    move 0.5 to RM-U-CORR(2)
    move 0.5 to RM-U-CORR(3)
    move 1.0 to RM-U-CORR(4)
    move "Y" to RM-U-USE-CORR
    perform RM-CALL-U
    move RM-U-OUT-VALUE(1) to shown
    display "status=" RM-U-STATUS " note=" RM-U-OUT-NOTE(1)
    if RM-U-STATUS not = 0 or RM-U-OUT-NOTE(1) not = 0 or RM-U-OUT-STD-DEV(1) <= 0
        display "absorption failed"
        move 1 to return-code
        stop run
    end-if
    move RM-U-OUT-NOTE(1) to RM-U-NOTE-IN
    perform RM-NOTE-TEXT
    display "absorption note: " function trim(RM-U-NOTE-TEXT)
*> Refractive index of the first material 0.001 um above its range limit: near_limit.
    set nullp to null
    move 0 to idx
    call "rm_materialsoptical_material" using by value idx by reference RM-OPTIONAL-MATERIAL
 by value nullp returning RM-U-STATUS
    compute RM-U-VALUE(1) = RM-MAT-RANGE-UM(1) + 0.001
    move 0.01 to RM-U-STD-DEV(1)
    move "N" to RM-U-USE-CORR
    move RM-REFRACTIVE-INDEX-U to RM-U-SYM
    perform RM-CALL-U
    move RM-U-OUT-NOTE(1) to RM-U-NOTE-IN
    perform RM-NOTE-TEXT
    display "refractive_index status=" RM-U-STATUS
    display "refractive_index note: " function trim(RM-U-NOTE-TEXT)
    if RM-U-STATUS not = 0 or function mod(RM-U-OUT-NOTE(1), 256) not = RM-NOTE-NEAR-LIMIT
        display "limit warning missing"
        move 1 to return-code
    end-if
    stop run.

copy "ricemathuncp.cpy".
