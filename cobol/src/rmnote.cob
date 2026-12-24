      * RMNOTE: the note field of one output. CALL 'RMNOTE' USING note-code RM-U-NOTE.
      * RMUSTAT: the name of the reason of a status. CALL 'RMUSTAT' USING status name-field.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RMNOTE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TEXT-PTR USAGE POINTER.
       01 KIND-N BINARY-LONG.
       01 INPUT-N BINARY-LONG.
       01 INPUT-Z PIC Z(4)9.
       01 STAT-KIND BINARY-LONG.
       01 HEAD-TEXT PIC X(40).
       LINKAGE SECTION.
       01 NOTE-CODE BINARY-LONG.
       01 C-TEXT PIC X(96).
       01 RM-U-NOTE.
           05 RM-U-NOTE-KIND         PIC X(12).
           05 RM-U-NOTE-INPUT        BINARY-LONG.
           05 RM-U-NOTE-TEXT         PIC X(96).
       01 STATUS-CODE BINARY-LONG.
       01 STATUS-NAME PIC X(16).
       PROCEDURE DIVISION USING NOTE-CODE RM-U-NOTE.
       MAIN.
           MOVE FUNCTION MOD(NOTE-CODE, 256) TO KIND-N
           COMPUTE INPUT-N = NOTE-CODE / 256
           MOVE SPACES TO RM-U-NOTE-KIND RM-U-NOTE-TEXT
           MOVE 0 TO RM-U-NOTE-INPUT
           EVALUATE KIND-N
           WHEN 0
               MOVE 'none' TO RM-U-NOTE-KIND
           WHEN 1
               MOVE 'near_limit' TO RM-U-NOTE-KIND
           WHEN 2
               MOVE 'unavailable' TO RM-U-NOTE-KIND
           WHEN OTHER
               MOVE 'unknown' TO RM-U-NOTE-KIND
           END-EVALUATE
           IF KIND-N NOT = 0
               MOVE INPUT-N TO RM-U-NOTE-INPUT
               MOVE INPUT-N TO INPUT-Z
               STRING FUNCTION TRIM(RM-U-NOTE-KIND) ' input '
                   FUNCTION TRIM(INPUT-Z)
                   DELIMITED BY SIZE INTO HEAD-TEXT
               CALL 'rm_thinfilm_uncertain_note_text' USING
                   BY VALUE NOTE-CODE RETURNING TEXT-PTR
               SET ADDRESS OF C-TEXT TO TEXT-PTR
               STRING FUNCTION TRIM(HEAD-TEXT) ': ' C-TEXT
                   DELIMITED BY X'00' INTO RM-U-NOTE-TEXT
           ELSE
               MOVE 'ok' TO RM-U-NOTE-TEXT
           END-IF
           GOBACK.
       END PROGRAM RMNOTE.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. RMUSTAT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STAT-KIND BINARY-LONG.
       LINKAGE SECTION.
       01 STATUS-CODE BINARY-LONG.
       01 STATUS-NAME PIC X(16).
       PROCEDURE DIVISION USING STATUS-CODE STATUS-NAME.
       MAIN.
           MOVE FUNCTION MOD(STATUS-CODE, 256) TO STAT-KIND
           EVALUATE STAT-KIND
           WHEN 0 MOVE 'ok' TO STATUS-NAME
           WHEN 1 MOVE 'invalid_input' TO STATUS-NAME
           WHEN 2 MOVE 'no_value' TO STATUS-NAME
           WHEN 3 MOVE 'null_pointer' TO STATUS-NAME
           WHEN 4 MOVE 'panic' TO STATUS-NAME
           WHEN 5 MOVE 'unknown_error' TO STATUS-NAME
           WHEN 6 MOVE 'bad_std_dev' TO STATUS-NAME
           WHEN 7 MOVE 'bad_correlation' TO STATUS-NAME
           WHEN 8 MOVE 'unavailable' TO STATUS-NAME
           WHEN OTHER MOVE 'unknown' TO STATUS-NAME
           END-EVALUATE
           GOBACK.
       END PROGRAM RMUSTAT.
