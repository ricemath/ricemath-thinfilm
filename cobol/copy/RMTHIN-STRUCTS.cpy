      * Structs of ricemath_thinfilm.h. Double precision: RM-COMPLEX,
      * RM-LAYER. Single precision (the _f32 functions): RM-COMPLEX-F32,
      * RM-LAYER-F32. A table of layers is passed BY REFERENCE at its
      * first entry; the layer closest to the ambient comes first.
       01 RM-COMPLEX.
           05 RM-COMPLEX-RE          COMP-2.
           05 RM-COMPLEX-IM          COMP-2.
       01 RM-COMPLEX-F32.
           05 RM-COMPLEX-F32-RE      COMP-1.
           05 RM-COMPLEX-F32-IM      COMP-1.
       01 RM-LAYER-TABLE.
           05 RM-LAYER OCCURS 64.
               10 RM-LAYER-INDEX-RE  COMP-2.
               10 RM-LAYER-INDEX-IM  COMP-2.
               10 RM-LAYER-THICKNESS COMP-2.
       01 RM-LAYER-F32-TABLE.
           05 RM-LAYER-F32 OCCURS 64.
               10 RM-LAYER-F32-INDEX-RE  COMP-1.
               10 RM-LAYER-F32-INDEX-IM  COMP-1.
               10 RM-LAYER-F32-THICKNESS COMP-1.
