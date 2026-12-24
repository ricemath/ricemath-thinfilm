      * RMUCALL: calls the _propagate function that RM-U-NAME names. It changes no plain call.
      * RMNOTE and RMUSTAT (rmnote.cob) turn a note code and a status into text.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RMUCALL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LEAD-I BINARY-LONG.
       01 LEAD-U BINARY-LONG UNSIGNED.
       01 NP USAGE POINTER VALUE NULL.
       LINKAGE SECTION.
       COPY RMTHIN-UCALL.
       COPY RMTHIN-DETAIL.
       PROCEDURE DIVISION USING RM-U-CALL RM-U-STATUS DETAIL.
       MAIN.
           MOVE RM-U-LEAD TO LEAD-I
           MOVE RM-U-LEAD TO LEAD-U
           IF RM-U-USE-CORR = 0
               EVALUATE RM-U-LEAD-KIND
               WHEN 0
                   CALL RM-U-NAME USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                       BY VALUE NP
                       BY REFERENCE RM-U-OUT-VALUE(1)
                           RM-U-OUT-STD-DEV(1)
                           RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                       RETURNING RM-U-STATUS
               WHEN 1
                   CALL RM-U-NAME USING
                       BY VALUE LEAD-I
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                       BY VALUE NP
                       BY REFERENCE RM-U-OUT-VALUE(1)
                           RM-U-OUT-STD-DEV(1)
                           RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                       RETURNING RM-U-STATUS
               WHEN 2
                   CALL RM-U-NAME USING
                       BY VALUE LEAD-U
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                       BY VALUE NP
                       BY REFERENCE RM-U-OUT-VALUE(1)
                           RM-U-OUT-STD-DEV(1)
                           RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                       RETURNING RM-U-STATUS
               WHEN OTHER
                   CALL RM-U-NAME USING
                       BY VALUE RM-U-LEAD
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                       BY VALUE NP
                       BY REFERENCE RM-U-OUT-VALUE(1)
                           RM-U-OUT-STD-DEV(1)
                           RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                       RETURNING RM-U-STATUS
               END-EVALUATE
           ELSE
               EVALUATE RM-U-LEAD-KIND
               WHEN 0
                   CALL RM-U-NAME USING
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                           RM-U-CORR(1)
                           RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                           RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                       RETURNING RM-U-STATUS
               WHEN 1
                   CALL RM-U-NAME USING
                       BY VALUE LEAD-I
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                           RM-U-CORR(1)
                           RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                           RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                       RETURNING RM-U-STATUS
               WHEN 2
                   CALL RM-U-NAME USING
                       BY VALUE LEAD-U
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                           RM-U-CORR(1)
                           RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                           RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                       RETURNING RM-U-STATUS
               WHEN OTHER
                   CALL RM-U-NAME USING
                       BY VALUE RM-U-LEAD
                       BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                           RM-U-CORR(1)
                           RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                           RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                       RETURNING RM-U-STATUS
               END-EVALUATE
           END-IF
           GOBACK.
       END PROGRAM RMUCALL.
