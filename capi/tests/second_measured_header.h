/* A second header that defines the same measured types under the same guards. */
#ifndef SECOND_MEASURED_HEADER_H
#define SECOND_MEASURED_HEADER_H
#ifndef RM_THINFILM_MEASURED_F64_DEFINED
#define RM_THINFILM_MEASURED_F64_DEFINED
typedef struct rm_thinfilm_measured { double value; double std_dev; } rm_thinfilm_measured;
typedef struct rm_thinfilm_measured_complex { rm_thinfilm_measured re; rm_thinfilm_measured im; } rm_thinfilm_measured_complex;
typedef struct rm_thinfilm_measured_layer { rm_thinfilm_measured_complex index; rm_thinfilm_measured thickness; } rm_thinfilm_measured_layer;
#endif
#ifndef RM_THINFILM_MEASURED_F32_DEFINED
#define RM_THINFILM_MEASURED_F32_DEFINED
typedef struct rm_thinfilm_measured_f32 { float value; float std_dev; } rm_thinfilm_measured_f32;
typedef struct rm_thinfilm_measured_complex_f32 { rm_thinfilm_measured_f32 re; rm_thinfilm_measured_f32 im; } rm_thinfilm_measured_complex_f32;
typedef struct rm_thinfilm_measured_layer_f32 { rm_thinfilm_measured_complex_f32 index; rm_thinfilm_measured_f32 thickness; } rm_thinfilm_measured_layer_f32;
#endif
#endif
