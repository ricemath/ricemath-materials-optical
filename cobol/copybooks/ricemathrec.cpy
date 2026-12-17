      * Structs of ricemath_materialsoptical.h (64-bit, no padding added
      * by COBOL, so the FILLER items below are the C padding).
      * RM-DETAIL: RmMaterialsopticalErrorDetail, 208 bytes.
       01 RM-DETAIL.
           05 RM-DETAIL-CODE        BINARY-LONG.
           05 RM-DETAIL-SET         BINARY-LONG UNSIGNED.
           05 RM-DETAIL-EXPECTED-N  BINARY-DOUBLE UNSIGNED.
           05 RM-DETAIL-FOUND-N     BINARY-DOUBLE UNSIGNED.
           05 RM-DETAIL-INDEX-N     BINARY-DOUBLE UNSIGNED.
           05 RM-DETAIL-EXPECTED-V  COMP-2.
           05 RM-DETAIL-FOUND-V     COMP-2.
           05 RM-DETAIL-FIELD       PIC X(32).
           05 RM-DETAIL-REASON      PIC X(128).
      * RM-COMPLEX: RmMaterialsopticalComplex (two double).
       01 RM-COMPLEX.
           05 RM-RE                 COMP-2.
           05 RM-IM                 COMP-2.
      * RM-COMPLEX-F32: RmMaterialsopticalComplex_f32 (two float).
       01 RM-COMPLEX-F32.
           05 RM-RE-F32             COMP-1.
           05 RM-IM-F32             COMP-1.
      * RM-FORMULA-ENTRY: RmMaterialsopticalFormulaEntry, 192 bytes.
       01 RM-FORMULA-ENTRY.
           05 RM-FE-FORMULA         BINARY-CHAR UNSIGNED.
           05 FILLER                PIC X(7).
           05 RM-FE-RANGE-UM        COMP-2 OCCURS 2.
           05 RM-FE-COEFFICIENTS    COMP-2 OCCURS 17.
           05 RM-FE-COUNT           BINARY-DOUBLE UNSIGNED.
           05 RM-FE-REFERENCES      USAGE POINTER.
           05 RM-FE-REFERENCES-LEN  BINARY-DOUBLE UNSIGNED.
      * RM-OPTIONAL-MATERIAL: RmMaterialsopticalOptionalMaterial, 80
      * bytes. The first 72 bytes are RmMaterialsopticalMaterial: pass
      * RM-OPTIONAL-MATERIAL itself for a "const Material *" argument.
       01 RM-OPTIONAL-MATERIAL.
           05 RM-MAT-NAME           USAGE POINTER.
           05 RM-MAT-NAME-LEN       BINARY-DOUBLE UNSIGNED.
           05 RM-MAT-FORMULA        BINARY-CHAR UNSIGNED.
           05 FILLER                PIC X(7).
           05 RM-MAT-COEFFICIENTS   USAGE POINTER.
           05 RM-MAT-COEFFICIENTS-LEN BINARY-DOUBLE UNSIGNED.
           05 RM-MAT-RANGE-UM       COMP-2 OCCURS 2.
           05 RM-MAT-REFERENCES     USAGE POINTER.
           05 RM-MAT-REFERENCES-LEN BINARY-DOUBLE UNSIGNED.
           05 RM-MAT-PRESENT        BINARY-LONG.
           05 FILLER                PIC X(4).
