      * Data of one uncertain call (the -U entries of RMTHIN-UNCERTAIN). Fill RM-U-ENTRY by
      * MOVE <NAME>-U TO RM-U-ENTRY, then the inputs, then CALL 'RMUCALL' USING RM-U-CALL
      * RM-U-STATUS DETAIL. Input I is RM-U-VALUE(I) and RM-U-STD-DEV(I), in the order of the
      * plain function; a complex number or a layer is its real parts in a row. Set RM-U-STD-DEV
      * to 0 for an exact input. RM-U-USE-CORR 1 makes the call read RM-U-CORR (row-major).
      * After status 0 read RM-U-OUT-NOTE(K); CALL 'RMNOTE' USING RM-U-OUT-NOTE(K) RM-U-NOTE
      * gives RM-U-NOTE-KIND (none, near_limit or unavailable) and RM-U-NOTE-INPUT.
       01 RM-U-CALL.
           05 RM-U-ENTRY.
               10 RM-U-NAME          PIC X(64).
               10 RM-U-N-IN          BINARY-LONG.
               10 RM-U-N-OUT         BINARY-LONG.
               10 RM-U-LEAD-KIND     BINARY-LONG.
           05 RM-U-LEAD              COMP-2.
           05 RM-U-USE-CORR          BINARY-LONG.
           05 RM-U-VALUE             COMP-2 OCCURS 16.
           05 RM-U-STD-DEV           COMP-2 OCCURS 16.
           05 RM-U-CORR              COMP-2 OCCURS 256.
           05 RM-U-OUT-VALUE         COMP-2 OCCURS 4.
           05 RM-U-OUT-STD-DEV       COMP-2 OCCURS 4.
           05 RM-U-OUT-NOTE          BINARY-LONG OCCURS 4.
           05 RM-U-GRADIENT          COMP-2 OCCURS 64.
       01 RM-U-STATUS                BINARY-LONG.
       01 RM-U-NOTE.
           05 RM-U-NOTE-KIND         PIC X(12).
           05 RM-U-NOTE-INPUT        BINARY-LONG.
           05 RM-U-NOTE-TEXT         PIC X(96).
