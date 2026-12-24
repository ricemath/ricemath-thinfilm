      * Written by cobol/tools/gen_uncertain.py from the _propagate exports. Do not edit by hand.
      * One group per function. MOVE the group to RM-U-ENTRY (RMTHIN-UCALL), then
      * CALL 'RMUCALL'. -NAME is the C function with the ending _propagate; -LEAD is
      * 0 none, 1 polarization, 2 exact pair count, 3 exact order (RM-U-LEAD).
       01 BREWSTER-ANGLE-U.
           05 BREWSTER-ANGLE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(14)
                   VALUE 'brewster_angle'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(28) VALUE SPACES.
           05 BREWSTER-ANGLE-U-N-IN BINARY-LONG VALUE 2.
           05 BREWSTER-ANGLE-U-N-OUT BINARY-LONG VALUE 1.
           05 BREWSTER-ANGLE-U-LEAD BINARY-LONG VALUE 0.
       01 CRITICAL-ANGLE-U.
           05 CRITICAL-ANGLE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(14)
                   VALUE 'critical_angle'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(28) VALUE SPACES.
           05 CRITICAL-ANGLE-U-N-IN BINARY-LONG VALUE 2.
           05 CRITICAL-ANGLE-U-N-OUT BINARY-LONG VALUE 1.
           05 CRITICAL-ANGLE-U-LEAD BINARY-LONG VALUE 0.
       01 REFRACTION-ANGLE-U.
           05 REFRACTION-ANGLE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(16)
                   VALUE 'refraction_angle'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(26) VALUE SPACES.
           05 REFRACTION-ANGLE-U-N-IN BINARY-LONG VALUE 3.
           05 REFRACTION-ANGLE-U-N-OUT BINARY-LONG VALUE 1.
           05 REFRACTION-ANGLE-U-LEAD BINARY-LONG VALUE 0.
       01 NORMAL-INDEX-U.
           05 NORMAL-INDEX-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(12)
                   VALUE 'normal_index'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(30) VALUE SPACES.
           05 NORMAL-INDEX-U-N-IN BINARY-LONG VALUE 3.
           05 NORMAL-INDEX-U-N-OUT BINARY-LONG VALUE 2.
           05 NORMAL-INDEX-U-LEAD BINARY-LONG VALUE 0.
       01 FRESNEL-REFLECTION-U.
           05 FRESNEL-REFLECTION-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(18)
                   VALUE 'fresnel_reflection'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(24) VALUE SPACES.
           05 FRESNEL-REFLECTION-U-N-IN BINARY-LONG VALUE 5.
           05 FRESNEL-REFLECTION-U-N-OUT BINARY-LONG VALUE 2.
           05 FRESNEL-REFLECTION-U-LEAD BINARY-LONG VALUE 1.
       01 FRESNEL-TRANSMISSION-U.
           05 FRESNEL-TRANSMISSION-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(20)
                   VALUE 'fresnel_transmission'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(22) VALUE SPACES.
           05 FRESNEL-TRANSMISSION-U-N-IN BINARY-LONG VALUE 5.
           05 FRESNEL-TRANSMISSION-U-N-OUT BINARY-LONG VALUE 2.
           05 FRESNEL-TRANSMISSION-U-LEAD BINARY-LONG VALUE 1.
       01 INTERFACE-REFLECTANCE-U.
           05 INTERFACE-REFLECTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(21)
                   VALUE 'interface_reflectance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(21) VALUE SPACES.
           05 INTERFACE-REFLECTANCE-U-N-IN BINARY-LONG VALUE 5.
           05 INTERFACE-REFLECTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 INTERFACE-REFLECTANCE-U-LEAD BINARY-LONG VALUE 1.
       01 INTERFACE-TRANSMITTANCE-U.
           05 INTERFACE-TRANSMITTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(23)
                   VALUE 'interface_transmittance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(19) VALUE SPACES.
           05 INTERFACE-TRANSMITTANCE-U-N-IN BINARY-LONG VALUE 5.
           05 INTERFACE-TRANSMITTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 INTERFACE-TRANSMITTANCE-U-LEAD BINARY-LONG VALUE 1.
       01 FILM-REFLECTION-U.
           05 FILM-REFLECTION-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(15)
                   VALUE 'film_reflection'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(27) VALUE SPACES.
           05 FILM-REFLECTION-U-N-IN BINARY-LONG VALUE 8.
           05 FILM-REFLECTION-U-N-OUT BINARY-LONG VALUE 2.
           05 FILM-REFLECTION-U-LEAD BINARY-LONG VALUE 1.
       01 FILM-TRANSMISSION-U.
           05 FILM-TRANSMISSION-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(17)
                   VALUE 'film_transmission'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(25) VALUE SPACES.
           05 FILM-TRANSMISSION-U-N-IN BINARY-LONG VALUE 8.
           05 FILM-TRANSMISSION-U-N-OUT BINARY-LONG VALUE 2.
           05 FILM-TRANSMISSION-U-LEAD BINARY-LONG VALUE 1.
       01 FILM-REFLECTANCE-U.
           05 FILM-REFLECTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(16)
                   VALUE 'film_reflectance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(26) VALUE SPACES.
           05 FILM-REFLECTANCE-U-N-IN BINARY-LONG VALUE 8.
           05 FILM-REFLECTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 FILM-REFLECTANCE-U-LEAD BINARY-LONG VALUE 1.
       01 FILM-TRANSMITTANCE-U.
           05 FILM-TRANSMITTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(18)
                   VALUE 'film_transmittance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(24) VALUE SPACES.
           05 FILM-TRANSMITTANCE-U-N-IN BINARY-LONG VALUE 8.
           05 FILM-TRANSMITTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 FILM-TRANSMITTANCE-U-LEAD BINARY-LONG VALUE 1.
       01 INTERNAL-TRANSMITTANCE-U.
           05 INTERNAL-TRANSMITTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(22)
                   VALUE 'internal_transmittance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(20) VALUE SPACES.
           05 INTERNAL-TRANSMITTANCE-U-N-IN BINARY-LONG VALUE 5.
           05 INTERNAL-TRANSMITTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 INTERNAL-TRANSMITTANCE-U-LEAD BINARY-LONG VALUE 0.
       01 CASCADE-REFLECTANCE-U.
           05 CASCADE-REFLECTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(19)
                   VALUE 'cascade_reflectance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(23) VALUE SPACES.
           05 CASCADE-REFLECTANCE-U-N-IN BINARY-LONG VALUE 6.
           05 CASCADE-REFLECTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 CASCADE-REFLECTANCE-U-LEAD BINARY-LONG VALUE 0.
       01 CASCADE-TRANSMITTANCE-U.
           05 CASCADE-TRANSMITTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(21)
                   VALUE 'cascade_transmittance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(21) VALUE SPACES.
           05 CASCADE-TRANSMITTANCE-U-N-IN BINARY-LONG VALUE 5.
           05 CASCADE-TRANSMITTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 CASCADE-TRANSMITTANCE-U-LEAD BINARY-LONG VALUE 0.
       01 SLAB-REFLECTANCE-U.
           05 SLAB-REFLECTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(16)
                   VALUE 'slab_reflectance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(26) VALUE SPACES.
           05 SLAB-REFLECTANCE-U-N-IN BINARY-LONG VALUE 7.
           05 SLAB-REFLECTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 SLAB-REFLECTANCE-U-LEAD BINARY-LONG VALUE 1.
       01 SLAB-TRANSMITTANCE-U.
           05 SLAB-TRANSMITTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(18)
                   VALUE 'slab_transmittance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(24) VALUE SPACES.
           05 SLAB-TRANSMITTANCE-U-N-IN BINARY-LONG VALUE 7.
           05 SLAB-TRANSMITTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 SLAB-TRANSMITTANCE-U-LEAD BINARY-LONG VALUE 1.
       01 PSEUDO-DIELECTRIC-U.
           05 PSEUDO-DIELECTRIC-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(17)
                   VALUE 'pseudo_dielectric'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(25) VALUE SPACES.
           05 PSEUDO-DIELECTRIC-U-N-IN BINARY-LONG VALUE 6.
           05 PSEUDO-DIELECTRIC-U-N-OUT BINARY-LONG VALUE 2.
           05 PSEUDO-DIELECTRIC-U-LEAD BINARY-LONG VALUE 0.
       01 QUARTER-WAVE-THICKNESS-U.
           05 QUARTER-WAVE-THICKNESS-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(22)
                   VALUE 'quarter_wave_thickness'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(20) VALUE SPACES.
           05 QUARTER-WAVE-THICKNESS-U-N-IN BINARY-LONG VALUE 3.
           05 QUARTER-WAVE-THICKNESS-U-N-OUT BINARY-LONG VALUE 1.
           05 QUARTER-WAVE-THICKNESS-U-LEAD BINARY-LONG VALUE 0.
       01 BRAGG-REFLECTANCE-U.
           05 BRAGG-REFLECTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(17)
                   VALUE 'bragg_reflectance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(25) VALUE SPACES.
           05 BRAGG-REFLECTANCE-U-N-IN BINARY-LONG VALUE 4.
           05 BRAGG-REFLECTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 BRAGG-REFLECTANCE-U-LEAD BINARY-LONG VALUE 2.
       01 BRAGG-BANDWIDTH-U.
           05 BRAGG-BANDWIDTH-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(15)
                   VALUE 'bragg_bandwidth'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(27) VALUE SPACES.
           05 BRAGG-BANDWIDTH-U-N-IN BINARY-LONG VALUE 2.
           05 BRAGG-BANDWIDTH-U-N-OUT BINARY-LONG VALUE 1.
           05 BRAGG-BANDWIDTH-U-LEAD BINARY-LONG VALUE 0.
       01 ELLIPSOMETRIC-ANGLES-U.
           05 ELLIPSOMETRIC-ANGLES-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(20)
                   VALUE 'ellipsometric_angles'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(22) VALUE SPACES.
           05 ELLIPSOMETRIC-ANGLES-U-N-IN BINARY-LONG VALUE 4.
           05 ELLIPSOMETRIC-ANGLES-U-N-OUT BINARY-LONG VALUE 2.
           05 ELLIPSOMETRIC-ANGLES-U-LEAD BINARY-LONG VALUE 0.
       01 ROUGH-REFLECTION-U.
           05 ROUGH-REFLECTION-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(16)
                   VALUE 'rough_reflection'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(26) VALUE SPACES.
           05 ROUGH-REFLECTION-U-N-IN BINARY-LONG VALUE 7.
           05 ROUGH-REFLECTION-U-N-OUT BINARY-LONG VALUE 2.
           05 ROUGH-REFLECTION-U-LEAD BINARY-LONG VALUE 1.
       01 DEBYE-WALLER-REFLECTION-U.
           05 DEBYE-WALLER-REFLECTION-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(23)
                   VALUE 'debye_waller_reflection'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(19) VALUE SPACES.
           05 DEBYE-WALLER-REFLECTION-U-N-IN BINARY-LONG VALUE 7.
           05 DEBYE-WALLER-REFLECTION-U-N-OUT BINARY-LONG VALUE 2.
           05 DEBYE-WALLER-REFLECTION-U-LEAD BINARY-LONG VALUE 1.
       01 ROUGH-TRANSMISSION-U.
           05 ROUGH-TRANSMISSION-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(18)
                   VALUE 'rough_transmission'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(24) VALUE SPACES.
           05 ROUGH-TRANSMISSION-U-N-IN BINARY-LONG VALUE 7.
           05 ROUGH-TRANSMISSION-U-N-OUT BINARY-LONG VALUE 2.
           05 ROUGH-TRANSMISSION-U-LEAD BINARY-LONG VALUE 1.
       01 ROUGH-INTERFACE-REFLECTANCE-U.
           05 ROUGH-INTERFACE-REFLECTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(27)
                   VALUE 'rough_interface_reflectance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(15) VALUE SPACES.
           05 ROUGH-INTERFACE-REFLECTANCE-U-N-IN BINARY-LONG VALUE 7.
           05 ROUGH-INTERFACE-REFLECTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 ROUGH-INTERFACE-REFLECTANCE-U-LEAD BINARY-LONG VALUE 1.
       01 FILM-PHASE-THICKNESS-U.
           05 FILM-PHASE-THICKNESS-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(20)
                   VALUE 'film_phase_thickness'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(22) VALUE SPACES.
           05 FILM-PHASE-THICKNESS-U-N-IN BINARY-LONG VALUE 6.
           05 FILM-PHASE-THICKNESS-U-N-OUT BINARY-LONG VALUE 2.
           05 FILM-PHASE-THICKNESS-U-LEAD BINARY-LONG VALUE 0.
       01 FILM-EXTREMUM-WAVELENGTH-U.
           05 FILM-EXTREMUM-WAVELENGTH-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(24)
                   VALUE 'film_extremum_wavelength'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(18) VALUE SPACES.
           05 FILM-EXTREMUM-WAVELENGTH-U-N-IN BINARY-LONG VALUE 4.
           05 FILM-EXTREMUM-WAVELENGTH-U-N-OUT BINARY-LONG VALUE 1.
           05 FILM-EXTREMUM-WAVELENGTH-U-LEAD BINARY-LONG VALUE 3.
       01 FILM-THICKNESS-FROM-FRINGES-U.
           05 FILM-THICKNESS-FROM-FRINGES-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(27)
                   VALUE 'film_thickness_from_fringes'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(15) VALUE SPACES.
           05 FILM-THICKNESS-FROM-FRINGES-U-N-IN BINARY-LONG VALUE 5.
           05 FILM-THICKNESS-FROM-FRINGES-U-N-OUT BINARY-LONG VALUE 1.
           05 FILM-THICKNESS-FROM-FRINGES-U-LEAD BINARY-LONG VALUE 0.
       01 IDEAL-AR-INDEX-U.
           05 IDEAL-AR-INDEX-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(14)
                   VALUE 'ideal_ar_index'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(28) VALUE SPACES.
           05 IDEAL-AR-INDEX-U-N-IN BINARY-LONG VALUE 2.
           05 IDEAL-AR-INDEX-U-N-OUT BINARY-LONG VALUE 1.
           05 IDEAL-AR-INDEX-U-LEAD BINARY-LONG VALUE 0.
       01 QUARTER-WAVE-AR-REFLECTANCE-U.
           05 QUARTER-WAVE-AR-REFLECTANCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(27)
                   VALUE 'quarter_wave_ar_reflectance'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(15) VALUE SPACES.
           05 QUARTER-WAVE-AR-REFLECTANCE-U-N-IN BINARY-LONG VALUE 3.
           05 QUARTER-WAVE-AR-REFLECTANCE-U-N-OUT BINARY-LONG VALUE 1.
           05 QUARTER-WAVE-AR-REFLECTANCE-U-LEAD BINARY-LONG VALUE 0.
       01 V-COAT-THICKNESSES-U.
           05 V-COAT-THICKNESSES-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(18)
                   VALUE 'v_coat_thicknesses'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(24) VALUE SPACES.
           05 V-COAT-THICKNESSES-U-N-IN BINARY-LONG VALUE 5.
           05 V-COAT-THICKNESSES-U-N-OUT BINARY-LONG VALUE 2.
           05 V-COAT-THICKNESSES-U-LEAD BINARY-LONG VALUE 0.
       01 RHO-FROM-ANGLES-U.
           05 RHO-FROM-ANGLES-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(15)
                   VALUE 'rho_from_angles'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(27) VALUE SPACES.
           05 RHO-FROM-ANGLES-U-N-IN BINARY-LONG VALUE 2.
           05 RHO-FROM-ANGLES-U-N-OUT BINARY-LONG VALUE 2.
           05 RHO-FROM-ANGLES-U-LEAD BINARY-LONG VALUE 0.
       01 ELLIPSOMETRIC-NSC-U.
           05 ELLIPSOMETRIC-NSC-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(17)
                   VALUE 'ellipsometric_nsc'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(25) VALUE SPACES.
           05 ELLIPSOMETRIC-NSC-U-N-IN BINARY-LONG VALUE 2.
           05 ELLIPSOMETRIC-NSC-U-N-OUT BINARY-LONG VALUE 3.
           05 ELLIPSOMETRIC-NSC-U-LEAD BINARY-LONG VALUE 0.
       01 PSEUDO-DIELECTRIC-FROM-ANGLES-U.
           05 PSEUDO-DIELECTRIC-FROM-ANGLES-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(29)
                   VALUE 'pseudo_dielectric_from_angles'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(13) VALUE SPACES.
           05 PSEUDO-DIELECTRIC-FROM-ANGLES-U-N-IN BINARY-LONG VALUE 4.
           05 PSEUDO-DIELECTRIC-FROM-ANGLES-U-N-OUT BINARY-LONG VALUE 2.
           05 PSEUDO-DIELECTRIC-FROM-ANGLES-U-LEAD BINARY-LONG VALUE 0.
       01 TIR-PHASE-SHIFTS-U.
           05 TIR-PHASE-SHIFTS-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(16)
                   VALUE 'tir_phase_shifts'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(26) VALUE SPACES.
           05 TIR-PHASE-SHIFTS-U-N-IN BINARY-LONG VALUE 3.
           05 TIR-PHASE-SHIFTS-U-N-OUT BINARY-LONG VALUE 2.
           05 TIR-PHASE-SHIFTS-U-LEAD BINARY-LONG VALUE 0.
       01 TIR-PHASE-DIFFERENCE-U.
           05 TIR-PHASE-DIFFERENCE-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(20)
                   VALUE 'tir_phase_difference'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(22) VALUE SPACES.
           05 TIR-PHASE-DIFFERENCE-U-N-IN BINARY-LONG VALUE 3.
           05 TIR-PHASE-DIFFERENCE-U-N-OUT BINARY-LONG VALUE 1.
           05 TIR-PHASE-DIFFERENCE-U-LEAD BINARY-LONG VALUE 0.
       01 PENETRATION-DEPTH-U.
           05 PENETRATION-DEPTH-U-NAME.
               10 FILLER PIC X(12) VALUE 'rm_thinfilm_'.
               10 FILLER PIC X(17)
                   VALUE 'penetration_depth'.
               10 FILLER PIC X(10) VALUE '_propagate'.
               10 FILLER PIC X(25) VALUE SPACES.
           05 PENETRATION-DEPTH-U-N-IN BINARY-LONG VALUE 4.
           05 PENETRATION-DEPTH-U-N-OUT BINARY-LONG VALUE 1.
           05 PENETRATION-DEPTH-U-LEAD BINARY-LONG VALUE 0.
