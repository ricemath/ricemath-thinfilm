      * Tests of the COBOL uncertain calls (tools/cobol_uncertain.sh runs them).
      * 1. Each row of the case file (made from tests/data/uncertain_reference.tsv) goes through
      *    its -U call and is compared with value, std_dev and gradient of the row.
      * 2. The note field near a limit, the correlation matrix and the errors.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECKU.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO CASES-NAME
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 CASE-LINE PIC X(4000).
       WORKING-STORAGE SECTION.
       01 CASES-NAME PIC X(256).
       COPY RMTHIN-DETAIL.
       COPY RMTHIN-UCALL.
       COPY RMTHIN-UNCERTAIN.
       01 TOK-TABLE.
           05 TOK PIC X(80) OCCURS 80.
       01 PTR BINARY-LONG.
       01 NTOK BINARY-LONG.
       01 I BINARY-LONG.
       01 J BINARY-LONG.
       01 K BINARY-LONG.
       01 COMP-IX BINARY-LONG.
       01 NV BINARY-LONG.
       01 NS BINARY-LONG.
       01 NG BINARY-LONG.
       01 ROWS BINARY-LONG VALUE 0.
       01 FAILS BINARY-LONG VALUE 0.
       01 AT-END PIC X VALUE 'N'.
       01 RHO COMP-2.
       01 WANT-SD COMP-2.
       01 GOT COMP-2.
       01 WANT COMP-2.
       01 DIFF COMP-2.
       01 TOL COMP-2.
       01 OK-FLAG PIC X.
       01 BITS BINARY-DOUBLE UNSIGNED.
       01 BITS-D REDEFINES BITS COMP-2.
       01 STAT-NAME PIC X(16).
       01 WHAT PIC X(60).
       01 NOTE-CNT BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT CASES-NAME FROM COMMAND-LINE
           OPEN INPUT CASES
           PERFORM UNTIL AT-END = 'Y'
               READ CASES
                   AT END MOVE 'Y' TO AT-END
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE CASES
           PERFORM NEAR-LIMIT-TEST
           PERFORM CORRELATION-TEST
           PERFORM ERROR-TESTS
           DISPLAY 'cobol uncertain: ' ROWS ' table rows, '
               FAILS ' failures'
           IF FAILS NOT = 0 OR ROWS < 40
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       ONE-ROW.
           MOVE 1 TO PTR
           PERFORM VARYING NTOK FROM 1 BY 1 UNTIL PTR > 4000
               MOVE SPACES TO TOK(NTOK)
               UNSTRING CASE-LINE DELIMITED BY ALL SPACE
                   INTO TOK(NTOK) WITH POINTER PTR
               IF TOK(NTOK) = SPACES
                   EXIT PERFORM
               END-IF
           END-PERFORM
           MOVE SPACES TO RM-U-NAME
           STRING 'rm_thinfilm_' FUNCTION TRIM(TOK(1)) '_propagate'
               DELIMITED BY SIZE INTO RM-U-NAME
           MOVE FUNCTION NUMVAL(TOK(2)) TO COMP-IX
           MOVE FUNCTION NUMVAL(TOK(3)) TO RM-U-LEAD-KIND
           MOVE FUNCTION NUMVAL(TOK(4)) TO RM-U-LEAD
           MOVE FUNCTION NUMVAL(TOK(5)) TO RHO
           MOVE FUNCTION NUMVAL(TOK(6)) TO WANT-SD
           MOVE FUNCTION NUMVAL(TOK(7)) TO NV
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NV
               MOVE FUNCTION NUMVAL(TOK(7 + I)) TO RM-U-VALUE(I)
           END-PERFORM
           COMPUTE K = 8 + NV
           MOVE FUNCTION NUMVAL(TOK(K)) TO NS
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NS
               MOVE FUNCTION NUMVAL(TOK(K + I)) TO RM-U-STD-DEV(I)
           END-PERFORM
           COMPUTE K = K + NS + 1
           MOVE FUNCTION NUMVAL(TOK(K)) TO NG
           MOVE 0 TO RM-U-USE-CORR
           IF RHO NOT = 0
               MOVE 1 TO RM-U-USE-CORR
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NV
                   PERFORM VARYING J FROM 1 BY 1 UNTIL J > NV
                       IF I = J
                           MOVE 1 TO RM-U-CORR((I - 1) * NV + J)
                       ELSE
                           MOVE RHO TO RM-U-CORR((I - 1) * NV + J)
                       END-IF
                   END-PERFORM
               END-PERFORM
           END-IF
           CALL 'RMUCALL' USING RM-U-CALL RM-U-STATUS DETAIL
           ADD 1 TO ROWS
           IF RM-U-STATUS NOT = 0
               ADD 1 TO FAILS
               DISPLAY 'FAIL: ' TOK(1) ' status ' RM-U-STATUS
           ELSE
               MOVE RM-U-OUT-STD-DEV(COMP-IX + 1) TO GOT
               MOVE WANT-SD TO WANT
               PERFORM COMPARE
               IF OK-FLAG NOT = 'Y'
                   ADD 1 TO FAILS
                   DISPLAY 'FAIL: ' TOK(1) ' std_dev ' GOT ' ' WANT
               END-IF
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NG
                   MOVE RM-U-GRADIENT(COMP-IX * NV + I) TO GOT
                   MOVE FUNCTION NUMVAL(TOK(K + I)) TO WANT
                   PERFORM COMPARE
                   IF OK-FLAG NOT = 'Y'
                       ADD 1 TO FAILS
                       DISPLAY 'FAIL: ' TOK(1) ' gradient ' I ' '
                           GOT ' ' WANT
                   END-IF
               END-PERFORM
           END-IF.

       COMPARE.
           COMPUTE DIFF = FUNCTION ABS(GOT - WANT)
           COMPUTE TOL = 1.0E-9 * FUNCTION ABS(WANT) + 1.0E-12
           IF DIFF <= TOL
               MOVE 'Y' TO OK-FLAG
           ELSE
               MOVE 'N' TO OK-FLAG
           END-IF.

       CHECK-STATUS.
           IF WHAT(1:1) = SPACE
               CONTINUE
           END-IF.

       NEAR-LIMIT-TEST.
      * critical_angle: transmitted 1.499 is within 2 std_dev of the incident index 1.5.
           MOVE CRITICAL-ANGLE-U TO RM-U-ENTRY
           MOVE 0 TO RM-U-USE-CORR
           MOVE 1.5 TO RM-U-VALUE(1)
           MOVE 1.499 TO RM-U-VALUE(2)
           MOVE 0.001 TO RM-U-STD-DEV(1)
           MOVE 0.001 TO RM-U-STD-DEV(2)
           CALL 'RMUCALL' USING RM-U-CALL RM-U-STATUS DETAIL
           CALL 'RMNOTE' USING RM-U-OUT-NOTE(1) RM-U-NOTE
           IF RM-U-STATUS NOT = 0 OR RM-U-NOTE-KIND NOT = 'near_limit'
               OR RM-U-NOTE-INPUT = 0 OR RM-U-OUT-VALUE(1) = 0
               ADD 1 TO FAILS
               DISPLAY 'FAIL: near_limit ' RM-U-STATUS ' '
                   RM-U-NOTE-KIND
           ELSE
               DISPLAY RM-U-NOTE-TEXT
           END-IF.

       CORRELATION-TEST.
      * brewster_angle with std_dev 0 on both inputs: std_dev 0 and no note.
           MOVE BREWSTER-ANGLE-U TO RM-U-ENTRY
           MOVE 0 TO RM-U-USE-CORR
           MOVE 1.0 TO RM-U-VALUE(1)
           MOVE 1.5 TO RM-U-VALUE(2)
           MOVE 0 TO RM-U-STD-DEV(1) RM-U-STD-DEV(2)
           CALL 'RMUCALL' USING RM-U-CALL RM-U-STATUS DETAIL
           IF RM-U-STATUS NOT = 0 OR RM-U-OUT-STD-DEV(1) NOT = 0
               OR RM-U-OUT-NOTE(1) NOT = 0
               ADD 1 TO FAILS
               DISPLAY 'FAIL: exact inputs'
           END-IF.

       ERROR-TESTS.
           MOVE BREWSTER-ANGLE-U TO RM-U-ENTRY
           MOVE 0 TO RM-U-USE-CORR
           MOVE 1.0 TO RM-U-VALUE(1)
           MOVE 1.5 TO RM-U-VALUE(2)
           MOVE 0.001 TO RM-U-STD-DEV(1) RM-U-STD-DEV(2)
      * a nominal value outside its range
           MOVE -1.0 TO RM-U-VALUE(1)
           PERFORM CALL-AND-NAME
           IF STAT-NAME NOT = 'invalid_input'
               ADD 1 TO FAILS
               DISPLAY 'FAIL: nominal outside range ' STAT-NAME
           END-IF
           MOVE 1.0 TO RM-U-VALUE(1)
      * a std_dev that is negative, infinite or NaN
           MOVE -0.1 TO RM-U-STD-DEV(2)
           PERFORM BAD-STD
           MOVE 9218868437227405312 TO BITS
           MOVE BITS-D TO RM-U-STD-DEV(2)
           PERFORM BAD-STD
           MOVE 9221120237041090560 TO BITS
           MOVE BITS-D TO RM-U-STD-DEV(2)
           PERFORM BAD-STD.

       BAD-STD.
           PERFORM CALL-AND-NAME
           IF STAT-NAME NOT = 'bad_std_dev'
               OR DETAIL-FIELD(1:7) NOT = 'std_dev'
               ADD 1 TO FAILS
               DISPLAY 'FAIL: bad std_dev ' STAT-NAME ' ' DETAIL-FIELD
           END-IF.

       CALL-AND-NAME.
           MOVE SPACES TO DETAIL-FIELD
           CALL 'RMUCALL' USING RM-U-CALL RM-U-STATUS DETAIL
           CALL 'RMUSTAT' USING RM-U-STATUS STAT-NAME.
       END PROGRAM CHECKU.
