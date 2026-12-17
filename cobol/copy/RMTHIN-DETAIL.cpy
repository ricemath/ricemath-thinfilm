      * rm_thinfilm_error_detail: 208 bytes. Pass it BY REFERENCE as
      * the last argument, or pass a null pointer BY VALUE.
       01 DETAIL.
           05 DETAIL-CODE            BINARY-LONG.
           05 DETAIL-SET             BINARY-LONG UNSIGNED.
           05 DETAIL-EXPECTED        BINARY-DOUBLE UNSIGNED.
           05 DETAIL-FOUND           BINARY-DOUBLE UNSIGNED.
           05 DETAIL-INDEX           BINARY-DOUBLE UNSIGNED.
           05 DETAIL-EXPECTED-VALUE  COMP-2.
           05 DETAIL-FOUND-VALUE     COMP-2.
           05 DETAIL-FIELD           PIC X(32).
           05 DETAIL-REASON          PIC X(128).
