      * A plain call and an uncertain call of the same function, and the note field.
      * The plain call is the first one; the uncertain call needs only the -U entry.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BREWSTER-U.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMTHIN-DETAIL.
       COPY RMTHIN-UCALL.
       COPY RMTHIN-UNCERTAIN.
       01 INCIDENT COMP-2 VALUE 1.0.
       01 TRANSMITTED COMP-2 VALUE 1.5.
       01 ANGLE COMP-2.
       01 RC BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN.
      * Plain call: the angle in radians.
           CALL 'rm_thinfilm_brewster_angle' USING
               BY VALUE INCIDENT TRANSMITTED
               BY REFERENCE ANGLE DETAIL
               RETURNING RC
           DISPLAY 'plain: brewster_angle = ' ANGLE ' status ' RC
      * Uncertain call: one small change, the -U entry and a std_dev for each input.
           MOVE BREWSTER-ANGLE-U TO RM-U-ENTRY
           MOVE 0 TO RM-U-USE-CORR
           MOVE INCIDENT TO RM-U-VALUE(1)
           MOVE TRANSMITTED TO RM-U-VALUE(2)
           MOVE 0.001 TO RM-U-STD-DEV(1) RM-U-STD-DEV(2)
           CALL 'RMUCALL' USING RM-U-CALL RM-U-STATUS DETAIL
           CALL 'RMNOTE' USING RM-U-OUT-NOTE(1) RM-U-NOTE
           DISPLAY 'uncertain: brewster_angle = ' RM-U-OUT-VALUE(1)
               ' std_dev ' RM-U-OUT-STD-DEV(1) ' status ' RM-U-STATUS
           DISPLAY 'note: ' RM-U-NOTE-KIND
      * An input near its limit: the call succeeds and the note field says near_limit.
           MOVE CRITICAL-ANGLE-U TO RM-U-ENTRY
           MOVE 1.5 TO RM-U-VALUE(1)
           MOVE 1.499 TO RM-U-VALUE(2)
           CALL 'RMUCALL' USING RM-U-CALL RM-U-STATUS DETAIL
           CALL 'RMNOTE' USING RM-U-OUT-NOTE(1) RM-U-NOTE
           DISPLAY 'critical_angle status ' RM-U-STATUS
               ' std_dev ' RM-U-OUT-STD-DEV(1)
           DISPLAY 'note: ' RM-U-NOTE-TEXT
           STOP RUN.
       END PROGRAM BREWSTER-U.
