*> Procedure paragraphs of the -U entries (copy into the procedure division, after
*> ricematherr.cpy, ricemathrec.cpy and ricemathunc.cpy are copied into working storage).

*> RM-CALL-U: call the C _propagate function named in RM-U-SYM. Arrays go by reference.
*> RM-U-USE-CORR = "Y" passes RM-U-CORR (row-major N x N, unit diagonal); otherwise the
*> inputs are independent. RM-U-USE-MATERIAL = "Y" passes RM-OPTIONAL-MATERIAL first.
*> RM-U-STATUS is the C status (0 is success); RM-DETAIL holds the error detail.
RM-CALL-U.
    set RM-U-NULL to null
    if RM-U-USE-MATERIAL = "Y"
        if RM-U-USE-CORR = "Y"
            call RM-U-SYM using by reference RM-OPTIONAL-MATERIAL RM-U-VALUE(1) RM-U-STD-DEV(1)
                RM-U-CORR(1) RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1) RM-U-OUT-NOTE(1)
                RM-U-OUT-GRAD(1) RM-DETAIL returning RM-U-STATUS
        else
            call RM-U-SYM using by reference RM-OPTIONAL-MATERIAL RM-U-VALUE(1) RM-U-STD-DEV(1)
                by value RM-U-NULL by reference RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-DETAIL returning RM-U-STATUS
        end-if
    else
        if RM-U-USE-CORR = "Y"
            call RM-U-SYM using by reference RM-U-VALUE(1) RM-U-STD-DEV(1)
                RM-U-CORR(1) RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1) RM-U-OUT-NOTE(1)
                RM-U-OUT-GRAD(1) RM-DETAIL returning RM-U-STATUS
        else
            call RM-U-SYM using by reference RM-U-VALUE(1) RM-U-STD-DEV(1)
                by value RM-U-NULL by reference RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-DETAIL returning RM-U-STATUS
        end-if
    end-if.

*> RM-NOTE-TEXT: the text of the note in RM-U-NOTE-IN, left in RM-U-NOTE-TEXT, with
*> " (input N)" added for a note that names an input.
RM-NOTE-TEXT.
    move spaces to RM-U-NOTE-TEXT
    call "rm_materials_optical_note_text" using by value RM-U-NOTE-IN returning RM-U-NOTE-PTR
    move 0 to RM-U-NOTE-POS
    perform until RM-U-NOTE-POS >= 100
        set address of RM-U-NOTE-C1 to RM-U-NOTE-PTR
        if RM-U-NOTE-C1 = x"00"
            exit perform
        end-if
        add 1 to RM-U-NOTE-POS
        move RM-U-NOTE-C1 to RM-U-NOTE-TEXT(RM-U-NOTE-POS:1)
        set RM-U-NOTE-PTR up by 1
    end-perform
    compute RM-U-NOTE-KIND = function mod(RM-U-NOTE-IN, 256)
    compute RM-U-NOTE-INPUT = RM-U-NOTE-IN / 256
    if RM-U-NOTE-IN > 255 and RM-U-NOTE-KIND > 0 and RM-U-NOTE-KIND < 3 and RM-U-NOTE-INPUT < 10
        move RM-U-NOTE-INPUT to RM-U-NOTE-DIGIT
        add 1 to RM-U-NOTE-POS
        string " (input " RM-U-NOTE-DIGIT ")" delimited by size
            into RM-U-NOTE-TEXT with pointer RM-U-NOTE-POS
        end-string
    end-if.
