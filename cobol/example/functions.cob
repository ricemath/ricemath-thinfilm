      * One call from each group of functions, with the result written as text.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCTIONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMTHIN-DETAIL.
       COPY RMTHIN-CONSTANTS.
       COPY RMTHIN-STRUCTS.
       01 N-AIR           COMP-2 VALUE 1.0.
       01 N-GLASS         COMP-2 VALUE 1.5.
       01 ZERO-ANGLE      COMP-2 VALUE 0.0.
       01 ANGLE           COMP-2 VALUE 0.5235987755982988.
       01 WAVELENGTH      COMP-2 VALUE 550.0.
       01 TANGENTIAL      COMP-2 VALUE 0.0.
       01 HIGH            COMP-2 VALUE 2.3.
       01 LOW             COMP-2 VALUE 1.38.
       01 PAIRS           BINARY-LONG UNSIGNED VALUE 5.
       01 LAYER-COUNT     BINARY-DOUBLE UNSIGNED VALUE 1.
       01 SUBSTRATE.
           05 SUB-RE      COMP-2 VALUE 1.5.
           05 SUB-IM      COMP-2 VALUE 0.0.
       01 INCIDENT-INDEX.
           05 INC-RE      COMP-2 VALUE 1.0.
           05 INC-IM      COMP-2 VALUE 0.0.
       01 R-P.
           05 RP-RE       COMP-2 VALUE 0.2.
           05 RP-IM       COMP-2 VALUE 0.0.
       01 R-S.
           05 RS-RE       COMP-2 VALUE 0.4.
           05 RS-IM       COMP-2 VALUE 0.0.
       01 SPECTRUM        COMP-2 VALUE 1.0.
       01 X-WEIGHT        COMP-2 VALUE 2.0.
       01 Y-WEIGHT        COMP-2 VALUE 4.0.
       01 Z-WEIGHT        COMP-2 VALUE 1.0.
       01 SAMPLE-COUNT    BINARY-DOUBLE UNSIGNED VALUE 1.
       01 XYZ.
           05 XYZ-VALUE   COMP-2 OCCURS 3.
       01 WHITE.
           05 WHITE-VALUE COMP-2 OCCURS 3.
       01 PAIR-OUT.
           05 PAIR-VALUE  COMP-2 OCCURS 2.
       01 TRIPLE-OUT.
           05 TRIPLE-VALUE COMP-2 OCCURS 3.
       01 RESULT          COMP-2.
       01 SHOW            PIC -9(3).9(6).
       01 SHOW-2          PIC -9(3).9(6).
       01 SHOW-3          PIC -9(3).9(6).
       01 RC              BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN.
      * Angles: the critical angle of glass to air.
           CALL 'rm_thinfilm_critical_angle' USING
               BY VALUE N-GLASS N-AIR
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'critical_angle ' SHOW ' status ' RC
      * One boundary: P reflectance, air to glass, at 30 degrees.
           MOVE 0.5 TO TANGENTIAL
           CALL 'rm_thinfilm_interface_reflectance' USING
               BY VALUE RM-POLARIZATION-P
               BY REFERENCE INCIDENT-INDEX SUBSTRATE
               BY VALUE TANGENTIAL
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'interface_reflectance ' SHOW ' status ' RC
      * One film: a quarter-wave layer of index 1.38 on glass.
           MOVE 1.38 TO RM-LAYER-INDEX-RE(1)
           MOVE 0.0 TO RM-LAYER-INDEX-IM(1)
           MOVE 99.637 TO RM-LAYER-THICKNESS(1)
           CALL 'rm_thinfilm_film_reflectance' USING
               BY VALUE RM-POLARIZATION-S N-AIR
               BY REFERENCE RM-LAYER(1) SUBSTRATE
               BY VALUE WAVELENGTH ZERO-ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'film_reflectance ' SHOW ' status ' RC
      * Many layers: the same layer as a stack of one.
           CALL 'rm_thinfilm_stack_reflectance' USING
               BY VALUE RM-POLARIZATION-S N-AIR
               BY REFERENCE RM-LAYER-TABLE
               BY VALUE LAYER-COUNT
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ZERO-ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'stack_reflectance ' SHOW ' status ' RC
      * A thick plate: the slab of the same layer.
           MOVE 1000000.0 TO RM-LAYER-THICKNESS(1)
           CALL 'rm_thinfilm_slab_reflectance' USING
               BY VALUE RM-POLARIZATION-S N-AIR
               BY REFERENCE RM-LAYER(1)
               BY VALUE N-AIR WAVELENGTH ZERO-ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'slab_reflectance ' SHOW ' status ' RC
      * Design: the quarter-wave thickness and a mirror of 5 pairs.
           CALL 'rm_thinfilm_quarter_wave_thickness' USING
               BY VALUE LOW WAVELENGTH ZERO-ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'quarter_wave_thickness ' SHOW ' status ' RC
           CALL 'rm_thinfilm_bragg_reflectance' USING
               BY VALUE HIGH LOW PAIRS N-AIR N-GLASS
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'bragg_reflectance ' SHOW ' status ' RC
      * Colour: X, Y and Z of one sample, then the chromaticity.
           CALL 'rm_thinfilm_tristimulus' USING
               BY REFERENCE SPECTRUM X-WEIGHT Y-WEIGHT Z-WEIGHT
               BY VALUE SAMPLE-COUNT
               BY REFERENCE XYZ DETAIL RETURNING RC
           MOVE XYZ-VALUE(1) TO SHOW
           MOVE XYZ-VALUE(2) TO SHOW-2
           MOVE XYZ-VALUE(3) TO SHOW-3
           DISPLAY 'tristimulus ' SHOW ' ' SHOW-2 ' ' SHOW-3
               ' status ' RC
           CALL 'rm_thinfilm_chromaticity' USING
               BY REFERENCE XYZ PAIR-OUT DETAIL RETURNING RC
           MOVE PAIR-VALUE(1) TO SHOW
           MOVE PAIR-VALUE(2) TO SHOW-2
           DISPLAY 'chromaticity ' SHOW ' ' SHOW-2 ' status ' RC
      * Ellipsometry: the angles of two reflection waves.
           CALL 'rm_thinfilm_ellipsometric_angles' USING
               BY REFERENCE R-P R-S PAIR-OUT DETAIL RETURNING RC
           MOVE PAIR-VALUE(1) TO SHOW
           MOVE PAIR-VALUE(2) TO SHOW-2
           DISPLAY 'ellipsometric_angles ' SHOW ' ' SHOW-2
               ' status ' RC
           STOP RUN.
