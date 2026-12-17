      * Status codes and detail flags of ricemath_materialsoptical.h.
      * A status is kind + 256 * (position + 1), or the kind alone.
      * Use RM-ERROR-KIND (status / 256 remainder) with FUNCTION MOD.
       78 RM-OK                  VALUE 0.
       78 RM-INVALID-INPUT       VALUE 1.
       78 RM-NO-VALUE            VALUE 2.
       78 RM-NULL-POINTER        VALUE 3.
       78 RM-PANIC               VALUE 4.
       78 RM-UNKNOWN-ERROR       VALUE 5.
       78 RM-DETAIL-EXPECTED     VALUE 1.
       78 RM-DETAIL-FOUND        VALUE 2.
       78 RM-DETAIL-INDEX        VALUE 4.
       78 RM-DETAIL-EXPECTED-VAL VALUE 8.
       78 RM-DETAIL-FOUND-VAL    VALUE 16.
