      * Status kinds, polarizations and limits of ricemath_thinfilm.h.
      * A status is 0, or kind + 256 * (argument position + 1), or kind.
       01 RM-THINFILM-CONSTANTS.
           05 RM-OK                  BINARY-LONG VALUE 0.
           05 RM-INVALID-INPUT       BINARY-LONG VALUE 1.
           05 RM-NO-VALUE            BINARY-LONG VALUE 2.
           05 RM-NULL-POINTER        BINARY-LONG VALUE 3.
           05 RM-PANIC               BINARY-LONG VALUE 4.
           05 RM-UNKNOWN-ERROR       BINARY-LONG VALUE 5.
           05 RM-POLARIZATION-S      BINARY-LONG VALUE 0.
           05 RM-POLARIZATION-P      BINARY-LONG VALUE 1.
           05 RM-MAX-LAYERS          BINARY-LONG VALUE 64.
           05 RM-DETAIL-EXPECTED     BINARY-LONG VALUE 1.
           05 RM-DETAIL-FOUND        BINARY-LONG VALUE 2.
           05 RM-DETAIL-INDEX        BINARY-LONG VALUE 4.
           05 RM-DETAIL-EXPECTED-VAL BINARY-LONG VALUE 8.
           05 RM-DETAIL-FOUND-VAL    BINARY-LONG VALUE 16.
