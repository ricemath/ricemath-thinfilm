      * Written by cobol/tools/gen_uncertain.py. Do not edit by hand.
      * RMUCALL: calls the _propagate function that RM-U-NAME names. It changes no plain call.
      * RMNOTE and RMUSTAT (rmnote.cob) turn a note code and a status into text.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RMUCALL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LEAD-I BINARY-LONG.
       01 LEAD-U BINARY-LONG UNSIGNED.
       01 CORR-PTR USAGE POINTER.
       LINKAGE SECTION.
       COPY RMTHIN-UCALL.
       COPY RMTHIN-DETAIL.
       PROCEDURE DIVISION USING RM-U-CALL RM-U-STATUS DETAIL.
       MAIN.
           MOVE RM-U-LEAD TO LEAD-I
           MOVE RM-U-LEAD TO LEAD-U
           SET CORR-PTR TO NULL
           IF RM-U-USE-CORR NOT = 0
               SET CORR-PTR TO ADDRESS OF RM-U-CORR(1)
           END-IF
           MOVE -1 TO RM-U-STATUS
           EVALUATE FUNCTION TRIM(RM-U-NAME)
           WHEN 'rm_thinfilm_brewster_angle_propagate'
               CALL 'rm_thinfilm_brewster_angle_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_critical_angle_propagate'
               CALL 'rm_thinfilm_critical_angle_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_refraction_angle_propagate'
               CALL 'rm_thinfilm_refraction_angle_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_normal_index_propagate'
               CALL 'rm_thinfilm_normal_index_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_fresnel_reflection_propagate'
               CALL 'rm_thinfilm_fresnel_reflection_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_fresnel_transmission_propagate'
               CALL 'rm_thinfilm_fresnel_transmission_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_interface_reflectance_propagate'
               CALL 'rm_thinfilm_interface_reflectance_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_interface_transmittance_propagate'
               CALL 'rm_thinfilm_interface_transmittance_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_film_reflection_propagate'
               CALL 'rm_thinfilm_film_reflection_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_film_transmission_propagate'
               CALL 'rm_thinfilm_film_transmission_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_film_reflectance_propagate'
               CALL 'rm_thinfilm_film_reflectance_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_film_transmittance_propagate'
               CALL 'rm_thinfilm_film_transmittance_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_internal_transmittance_propagate'
               CALL 'rm_thinfilm_internal_transmittance_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_cascade_reflectance_propagate'
               CALL 'rm_thinfilm_cascade_reflectance_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_cascade_transmittance_propagate'
               CALL 'rm_thinfilm_cascade_transmittance_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_slab_reflectance_propagate'
               CALL 'rm_thinfilm_slab_reflectance_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_slab_transmittance_propagate'
               CALL 'rm_thinfilm_slab_transmittance_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_pseudo_dielectric_propagate'
               CALL 'rm_thinfilm_pseudo_dielectric_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_quarter_wave_thickness_propagate'
               CALL 'rm_thinfilm_quarter_wave_thickness_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_bragg_reflectance_propagate'
               CALL 'rm_thinfilm_bragg_reflectance_propagate' USING BY VALUE LEAD-U 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_bragg_bandwidth_propagate'
               CALL 'rm_thinfilm_bragg_bandwidth_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_ellipsometric_angles_propagate'
               CALL 'rm_thinfilm_ellipsometric_angles_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_rough_reflection_propagate'
               CALL 'rm_thinfilm_rough_reflection_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_debye_waller_reflection_propagate'
               CALL 'rm_thinfilm_debye_waller_reflection_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_rough_transmission_propagate'
               CALL 'rm_thinfilm_rough_transmission_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_rough_interface_reflectance_propagate'
               CALL 'rm_thinfilm_rough_interface_reflectance_propagate' USING BY VALUE LEAD-I 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_film_phase_thickness_propagate'
               CALL 'rm_thinfilm_film_phase_thickness_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_film_extremum_wavelength_propagate'
               CALL 'rm_thinfilm_film_extremum_wavelength_propagate' USING BY VALUE RM-U-LEAD 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_film_thickness_from_fringes_propagate'
               CALL 'rm_thinfilm_film_thickness_from_fringes_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_ideal_ar_index_propagate'
               CALL 'rm_thinfilm_ideal_ar_index_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_quarter_wave_ar_reflectance_propagate'
               CALL 'rm_thinfilm_quarter_wave_ar_reflectance_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_v_coat_thicknesses_propagate'
               CALL 'rm_thinfilm_v_coat_thicknesses_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_rho_from_angles_propagate'
               CALL 'rm_thinfilm_rho_from_angles_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_ellipsometric_nsc_propagate'
               CALL 'rm_thinfilm_ellipsometric_nsc_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_pseudo_dielectric_from_angles_propagate'
               CALL 'rm_thinfilm_pseudo_dielectric_from_angles_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_tir_phase_shifts_propagate'
               CALL 'rm_thinfilm_tir_phase_shifts_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_tir_phase_difference_propagate'
               CALL 'rm_thinfilm_tir_phase_difference_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           WHEN 'rm_thinfilm_penetration_depth_propagate'
               CALL 'rm_thinfilm_penetration_depth_propagate' USING 
                   BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
                   BY VALUE CORR-PTR
                   BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
                   RM-U-OUT-NOTE(1) RM-U-GRADIENT(1) DETAIL
                   RETURNING RM-U-STATUS
           END-EVALUATE
           GOBACK.
       END PROGRAM RMUCALL.
