/* Written by r/tools/gen_r.py from r/tools/c_head.c and capi/include/ricemath_thinfilm.h. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_thinfilm.h"
#include "ricemath_thinfilm_uncertain.h"

static double number_arg(SEXP x) {
  if ((TYPEOF(x) != REALSXP && TYPEOF(x) != INTSXP && TYPEOF(x) != LGLSXP) || XLENGTH(x) != 1)
    Rf_error("an argument must be one number");
  return asReal(x);
}

static double integer_arg(SEXP x, double max) {
  double v = number_arg(x);
  if (!(v >= 0.0) || v > max || v != floor(v))
    Rf_error("an argument must be a whole number from 0 to %.0f", max);
  return v;
}

static void complex_parts(SEXP x, double *re, double *im) {
  if (TYPEOF(x) == CPLXSXP && XLENGTH(x) == 1) {
    *re = COMPLEX(x)[0].r;
    *im = COMPLEX(x)[0].i;
  } else {
    *re = number_arg(x);
    *im = 0.0;
  }
}

static void one_complex_d(SEXP x, rm_thinfilm_complex *c) { complex_parts(x, &c->re, &c->im); }
static void one_complex_f(SEXP x, rm_thinfilm_complex_f32 *c) {
  double re, im;
  complex_parts(x, &re, &im);
  c->re = (float)re;
  c->im = (float)im;
}

static SEXP list_item(SEXP x, const char *name, int position) {
  if (TYPEOF(x) != VECSXP || XLENGTH(x) != 2) Rf_error("a layer must be a list of index and thickness");
  SEXP names = getAttrib(x, R_NamesSymbol);
  if (TYPEOF(names) == STRSXP)
    for (R_xlen_t i = 0; i < XLENGTH(x); i++)
      if (strcmp(CHAR(STRING_ELT(names, i)), name) == 0) return VECTOR_ELT(x, i);
  return VECTOR_ELT(x, position);
}

static void one_layer_d(SEXP x, rm_thinfilm_layer *l) {
  complex_parts(list_item(x, "index", 0), &l->index.re, &l->index.im);
  l->thickness = number_arg(list_item(x, "thickness", 1));
}
static void one_layer_f(SEXP x, rm_thinfilm_layer_f32 *l) {
  double re, im;
  complex_parts(list_item(x, "index", 0), &re, &im);
  l->index.re = (float)re;
  l->index.im = (float)im;
  l->thickness = (float)number_arg(list_item(x, "thickness", 1));
}

static size_t layer_list_d(SEXP x, rm_thinfilm_layer **out) {
  if (TYPEOF(x) != VECSXP) Rf_error("layers must be a list of layers");
  size_t n = (size_t)XLENGTH(x);
  *out = (rm_thinfilm_layer *)R_alloc(n ? n : 1, sizeof(rm_thinfilm_layer));
  for (size_t i = 0; i < n; i++) one_layer_d(VECTOR_ELT(x, (R_xlen_t)i), *out + i);
  return n;
}
static size_t layer_list_f(SEXP x, rm_thinfilm_layer_f32 **out) {
  if (TYPEOF(x) != VECSXP) Rf_error("layers must be a list of layers");
  size_t n = (size_t)XLENGTH(x);
  *out = (rm_thinfilm_layer_f32 *)R_alloc(n ? n : 1, sizeof(rm_thinfilm_layer_f32));
  for (size_t i = 0; i < n; i++) one_layer_f(VECTOR_ELT(x, (R_xlen_t)i), *out + i);
  return n;
}

static void vec3_d(SEXP x, double *v) {
  if ((TYPEOF(x) != REALSXP && TYPEOF(x) != INTSXP) || XLENGTH(x) != 3)
    Rf_error("an argument must be a vector of 3 numbers");
  for (int i = 0; i < 3; i++) v[i] = TYPEOF(x) == REALSXP ? REAL(x)[i] : (double)INTEGER(x)[i];
}
static void vec3_f(SEXP x, float *v) {
  double d[3];
  vec3_d(x, d);
  for (int i = 0; i < 3; i++) v[i] = (float)d[i];
}

static const double *real_vec_d(SEXP x) {
  if (TYPEOF(x) != REALSXP) Rf_error("an argument must be a numeric vector");
  return REAL(x);
}
static const float *real_vec_f(SEXP x) {
  if (TYPEOF(x) != REALSXP) Rf_error("an argument must be a numeric vector");
  R_xlen_t n = XLENGTH(x);
  float *v = (float *)R_alloc(n ? (size_t)n : 1, sizeof(float));
  for (R_xlen_t i = 0; i < n; i++) v[i] = (float)REAL(x)[i];
  return v;
}

static size_t spec_len(SEXP a, SEXP b, SEXP c, SEXP d) {
  if (XLENGTH(a) != XLENGTH(b) || XLENGTH(a) != XLENGTH(c) || XLENGTH(a) != XLENGTH(d))
    Rf_error("the spectrum and the three weight vectors must have the same length");
  return (size_t)XLENGTH(a);
}

static SEXP mk_complex(double re, double im) {
  SEXP v = PROTECT(allocVector(CPLXSXP, 1));
  COMPLEX(v)[0].r = re;
  COMPLEX(v)[0].i = im;
  UNPROTECT(1);
  return v;
}
static SEXP mk_vector_d(const double *x, int n) {
  SEXP v = PROTECT(allocVector(REALSXP, n));
  for (int i = 0; i < n; i++) REAL(v)[i] = x[i];
  UNPROTECT(1);
  return v;
}
static SEXP mk_vector_f(const float *x, int n) {
  SEXP v = PROTECT(allocVector(REALSXP, n));
  for (int i = 0; i < n; i++) REAL(v)[i] = (double)x[i];
  UNPROTECT(1);
  return v;
}

/* Result list: status (0 is success), field, reason, value. */
static SEXP finish(int32_t status, const rm_thinfilm_error_detail *detail, SEXP value) {
  PROTECT(value);
  SEXP out = PROTECT(allocVector(VECSXP, 4));
  SEXP names = PROTECT(allocVector(STRSXP, 4));
  const char *labels[4] = {"status", "field", "reason", "value"};
  for (int i = 0; i < 4; i++) SET_STRING_ELT(names, i, mkChar(labels[i]));
  setAttrib(out, R_NamesSymbol, names);
  SET_VECTOR_ELT(out, 0, ScalarInteger(status));
  SET_VECTOR_ELT(out, 1, mkString(status == 0 ? "" : detail->field));
  SET_VECTOR_ELT(out, 2, mkString(status == 0 ? "" : detail->reason));
  SET_VECTOR_ELT(out, 3, value);
  UNPROTECT(3);
  return out;
}

static const double *prop_vec(SEXP x, R_xlen_t n) {
  if (TYPEOF(x) != REALSXP || XLENGTH(x) != n)
    Rf_error("the uncertain inputs must be a numeric vector of %ld numbers", (long)n);
  return REAL(x);
}

/* The result of a _propagate call: value, std_dev, note and the gradient rows (m rows of n). */
static SEXP mk_u(const double *ov, const double *os, const int32_t *on, const double *g, int m, int n) {
  SEXP out = PROTECT(allocVector(VECSXP, 4));
  SEXP v = PROTECT(mk_vector_d(ov, m));
  SEXP s = PROTECT(mk_vector_d(os, m));
  SEXP k = PROTECT(allocVector(INTSXP, m));
  for (int i = 0; i < m; i++) INTEGER(k)[i] = on[i];
  SEXP gr = PROTECT(mk_vector_d(g, m * n));
  SET_VECTOR_ELT(out, 0, v);
  SET_VECTOR_ELT(out, 1, s);
  SET_VECTOR_ELT(out, 2, k);
  SET_VECTOR_ELT(out, 3, gr);
  UNPROTECT(5);
  return out;
}

static SEXP w_note_text(SEXP note) {
  return mkString(rm_thinfilm_uncertain_note_text((int32_t)integer_arg(note, 2147483647.0)));
}

static SEXP w_version(void) { return mkString(rm_thinfilm_version()); }
static SEXP w_error_kind_name(SEXP code) {
  return mkString(rm_thinfilm_error_kind_name((int32_t)integer_arg(code, 2147483647.0)));
}

static SEXP w_normal_index(SEXP a_index, SEXP a_tangential_index) {
  rm_thinfilm_complex v_index; one_complex_d(a_index, &v_index);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_normal_index(&v_index, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_normal_index(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  double ov[2] = {0}, os[2] = {0}, gr[6] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_normal_index_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 3) : R_NilValue);
}

static SEXP w_normal_index_f32(SEXP a_index, SEXP a_tangential_index) {
  rm_thinfilm_complex_f32 v_index; one_complex_f(a_index, &v_index);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_normal_index_f32(&v_index, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_normal_index_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  float fn[3], fs[3], fc[9];
  for (int i = 0; i < 3; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 9; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[6] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_normal_index_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[6];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 6; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 3) : R_NilValue);
}

static SEXP w_fresnel_reflection(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex v_incident; one_complex_d(a_incident, &v_incident);
  rm_thinfilm_complex v_transmitted; one_complex_d(a_transmitted, &v_transmitted);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_fresnel_reflection(v_polarization, &v_incident, &v_transmitted, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_fresnel_reflection(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  double ov[2] = {0}, os[2] = {0}, gr[10] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_fresnel_reflection_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 5) : R_NilValue);
}

static SEXP w_fresnel_reflection_f32(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex_f32 v_incident; one_complex_f(a_incident, &v_incident);
  rm_thinfilm_complex_f32 v_transmitted; one_complex_f(a_transmitted, &v_transmitted);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_fresnel_reflection_f32(v_polarization, &v_incident, &v_transmitted, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_fresnel_reflection_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  float fn[5], fs[5], fc[25];
  for (int i = 0; i < 5; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 25; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[10] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_fresnel_reflection_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[10];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 10; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 5) : R_NilValue);
}

static SEXP w_fresnel_transmission(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex v_incident; one_complex_d(a_incident, &v_incident);
  rm_thinfilm_complex v_transmitted; one_complex_d(a_transmitted, &v_transmitted);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_fresnel_transmission(v_polarization, &v_incident, &v_transmitted, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_fresnel_transmission(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  double ov[2] = {0}, os[2] = {0}, gr[10] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_fresnel_transmission_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 5) : R_NilValue);
}

static SEXP w_fresnel_transmission_f32(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex_f32 v_incident; one_complex_f(a_incident, &v_incident);
  rm_thinfilm_complex_f32 v_transmitted; one_complex_f(a_transmitted, &v_transmitted);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_fresnel_transmission_f32(v_polarization, &v_incident, &v_transmitted, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_fresnel_transmission_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  float fn[5], fs[5], fc[25];
  for (int i = 0; i < 5; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 25; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[10] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_fresnel_transmission_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[10];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 10; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 5) : R_NilValue);
}

static SEXP w_interface_reflectance(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex v_incident; one_complex_d(a_incident, &v_incident);
  rm_thinfilm_complex v_transmitted; one_complex_d(a_transmitted, &v_transmitted);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_interface_reflectance(v_polarization, &v_incident, &v_transmitted, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_interface_reflectance(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  double ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_interface_reflectance_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 5) : R_NilValue);
}

static SEXP w_interface_reflectance_f32(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex_f32 v_incident; one_complex_f(a_incident, &v_incident);
  rm_thinfilm_complex_f32 v_transmitted; one_complex_f(a_transmitted, &v_transmitted);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_interface_reflectance_f32(v_polarization, &v_incident, &v_transmitted, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_interface_reflectance_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  float fn[5], fs[5], fc[25];
  for (int i = 0; i < 5; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 25; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_interface_reflectance_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[5];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 5; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 5) : R_NilValue);
}

static SEXP w_interface_transmittance(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex v_incident; one_complex_d(a_incident, &v_incident);
  rm_thinfilm_complex v_transmitted; one_complex_d(a_transmitted, &v_transmitted);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_interface_transmittance(v_polarization, &v_incident, &v_transmitted, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_interface_transmittance(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  double ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_interface_transmittance_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 5) : R_NilValue);
}

static SEXP w_interface_transmittance_f32(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex_f32 v_incident; one_complex_f(a_incident, &v_incident);
  rm_thinfilm_complex_f32 v_transmitted; one_complex_f(a_transmitted, &v_transmitted);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_interface_transmittance_f32(v_polarization, &v_incident, &v_transmitted, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_interface_transmittance_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  float fn[5], fs[5], fc[25];
  for (int i = 0; i < 5; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 25; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_interface_transmittance_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[5];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 5; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 5) : R_NilValue);
}

static SEXP w_brewster_angle(SEXP a_incident, SEXP a_transmitted) {
  double v_incident = (double)number_arg(a_incident);
  double v_transmitted = (double)number_arg(a_transmitted);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_brewster_angle(v_incident, v_transmitted, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_brewster_angle(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  double ov[1] = {0}, os[1] = {0}, gr[2] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_brewster_angle_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 2) : R_NilValue);
}

static SEXP w_brewster_angle_f32(SEXP a_incident, SEXP a_transmitted) {
  float v_incident = (float)number_arg(a_incident);
  float v_transmitted = (float)number_arg(a_transmitted);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_brewster_angle_f32(v_incident, v_transmitted, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_brewster_angle_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  float fn[2], fs[2], fc[4];
  for (int i = 0; i < 2; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 4; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[2] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_brewster_angle_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[2];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 2; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 2) : R_NilValue);
}

static SEXP w_critical_angle(SEXP a_incident, SEXP a_transmitted) {
  double v_incident = (double)number_arg(a_incident);
  double v_transmitted = (double)number_arg(a_transmitted);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_critical_angle(v_incident, v_transmitted, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_critical_angle(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  double ov[1] = {0}, os[1] = {0}, gr[2] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_critical_angle_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 2) : R_NilValue);
}

static SEXP w_critical_angle_f32(SEXP a_incident, SEXP a_transmitted) {
  float v_incident = (float)number_arg(a_incident);
  float v_transmitted = (float)number_arg(a_transmitted);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_critical_angle_f32(v_incident, v_transmitted, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_critical_angle_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  float fn[2], fs[2], fc[4];
  for (int i = 0; i < 2; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 4; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[2] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_critical_angle_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[2];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 2; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 2) : R_NilValue);
}

static SEXP w_refraction_angle(SEXP a_incident, SEXP a_transmitted, SEXP a_angle) {
  double v_incident = (double)number_arg(a_incident);
  double v_transmitted = (double)number_arg(a_transmitted);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_refraction_angle(v_incident, v_transmitted, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_refraction_angle(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  double ov[1] = {0}, os[1] = {0}, gr[3] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_refraction_angle_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 3) : R_NilValue);
}

static SEXP w_refraction_angle_f32(SEXP a_incident, SEXP a_transmitted, SEXP a_angle) {
  float v_incident = (float)number_arg(a_incident);
  float v_transmitted = (float)number_arg(a_transmitted);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_refraction_angle_f32(v_incident, v_transmitted, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_refraction_angle_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  float fn[3], fs[3], fc[9];
  for (int i = 0; i < 3; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 9; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[3] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_refraction_angle_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[3];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 3; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 3) : R_NilValue);
}

static SEXP w_film_reflection(SEXP a_polarization, SEXP a_ambient, SEXP a_film, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer v_film; one_layer_d(a_film, &v_film);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_reflection(v_polarization, v_ambient, &v_film, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_film_reflection(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 8);
  const double *ds = prop_vec(a_std_dev, 8);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 64);
  double ov[2] = {0}, os[2] = {0}, gr[16] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_reflection_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 8) : R_NilValue);
}

static SEXP w_film_reflection_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_film, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 v_film; one_layer_f(a_film, &v_film);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_reflection_f32(v_polarization, v_ambient, &v_film, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_film_reflection_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 8);
  const double *ds = prop_vec(a_std_dev, 8);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 64);
  float fn[8], fs[8], fc[64];
  for (int i = 0; i < 8; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 64; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[16] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_reflection_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[16];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 16; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 8) : R_NilValue);
}

static SEXP w_film_transmission(SEXP a_polarization, SEXP a_ambient, SEXP a_film, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer v_film; one_layer_d(a_film, &v_film);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_transmission(v_polarization, v_ambient, &v_film, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_film_transmission(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 8);
  const double *ds = prop_vec(a_std_dev, 8);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 64);
  double ov[2] = {0}, os[2] = {0}, gr[16] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_transmission_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 8) : R_NilValue);
}

static SEXP w_film_transmission_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_film, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 v_film; one_layer_f(a_film, &v_film);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_transmission_f32(v_polarization, v_ambient, &v_film, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_film_transmission_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 8);
  const double *ds = prop_vec(a_std_dev, 8);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 64);
  float fn[8], fs[8], fc[64];
  for (int i = 0; i < 8; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 64; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[16] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_transmission_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[16];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 16; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 8) : R_NilValue);
}

static SEXP w_film_reflectance(SEXP a_polarization, SEXP a_ambient, SEXP a_film, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer v_film; one_layer_d(a_film, &v_film);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_reflectance(v_polarization, v_ambient, &v_film, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_film_reflectance(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 8);
  const double *ds = prop_vec(a_std_dev, 8);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 64);
  double ov[1] = {0}, os[1] = {0}, gr[8] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_reflectance_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 8) : R_NilValue);
}

static SEXP w_film_reflectance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_film, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 v_film; one_layer_f(a_film, &v_film);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_reflectance_f32(v_polarization, v_ambient, &v_film, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_film_reflectance_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 8);
  const double *ds = prop_vec(a_std_dev, 8);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 64);
  float fn[8], fs[8], fc[64];
  for (int i = 0; i < 8; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 64; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[8] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_reflectance_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[8];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 8; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 8) : R_NilValue);
}

static SEXP w_film_transmittance(SEXP a_polarization, SEXP a_ambient, SEXP a_film, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer v_film; one_layer_d(a_film, &v_film);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_transmittance(v_polarization, v_ambient, &v_film, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_film_transmittance(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 8);
  const double *ds = prop_vec(a_std_dev, 8);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 64);
  double ov[1] = {0}, os[1] = {0}, gr[8] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_transmittance_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 8) : R_NilValue);
}

static SEXP w_film_transmittance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_film, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 v_film; one_layer_f(a_film, &v_film);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_transmittance_f32(v_polarization, v_ambient, &v_film, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_film_transmittance_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 8);
  const double *ds = prop_vec(a_std_dev, 8);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 64);
  float fn[8], fs[8], fc[64];
  for (int i = 0; i < 8; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 64; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[8] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_transmittance_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[8];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 8; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 8) : R_NilValue);
}

static SEXP w_internal_transmittance(SEXP a_layer, SEXP a_tangential_index, SEXP a_wavelength) {
  rm_thinfilm_layer v_layer; one_layer_d(a_layer, &v_layer);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  double v_wavelength = (double)number_arg(a_wavelength);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_internal_transmittance(&v_layer, v_tangential_index, v_wavelength, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_internal_transmittance(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  double ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_internal_transmittance_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 5) : R_NilValue);
}

static SEXP w_internal_transmittance_f32(SEXP a_layer, SEXP a_tangential_index, SEXP a_wavelength) {
  rm_thinfilm_layer_f32 v_layer; one_layer_f(a_layer, &v_layer);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  float v_wavelength = (float)number_arg(a_wavelength);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_internal_transmittance_f32(&v_layer, v_tangential_index, v_wavelength, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_internal_transmittance_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  float fn[5], fs[5], fc[25];
  for (int i = 0; i < 5; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 25; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_internal_transmittance_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[5];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 5; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 5) : R_NilValue);
}

static SEXP w_cascade_reflectance(SEXP a_front_reflectance, SEXP a_front_transmittance, SEXP a_front_reflectance_back, SEXP a_front_transmittance_back, SEXP a_back_reflectance, SEXP a_internal) {
  double v_front_reflectance = (double)number_arg(a_front_reflectance);
  double v_front_transmittance = (double)number_arg(a_front_transmittance);
  double v_front_reflectance_back = (double)number_arg(a_front_reflectance_back);
  double v_front_transmittance_back = (double)number_arg(a_front_transmittance_back);
  double v_back_reflectance = (double)number_arg(a_back_reflectance);
  double v_internal = (double)number_arg(a_internal);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cascade_reflectance(v_front_reflectance, v_front_transmittance, v_front_reflectance_back, v_front_transmittance_back, v_back_reflectance, v_internal, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_cascade_reflectance(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 6);
  const double *ds = prop_vec(a_std_dev, 6);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 36);
  double ov[1] = {0}, os[1] = {0}, gr[6] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cascade_reflectance_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 6) : R_NilValue);
}

static SEXP w_cascade_reflectance_f32(SEXP a_front_reflectance, SEXP a_front_transmittance, SEXP a_front_reflectance_back, SEXP a_front_transmittance_back, SEXP a_back_reflectance, SEXP a_internal) {
  float v_front_reflectance = (float)number_arg(a_front_reflectance);
  float v_front_transmittance = (float)number_arg(a_front_transmittance);
  float v_front_reflectance_back = (float)number_arg(a_front_reflectance_back);
  float v_front_transmittance_back = (float)number_arg(a_front_transmittance_back);
  float v_back_reflectance = (float)number_arg(a_back_reflectance);
  float v_internal = (float)number_arg(a_internal);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cascade_reflectance_f32(v_front_reflectance, v_front_transmittance, v_front_reflectance_back, v_front_transmittance_back, v_back_reflectance, v_internal, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_cascade_reflectance_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 6);
  const double *ds = prop_vec(a_std_dev, 6);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 36);
  float fn[6], fs[6], fc[36];
  for (int i = 0; i < 6; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 36; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[6] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cascade_reflectance_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[6];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 6; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 6) : R_NilValue);
}

static SEXP w_cascade_transmittance(SEXP a_front_transmittance, SEXP a_front_reflectance_back, SEXP a_back_reflectance, SEXP a_back_transmittance, SEXP a_internal) {
  double v_front_transmittance = (double)number_arg(a_front_transmittance);
  double v_front_reflectance_back = (double)number_arg(a_front_reflectance_back);
  double v_back_reflectance = (double)number_arg(a_back_reflectance);
  double v_back_transmittance = (double)number_arg(a_back_transmittance);
  double v_internal = (double)number_arg(a_internal);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cascade_transmittance(v_front_transmittance, v_front_reflectance_back, v_back_reflectance, v_back_transmittance, v_internal, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_cascade_transmittance(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  double ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cascade_transmittance_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 5) : R_NilValue);
}

static SEXP w_cascade_transmittance_f32(SEXP a_front_transmittance, SEXP a_front_reflectance_back, SEXP a_back_reflectance, SEXP a_back_transmittance, SEXP a_internal) {
  float v_front_transmittance = (float)number_arg(a_front_transmittance);
  float v_front_reflectance_back = (float)number_arg(a_front_reflectance_back);
  float v_back_reflectance = (float)number_arg(a_back_reflectance);
  float v_back_transmittance = (float)number_arg(a_back_transmittance);
  float v_internal = (float)number_arg(a_internal);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cascade_transmittance_f32(v_front_transmittance, v_front_reflectance_back, v_back_reflectance, v_back_transmittance, v_internal, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_cascade_transmittance_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  float fn[5], fs[5], fc[25];
  for (int i = 0; i < 5; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 25; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cascade_transmittance_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[5];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 5; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 5) : R_NilValue);
}

static SEXP w_slab_reflectance(SEXP a_polarization, SEXP a_ambient, SEXP a_slab, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer v_slab; one_layer_d(a_slab, &v_slab);
  double v_exit = (double)number_arg(a_exit);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_slab_reflectance(v_polarization, v_ambient, &v_slab, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_slab_reflectance(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  double ov[1] = {0}, os[1] = {0}, gr[7] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_slab_reflectance_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 7) : R_NilValue);
}

static SEXP w_slab_reflectance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_slab, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 v_slab; one_layer_f(a_slab, &v_slab);
  float v_exit = (float)number_arg(a_exit);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_slab_reflectance_f32(v_polarization, v_ambient, &v_slab, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_slab_reflectance_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  float fn[7], fs[7], fc[49];
  for (int i = 0; i < 7; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 49; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[7] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_slab_reflectance_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[7];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 7; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 7) : R_NilValue);
}

static SEXP w_slab_transmittance(SEXP a_polarization, SEXP a_ambient, SEXP a_slab, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer v_slab; one_layer_d(a_slab, &v_slab);
  double v_exit = (double)number_arg(a_exit);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_slab_transmittance(v_polarization, v_ambient, &v_slab, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_slab_transmittance(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  double ov[1] = {0}, os[1] = {0}, gr[7] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_slab_transmittance_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 7) : R_NilValue);
}

static SEXP w_slab_transmittance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_slab, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 v_slab; one_layer_f(a_slab, &v_slab);
  float v_exit = (float)number_arg(a_exit);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_slab_transmittance_f32(v_polarization, v_ambient, &v_slab, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_slab_transmittance_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  float fn[7], fs[7], fc[49];
  for (int i = 0; i < 7; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 49; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[7] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_slab_transmittance_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[7];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 7; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 7) : R_NilValue);
}

static SEXP w_pseudo_dielectric(SEXP a_r_p, SEXP a_r_s, SEXP a_ambient, SEXP a_angle) {
  rm_thinfilm_complex v_r_p; one_complex_d(a_r_p, &v_r_p);
  rm_thinfilm_complex v_r_s; one_complex_d(a_r_s, &v_r_s);
  double v_ambient = (double)number_arg(a_ambient);
  double v_angle = (double)number_arg(a_angle);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_pseudo_dielectric(&v_r_p, &v_r_s, v_ambient, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_pseudo_dielectric(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 6);
  const double *ds = prop_vec(a_std_dev, 6);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 36);
  double ov[2] = {0}, os[2] = {0}, gr[12] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_pseudo_dielectric_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 6) : R_NilValue);
}

static SEXP w_pseudo_dielectric_f32(SEXP a_r_p, SEXP a_r_s, SEXP a_ambient, SEXP a_angle) {
  rm_thinfilm_complex_f32 v_r_p; one_complex_f(a_r_p, &v_r_p);
  rm_thinfilm_complex_f32 v_r_s; one_complex_f(a_r_s, &v_r_s);
  float v_ambient = (float)number_arg(a_ambient);
  float v_angle = (float)number_arg(a_angle);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_pseudo_dielectric_f32(&v_r_p, &v_r_s, v_ambient, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_pseudo_dielectric_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 6);
  const double *ds = prop_vec(a_std_dev, 6);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 36);
  float fn[6], fs[6], fc[36];
  for (int i = 0; i < 6; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 36; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[12] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_pseudo_dielectric_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[12];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 12; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 6) : R_NilValue);
}

static SEXP w_quarter_wave_thickness(SEXP a_index, SEXP a_wavelength, SEXP a_tangential_index) {
  double v_index = (double)number_arg(a_index);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_quarter_wave_thickness(v_index, v_wavelength, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_quarter_wave_thickness(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  double ov[1] = {0}, os[1] = {0}, gr[3] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_quarter_wave_thickness_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 3) : R_NilValue);
}

static SEXP w_quarter_wave_thickness_f32(SEXP a_index, SEXP a_wavelength, SEXP a_tangential_index) {
  float v_index = (float)number_arg(a_index);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_quarter_wave_thickness_f32(v_index, v_wavelength, v_tangential_index, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_quarter_wave_thickness_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  float fn[3], fs[3], fc[9];
  for (int i = 0; i < 3; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 9; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[3] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_quarter_wave_thickness_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[3];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 3; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 3) : R_NilValue);
}

static SEXP w_bragg_reflectance(SEXP a_high, SEXP a_low, SEXP a_pairs, SEXP a_ambient, SEXP a_substrate) {
  double v_high = (double)number_arg(a_high);
  double v_low = (double)number_arg(a_low);
  uint32_t v_pairs = (uint32_t)integer_arg(a_pairs, 4294967295.0);
  double v_ambient = (double)number_arg(a_ambient);
  double v_substrate = (double)number_arg(a_substrate);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_bragg_reflectance(v_high, v_low, v_pairs, v_ambient, v_substrate, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_bragg_reflectance(SEXP a_pairs, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  uint32_t v_pairs = (uint32_t)integer_arg(a_pairs, 4294967295.0);
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  double ov[1] = {0}, os[1] = {0}, gr[4] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_bragg_reflectance_propagate(v_pairs, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 4) : R_NilValue);
}

static SEXP w_bragg_reflectance_f32(SEXP a_high, SEXP a_low, SEXP a_pairs, SEXP a_ambient, SEXP a_substrate) {
  float v_high = (float)number_arg(a_high);
  float v_low = (float)number_arg(a_low);
  uint32_t v_pairs = (uint32_t)integer_arg(a_pairs, 4294967295.0);
  float v_ambient = (float)number_arg(a_ambient);
  float v_substrate = (float)number_arg(a_substrate);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_bragg_reflectance_f32(v_high, v_low, v_pairs, v_ambient, v_substrate, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_bragg_reflectance_f32(SEXP a_pairs, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  uint32_t v_pairs = (uint32_t)integer_arg(a_pairs, 4294967295.0);
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  float fn[4], fs[4], fc[16];
  for (int i = 0; i < 4; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 16; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[4] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_bragg_reflectance_propagate_f32(v_pairs, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[4];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 4; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 4) : R_NilValue);
}

static SEXP w_bragg_bandwidth(SEXP a_high, SEXP a_low) {
  double v_high = (double)number_arg(a_high);
  double v_low = (double)number_arg(a_low);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_bragg_bandwidth(v_high, v_low, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_bragg_bandwidth(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  double ov[1] = {0}, os[1] = {0}, gr[2] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_bragg_bandwidth_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 2) : R_NilValue);
}

static SEXP w_bragg_bandwidth_f32(SEXP a_high, SEXP a_low) {
  float v_high = (float)number_arg(a_high);
  float v_low = (float)number_arg(a_low);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_bragg_bandwidth_f32(v_high, v_low, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_bragg_bandwidth_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  float fn[2], fs[2], fc[4];
  for (int i = 0; i < 2; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 4; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[2] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_bragg_bandwidth_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[2];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 2; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 2) : R_NilValue);
}

static SEXP w_ellipsometric_angles(SEXP a_r_p, SEXP a_r_s) {
  rm_thinfilm_complex v_r_p; one_complex_d(a_r_p, &v_r_p);
  rm_thinfilm_complex v_r_s; one_complex_d(a_r_s, &v_r_s);
  double out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ellipsometric_angles(&v_r_p, &v_r_s, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 2) : R_NilValue);
}

static SEXP u_ellipsometric_angles(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  double ov[2] = {0}, os[2] = {0}, gr[8] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ellipsometric_angles_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 4) : R_NilValue);
}

static SEXP w_ellipsometric_angles_f32(SEXP a_r_p, SEXP a_r_s) {
  rm_thinfilm_complex_f32 v_r_p; one_complex_f(a_r_p, &v_r_p);
  rm_thinfilm_complex_f32 v_r_s; one_complex_f(a_r_s, &v_r_s);
  float out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ellipsometric_angles_f32(&v_r_p, &v_r_s, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 2) : R_NilValue);
}

static SEXP u_ellipsometric_angles_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  float fn[4], fs[4], fc[16];
  for (int i = 0; i < 4; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 16; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[8] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ellipsometric_angles_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[8];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 8; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 4) : R_NilValue);
}

static SEXP w_chromaticity(SEXP a_xyz) {
  double v_xyz[3]; vec3_d(a_xyz, v_xyz);
  double out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_chromaticity(v_xyz, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 2) : R_NilValue);
}

static SEXP w_chromaticity_f32(SEXP a_xyz) {
  float v_xyz[3]; vec3_f(a_xyz, v_xyz);
  float out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_chromaticity_f32(v_xyz, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 2) : R_NilValue);
}

static SEXP w_cielab(SEXP a_xyz, SEXP a_white) {
  double v_xyz[3]; vec3_d(a_xyz, v_xyz);
  double v_white[3]; vec3_d(a_white, v_white);
  double out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cielab(v_xyz, v_white, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 3) : R_NilValue);
}

static SEXP w_cielab_f32(SEXP a_xyz, SEXP a_white) {
  float v_xyz[3]; vec3_f(a_xyz, v_xyz);
  float v_white[3]; vec3_f(a_white, v_white);
  float out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cielab_f32(v_xyz, v_white, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 3) : R_NilValue);
}

static SEXP w_stack_reflection(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_reflection(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP w_stack_reflection_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_reflection_f32(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP w_stack_transmission(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_transmission(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP w_stack_transmission_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_transmission_f32(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP w_stack_reflectance(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_reflectance(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_reflectance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_reflectance_f32(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_transmittance(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_transmittance(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_transmittance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_transmittance_f32(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_absorptance(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_absorptance(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_absorptance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_absorptance_f32(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_tristimulus(SEXP a_spectrum, SEXP a_x_weights, SEXP a_y_weights, SEXP a_z_weights) {
  const double *v_spectrum = real_vec_d(a_spectrum);
  const double *v_x_weights = real_vec_d(a_x_weights);
  const double *v_y_weights = real_vec_d(a_y_weights);
  const double *v_z_weights = real_vec_d(a_z_weights);
  size_t len = spec_len(a_spectrum, a_x_weights, a_y_weights, a_z_weights);
  double out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tristimulus(v_spectrum, v_x_weights, v_y_weights, v_z_weights, len, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 3) : R_NilValue);
}

static SEXP w_tristimulus_f32(SEXP a_spectrum, SEXP a_x_weights, SEXP a_y_weights, SEXP a_z_weights) {
  const float *v_spectrum = real_vec_f(a_spectrum);
  const float *v_x_weights = real_vec_f(a_x_weights);
  const float *v_y_weights = real_vec_f(a_y_weights);
  const float *v_z_weights = real_vec_f(a_z_weights);
  size_t len = spec_len(a_spectrum, a_x_weights, a_y_weights, a_z_weights);
  float out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tristimulus_f32(v_spectrum, v_x_weights, v_y_weights, v_z_weights, len, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 3) : R_NilValue);
}

static SEXP w_ideal_ar_index(SEXP a_ambient, SEXP a_substrate) {
  double v_ambient = (double)number_arg(a_ambient);
  double v_substrate = (double)number_arg(a_substrate);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ideal_ar_index(v_ambient, v_substrate, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_ideal_ar_index(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  double ov[1] = {0}, os[1] = {0}, gr[2] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ideal_ar_index_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 2) : R_NilValue);
}

static SEXP w_ideal_ar_index_f32(SEXP a_ambient, SEXP a_substrate) {
  float v_ambient = (float)number_arg(a_ambient);
  float v_substrate = (float)number_arg(a_substrate);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ideal_ar_index_f32(v_ambient, v_substrate, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_ideal_ar_index_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  float fn[2], fs[2], fc[4];
  for (int i = 0; i < 2; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 4; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[2] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ideal_ar_index_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[2];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 2; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 2) : R_NilValue);
}

static SEXP w_quarter_wave_ar_reflectance(SEXP a_ambient, SEXP a_film, SEXP a_substrate) {
  double v_ambient = (double)number_arg(a_ambient);
  double v_film = (double)number_arg(a_film);
  double v_substrate = (double)number_arg(a_substrate);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_quarter_wave_ar_reflectance(v_ambient, v_film, v_substrate, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_quarter_wave_ar_reflectance(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  double ov[1] = {0}, os[1] = {0}, gr[3] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_quarter_wave_ar_reflectance_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 3) : R_NilValue);
}

static SEXP w_quarter_wave_ar_reflectance_f32(SEXP a_ambient, SEXP a_film, SEXP a_substrate) {
  float v_ambient = (float)number_arg(a_ambient);
  float v_film = (float)number_arg(a_film);
  float v_substrate = (float)number_arg(a_substrate);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_quarter_wave_ar_reflectance_f32(v_ambient, v_film, v_substrate, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_quarter_wave_ar_reflectance_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  float fn[3], fs[3], fc[9];
  for (int i = 0; i < 3; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 9; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[3] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_quarter_wave_ar_reflectance_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[3];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 3; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 3) : R_NilValue);
}

static SEXP w_v_coat_thicknesses(SEXP a_ambient, SEXP a_outer, SEXP a_inner, SEXP a_substrate, SEXP a_wavelength) {
  double v_ambient = (double)number_arg(a_ambient);
  double v_outer = (double)number_arg(a_outer);
  double v_inner = (double)number_arg(a_inner);
  double v_substrate = (double)number_arg(a_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_v_coat_thicknesses(v_ambient, v_outer, v_inner, v_substrate, v_wavelength, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 2) : R_NilValue);
}

static SEXP u_v_coat_thicknesses(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  double ov[2] = {0}, os[2] = {0}, gr[10] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_v_coat_thicknesses_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 5) : R_NilValue);
}

static SEXP w_v_coat_thicknesses_f32(SEXP a_ambient, SEXP a_outer, SEXP a_inner, SEXP a_substrate, SEXP a_wavelength) {
  float v_ambient = (float)number_arg(a_ambient);
  float v_outer = (float)number_arg(a_outer);
  float v_inner = (float)number_arg(a_inner);
  float v_substrate = (float)number_arg(a_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_v_coat_thicknesses_f32(v_ambient, v_outer, v_inner, v_substrate, v_wavelength, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 2) : R_NilValue);
}

static SEXP u_v_coat_thicknesses_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  float fn[5], fs[5], fc[25];
  for (int i = 0; i < 5; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 25; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[10] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_v_coat_thicknesses_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[10];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 10; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 5) : R_NilValue);
}

static SEXP w_rho_from_angles(SEXP a_psi, SEXP a_delta) {
  double v_psi = (double)number_arg(a_psi);
  double v_delta = (double)number_arg(a_delta);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rho_from_angles(v_psi, v_delta, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_rho_from_angles(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  double ov[2] = {0}, os[2] = {0}, gr[4] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rho_from_angles_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 2) : R_NilValue);
}

static SEXP w_rho_from_angles_f32(SEXP a_psi, SEXP a_delta) {
  float v_psi = (float)number_arg(a_psi);
  float v_delta = (float)number_arg(a_delta);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rho_from_angles_f32(v_psi, v_delta, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_rho_from_angles_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  float fn[2], fs[2], fc[4];
  for (int i = 0; i < 2; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 4; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[4] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rho_from_angles_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[4];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 4; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 2) : R_NilValue);
}

static SEXP w_ellipsometric_nsc(SEXP a_psi, SEXP a_delta) {
  double v_psi = (double)number_arg(a_psi);
  double v_delta = (double)number_arg(a_delta);
  double out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ellipsometric_nsc(v_psi, v_delta, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 3) : R_NilValue);
}

static SEXP u_ellipsometric_nsc(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  double ov[3] = {0}, os[3] = {0}, gr[6] = {0};
  int32_t on[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ellipsometric_nsc_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 3, 2) : R_NilValue);
}

static SEXP w_ellipsometric_nsc_f32(SEXP a_psi, SEXP a_delta) {
  float v_psi = (float)number_arg(a_psi);
  float v_delta = (float)number_arg(a_delta);
  float out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ellipsometric_nsc_f32(v_psi, v_delta, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 3) : R_NilValue);
}

static SEXP u_ellipsometric_nsc_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 2);
  const double *ds = prop_vec(a_std_dev, 2);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 4);
  float fn[2], fs[2], fc[4];
  for (int i = 0; i < 2; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 4; i++) fc[i] = (float)dc[i];
  float ov[3] = {0}, os[3] = {0}, gr[6] = {0};
  int32_t on[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_ellipsometric_nsc_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[3], dos[3], dgr[6];
  for (int i = 0; i < 3; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 6; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 3, 2) : R_NilValue);
}

static SEXP w_pseudo_dielectric_from_angles(SEXP a_psi, SEXP a_delta, SEXP a_ambient, SEXP a_angle) {
  double v_psi = (double)number_arg(a_psi);
  double v_delta = (double)number_arg(a_delta);
  double v_ambient = (double)number_arg(a_ambient);
  double v_angle = (double)number_arg(a_angle);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_pseudo_dielectric_from_angles(v_psi, v_delta, v_ambient, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_pseudo_dielectric_from_angles(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  double ov[2] = {0}, os[2] = {0}, gr[8] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_pseudo_dielectric_from_angles_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 4) : R_NilValue);
}

static SEXP w_pseudo_dielectric_from_angles_f32(SEXP a_psi, SEXP a_delta, SEXP a_ambient, SEXP a_angle) {
  float v_psi = (float)number_arg(a_psi);
  float v_delta = (float)number_arg(a_delta);
  float v_ambient = (float)number_arg(a_ambient);
  float v_angle = (float)number_arg(a_angle);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_pseudo_dielectric_from_angles_f32(v_psi, v_delta, v_ambient, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_pseudo_dielectric_from_angles_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  float fn[4], fs[4], fc[16];
  for (int i = 0; i < 4; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 16; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[8] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_pseudo_dielectric_from_angles_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[8];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 8; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 4) : R_NilValue);
}

static SEXP w_incoherent_stack_reflectance(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  double v_exit = (double)number_arg(a_exit);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_incoherent_stack_reflectance(v_polarization, v_ambient, v_layers, n_layers, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_incoherent_stack_reflectance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  float v_exit = (float)number_arg(a_exit);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_incoherent_stack_reflectance_f32(v_polarization, v_ambient, v_layers, n_layers, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_incoherent_stack_transmittance(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  double v_exit = (double)number_arg(a_exit);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_incoherent_stack_transmittance(v_polarization, v_ambient, v_layers, n_layers, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_incoherent_stack_transmittance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  float v_exit = (float)number_arg(a_exit);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_incoherent_stack_transmittance_f32(v_polarization, v_ambient, v_layers, n_layers, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_incoherent_stack_absorptance(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  double v_exit = (double)number_arg(a_exit);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_incoherent_stack_absorptance(v_polarization, v_ambient, v_layers, n_layers, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_incoherent_stack_absorptance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_exit, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  float v_exit = (float)number_arg(a_exit);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_incoherent_stack_absorptance_f32(v_polarization, v_ambient, v_layers, n_layers, v_exit, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_layer_absorptance(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle, SEXP a_layer) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  size_t v_layer = (size_t)integer_arg(a_layer, 9007199254740992.0);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_layer_absorptance(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, v_layer, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_layer_absorptance_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle, SEXP a_layer) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  size_t v_layer = (size_t)integer_arg(a_layer, 9007199254740992.0);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_layer_absorptance_f32(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, v_layer, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_flux_at(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle, SEXP a_layer, SEXP a_depth) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  size_t v_layer = (size_t)integer_arg(a_layer, 9007199254740992.0);
  double v_depth = (double)number_arg(a_depth);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_flux_at(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, v_layer, v_depth, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_flux_at_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle, SEXP a_layer, SEXP a_depth) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  size_t v_layer = (size_t)integer_arg(a_layer, 9007199254740992.0);
  float v_depth = (float)number_arg(a_depth);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_flux_at_f32(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, v_layer, v_depth, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_absorption_density(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle, SEXP a_layer, SEXP a_depth) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  size_t v_layer = (size_t)integer_arg(a_layer, 9007199254740992.0);
  double v_depth = (double)number_arg(a_depth);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_absorption_density(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, v_layer, v_depth, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_absorption_density_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle, SEXP a_layer, SEXP a_depth) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  size_t v_layer = (size_t)integer_arg(a_layer, 9007199254740992.0);
  float v_depth = (float)number_arg(a_depth);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_absorption_density_f32(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, v_layer, v_depth, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_stack_layer_absorptances(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double *out = (double *)R_alloc(n_layers ? n_layers : 1, sizeof(double));
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_layer_absorptances(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, (int)n_layers) : R_NilValue);
}

static SEXP w_stack_layer_absorptances_f32(SEXP a_polarization, SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float *out = (float *)R_alloc(n_layers ? n_layers : 1, sizeof(float));
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_layer_absorptances_f32(v_polarization, v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, (int)n_layers) : R_NilValue);
}

static SEXP w_stack_ellipsometric_angles(SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer *v_layers; size_t n_layers = layer_list_d(a_layers, &v_layers);
  rm_thinfilm_complex v_substrate; one_complex_d(a_substrate, &v_substrate);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  double out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_ellipsometric_angles(v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 2) : R_NilValue);
}

static SEXP w_stack_ellipsometric_angles_f32(SEXP a_ambient, SEXP a_layers, SEXP a_substrate, SEXP a_wavelength, SEXP a_angle) {
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 *v_layers; size_t n_layers = layer_list_f(a_layers, &v_layers);
  rm_thinfilm_complex_f32 v_substrate; one_complex_f(a_substrate, &v_substrate);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  float out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_stack_ellipsometric_angles_f32(v_ambient, v_layers, n_layers, &v_substrate, v_wavelength, v_angle, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 2) : R_NilValue);
}

static SEXP w_tir_phase_shifts(SEXP a_incident, SEXP a_transmitted, SEXP a_angle) {
  double v_incident = (double)number_arg(a_incident);
  double v_transmitted = (double)number_arg(a_transmitted);
  double v_angle = (double)number_arg(a_angle);
  double out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tir_phase_shifts(v_incident, v_transmitted, v_angle, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 2) : R_NilValue);
}

static SEXP u_tir_phase_shifts(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  double ov[2] = {0}, os[2] = {0}, gr[6] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tir_phase_shifts_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 3) : R_NilValue);
}

static SEXP w_tir_phase_shifts_f32(SEXP a_incident, SEXP a_transmitted, SEXP a_angle) {
  float v_incident = (float)number_arg(a_incident);
  float v_transmitted = (float)number_arg(a_transmitted);
  float v_angle = (float)number_arg(a_angle);
  float out[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tir_phase_shifts_f32(v_incident, v_transmitted, v_angle, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 2) : R_NilValue);
}

static SEXP u_tir_phase_shifts_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  float fn[3], fs[3], fc[9];
  for (int i = 0; i < 3; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 9; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[6] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tir_phase_shifts_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[6];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 6; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 3) : R_NilValue);
}

static SEXP w_tir_phase_difference(SEXP a_incident, SEXP a_transmitted, SEXP a_angle) {
  double v_incident = (double)number_arg(a_incident);
  double v_transmitted = (double)number_arg(a_transmitted);
  double v_angle = (double)number_arg(a_angle);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tir_phase_difference(v_incident, v_transmitted, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_tir_phase_difference(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  double ov[1] = {0}, os[1] = {0}, gr[3] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tir_phase_difference_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 3) : R_NilValue);
}

static SEXP w_tir_phase_difference_f32(SEXP a_incident, SEXP a_transmitted, SEXP a_angle) {
  float v_incident = (float)number_arg(a_incident);
  float v_transmitted = (float)number_arg(a_transmitted);
  float v_angle = (float)number_arg(a_angle);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tir_phase_difference_f32(v_incident, v_transmitted, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_tir_phase_difference_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 3);
  const double *ds = prop_vec(a_std_dev, 3);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 9);
  float fn[3], fs[3], fc[9];
  for (int i = 0; i < 3; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 9; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[3] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_tir_phase_difference_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[3];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 3; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 3) : R_NilValue);
}

static SEXP w_penetration_depth(SEXP a_incident, SEXP a_transmitted, SEXP a_angle, SEXP a_wavelength) {
  double v_incident = (double)number_arg(a_incident);
  double v_transmitted = (double)number_arg(a_transmitted);
  double v_angle = (double)number_arg(a_angle);
  double v_wavelength = (double)number_arg(a_wavelength);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_penetration_depth(v_incident, v_transmitted, v_angle, v_wavelength, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_penetration_depth(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  double ov[1] = {0}, os[1] = {0}, gr[4] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_penetration_depth_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 4) : R_NilValue);
}

static SEXP w_penetration_depth_f32(SEXP a_incident, SEXP a_transmitted, SEXP a_angle, SEXP a_wavelength) {
  float v_incident = (float)number_arg(a_incident);
  float v_transmitted = (float)number_arg(a_transmitted);
  float v_angle = (float)number_arg(a_angle);
  float v_wavelength = (float)number_arg(a_wavelength);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_penetration_depth_f32(v_incident, v_transmitted, v_angle, v_wavelength, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_penetration_depth_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  float fn[4], fs[4], fc[16];
  for (int i = 0; i < 4; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 16; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[4] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_penetration_depth_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[4];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 4; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 4) : R_NilValue);
}

static SEXP w_xyz_from_cielab(SEXP a_lab, SEXP a_white) {
  double v_lab[3]; vec3_d(a_lab, v_lab);
  double v_white[3]; vec3_d(a_white, v_white);
  double out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_xyz_from_cielab(v_lab, v_white, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 3) : R_NilValue);
}

static SEXP w_xyz_from_cielab_f32(SEXP a_lab, SEXP a_white) {
  float v_lab[3]; vec3_f(a_lab, v_lab);
  float v_white[3]; vec3_f(a_white, v_white);
  float out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_xyz_from_cielab_f32(v_lab, v_white, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 3) : R_NilValue);
}

static SEXP w_cielch(SEXP a_lab) {
  double v_lab[3]; vec3_d(a_lab, v_lab);
  double out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cielch(v_lab, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_d(out, 3) : R_NilValue);
}

static SEXP w_cielch_f32(SEXP a_lab) {
  float v_lab[3]; vec3_f(a_lab, v_lab);
  float out[3] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_cielch_f32(v_lab, out, &detail);
  return finish(status, &detail, status == 0 ? mk_vector_f(out, 3) : R_NilValue);
}

static SEXP w_delta_e76(SEXP a_lab1, SEXP a_lab2) {
  double v_lab1[3]; vec3_d(a_lab1, v_lab1);
  double v_lab2[3]; vec3_d(a_lab2, v_lab2);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_delta_e76(v_lab1, v_lab2, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_delta_e76_f32(SEXP a_lab1, SEXP a_lab2) {
  float v_lab1[3]; vec3_f(a_lab1, v_lab1);
  float v_lab2[3]; vec3_f(a_lab2, v_lab2);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_delta_e76_f32(v_lab1, v_lab2, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_delta_e2000(SEXP a_lab1, SEXP a_lab2) {
  double v_lab1[3]; vec3_d(a_lab1, v_lab1);
  double v_lab2[3]; vec3_d(a_lab2, v_lab2);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_delta_e2000(v_lab1, v_lab2, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_delta_e2000_f32(SEXP a_lab1, SEXP a_lab2) {
  float v_lab1[3]; vec3_f(a_lab1, v_lab1);
  float v_lab2[3]; vec3_f(a_lab2, v_lab2);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_delta_e2000_f32(v_lab1, v_lab2, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP w_rough_reflection(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index, SEXP a_wavelength, SEXP a_roughness) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex v_incident; one_complex_d(a_incident, &v_incident);
  rm_thinfilm_complex v_transmitted; one_complex_d(a_transmitted, &v_transmitted);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_roughness = (double)number_arg(a_roughness);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_reflection(v_polarization, &v_incident, &v_transmitted, v_tangential_index, v_wavelength, v_roughness, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_rough_reflection(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  double ov[2] = {0}, os[2] = {0}, gr[14] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_reflection_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 7) : R_NilValue);
}

static SEXP w_rough_reflection_f32(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index, SEXP a_wavelength, SEXP a_roughness) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex_f32 v_incident; one_complex_f(a_incident, &v_incident);
  rm_thinfilm_complex_f32 v_transmitted; one_complex_f(a_transmitted, &v_transmitted);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_roughness = (float)number_arg(a_roughness);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_reflection_f32(v_polarization, &v_incident, &v_transmitted, v_tangential_index, v_wavelength, v_roughness, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_rough_reflection_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  float fn[7], fs[7], fc[49];
  for (int i = 0; i < 7; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 49; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[14] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_reflection_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[14];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 14; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 7) : R_NilValue);
}

static SEXP w_debye_waller_reflection(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index, SEXP a_wavelength, SEXP a_roughness) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex v_incident; one_complex_d(a_incident, &v_incident);
  rm_thinfilm_complex v_transmitted; one_complex_d(a_transmitted, &v_transmitted);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_roughness = (double)number_arg(a_roughness);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_debye_waller_reflection(v_polarization, &v_incident, &v_transmitted, v_tangential_index, v_wavelength, v_roughness, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_debye_waller_reflection(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  double ov[2] = {0}, os[2] = {0}, gr[14] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_debye_waller_reflection_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 7) : R_NilValue);
}

static SEXP w_debye_waller_reflection_f32(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index, SEXP a_wavelength, SEXP a_roughness) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex_f32 v_incident; one_complex_f(a_incident, &v_incident);
  rm_thinfilm_complex_f32 v_transmitted; one_complex_f(a_transmitted, &v_transmitted);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_roughness = (float)number_arg(a_roughness);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_debye_waller_reflection_f32(v_polarization, &v_incident, &v_transmitted, v_tangential_index, v_wavelength, v_roughness, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_debye_waller_reflection_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  float fn[7], fs[7], fc[49];
  for (int i = 0; i < 7; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 49; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[14] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_debye_waller_reflection_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[14];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 14; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 7) : R_NilValue);
}

static SEXP w_rough_transmission(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index, SEXP a_wavelength, SEXP a_roughness) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex v_incident; one_complex_d(a_incident, &v_incident);
  rm_thinfilm_complex v_transmitted; one_complex_d(a_transmitted, &v_transmitted);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_roughness = (double)number_arg(a_roughness);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_transmission(v_polarization, &v_incident, &v_transmitted, v_tangential_index, v_wavelength, v_roughness, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_rough_transmission(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  double ov[2] = {0}, os[2] = {0}, gr[14] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_transmission_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 7) : R_NilValue);
}

static SEXP w_rough_transmission_f32(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index, SEXP a_wavelength, SEXP a_roughness) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex_f32 v_incident; one_complex_f(a_incident, &v_incident);
  rm_thinfilm_complex_f32 v_transmitted; one_complex_f(a_transmitted, &v_transmitted);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_roughness = (float)number_arg(a_roughness);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_transmission_f32(v_polarization, &v_incident, &v_transmitted, v_tangential_index, v_wavelength, v_roughness, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_rough_transmission_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  float fn[7], fs[7], fc[49];
  for (int i = 0; i < 7; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 49; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[14] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_transmission_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[14];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 14; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 7) : R_NilValue);
}

static SEXP w_rough_interface_reflectance(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index, SEXP a_wavelength, SEXP a_roughness) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex v_incident; one_complex_d(a_incident, &v_incident);
  rm_thinfilm_complex v_transmitted; one_complex_d(a_transmitted, &v_transmitted);
  double v_tangential_index = (double)number_arg(a_tangential_index);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_roughness = (double)number_arg(a_roughness);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_interface_reflectance(v_polarization, &v_incident, &v_transmitted, v_tangential_index, v_wavelength, v_roughness, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_rough_interface_reflectance(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  double ov[1] = {0}, os[1] = {0}, gr[7] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_interface_reflectance_propagate(v_polarization, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 7) : R_NilValue);
}

static SEXP w_rough_interface_reflectance_f32(SEXP a_polarization, SEXP a_incident, SEXP a_transmitted, SEXP a_tangential_index, SEXP a_wavelength, SEXP a_roughness) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  rm_thinfilm_complex_f32 v_incident; one_complex_f(a_incident, &v_incident);
  rm_thinfilm_complex_f32 v_transmitted; one_complex_f(a_transmitted, &v_transmitted);
  float v_tangential_index = (float)number_arg(a_tangential_index);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_roughness = (float)number_arg(a_roughness);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_interface_reflectance_f32(v_polarization, &v_incident, &v_transmitted, v_tangential_index, v_wavelength, v_roughness, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_rough_interface_reflectance_f32(SEXP a_polarization, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  int32_t v_polarization = (int32_t)integer_arg(a_polarization, 2147483647.0);
  const double *dn = prop_vec(a_nominal, 7);
  const double *ds = prop_vec(a_std_dev, 7);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 49);
  float fn[7], fs[7], fc[49];
  for (int i = 0; i < 7; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 49; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[7] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_rough_interface_reflectance_propagate_f32(v_polarization, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[7];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 7; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 7) : R_NilValue);
}

static SEXP w_film_phase_thickness(SEXP a_ambient, SEXP a_film, SEXP a_wavelength, SEXP a_angle) {
  double v_ambient = (double)number_arg(a_ambient);
  rm_thinfilm_layer v_film; one_layer_d(a_film, &v_film);
  double v_wavelength = (double)number_arg(a_wavelength);
  double v_angle = (double)number_arg(a_angle);
  rm_thinfilm_complex out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_phase_thickness(v_ambient, &v_film, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_film_phase_thickness(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 6);
  const double *ds = prop_vec(a_std_dev, 6);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 36);
  double ov[2] = {0}, os[2] = {0}, gr[12] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_phase_thickness_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 2, 6) : R_NilValue);
}

static SEXP w_film_phase_thickness_f32(SEXP a_ambient, SEXP a_film, SEXP a_wavelength, SEXP a_angle) {
  float v_ambient = (float)number_arg(a_ambient);
  rm_thinfilm_layer_f32 v_film; one_layer_f(a_film, &v_film);
  float v_wavelength = (float)number_arg(a_wavelength);
  float v_angle = (float)number_arg(a_angle);
  rm_thinfilm_complex_f32 out = {0, 0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_phase_thickness_f32(v_ambient, &v_film, v_wavelength, v_angle, &out, &detail);
  return finish(status, &detail, status == 0 ? mk_complex(out.re, out.im) : R_NilValue);
}

static SEXP u_film_phase_thickness_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 6);
  const double *ds = prop_vec(a_std_dev, 6);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 36);
  float fn[6], fs[6], fc[36];
  for (int i = 0; i < 6; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 36; i++) fc[i] = (float)dc[i];
  float ov[2] = {0}, os[2] = {0}, gr[12] = {0};
  int32_t on[2] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_phase_thickness_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[2], dos[2], dgr[12];
  for (int i = 0; i < 2; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 12; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 2, 6) : R_NilValue);
}

static SEXP w_film_extremum_wavelength(SEXP a_ambient, SEXP a_film_index, SEXP a_thickness, SEXP a_angle, SEXP a_order) {
  double v_ambient = (double)number_arg(a_ambient);
  double v_film_index = (double)number_arg(a_film_index);
  double v_thickness = (double)number_arg(a_thickness);
  double v_angle = (double)number_arg(a_angle);
  double v_order = (double)number_arg(a_order);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_extremum_wavelength(v_ambient, v_film_index, v_thickness, v_angle, v_order, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_film_extremum_wavelength(SEXP a_order, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  double v_order = (double)number_arg(a_order);
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  double ov[1] = {0}, os[1] = {0}, gr[4] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_extremum_wavelength_propagate(v_order, dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 4) : R_NilValue);
}

static SEXP w_film_extremum_wavelength_f32(SEXP a_ambient, SEXP a_film_index, SEXP a_thickness, SEXP a_angle, SEXP a_order) {
  float v_ambient = (float)number_arg(a_ambient);
  float v_film_index = (float)number_arg(a_film_index);
  float v_thickness = (float)number_arg(a_thickness);
  float v_angle = (float)number_arg(a_angle);
  float v_order = (float)number_arg(a_order);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_extremum_wavelength_f32(v_ambient, v_film_index, v_thickness, v_angle, v_order, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_film_extremum_wavelength_f32(SEXP a_order, SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  float v_order = (float)number_arg(a_order);
  const double *dn = prop_vec(a_nominal, 4);
  const double *ds = prop_vec(a_std_dev, 4);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 16);
  float fn[4], fs[4], fc[16];
  for (int i = 0; i < 4; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 16; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[4] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_extremum_wavelength_propagate_f32(v_order, fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[4];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 4; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 4) : R_NilValue);
}

static SEXP w_film_thickness_from_fringes(SEXP a_ambient, SEXP a_film_index, SEXP a_angle, SEXP a_wavelength_1, SEXP a_wavelength_2) {
  double v_ambient = (double)number_arg(a_ambient);
  double v_film_index = (double)number_arg(a_film_index);
  double v_angle = (double)number_arg(a_angle);
  double v_wavelength_1 = (double)number_arg(a_wavelength_1);
  double v_wavelength_2 = (double)number_arg(a_wavelength_2);
  double out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_thickness_from_fringes(v_ambient, v_film_index, v_angle, v_wavelength_1, v_wavelength_2, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_film_thickness_from_fringes(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  double ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_thickness_from_fringes_propagate(dn, ds, dc, ov, os, on, gr, &detail);
  return finish(status, &detail, status == 0 ? mk_u(ov, os, on, gr, 1, 5) : R_NilValue);
}

static SEXP w_film_thickness_from_fringes_f32(SEXP a_ambient, SEXP a_film_index, SEXP a_angle, SEXP a_wavelength_1, SEXP a_wavelength_2) {
  float v_ambient = (float)number_arg(a_ambient);
  float v_film_index = (float)number_arg(a_film_index);
  float v_angle = (float)number_arg(a_angle);
  float v_wavelength_1 = (float)number_arg(a_wavelength_1);
  float v_wavelength_2 = (float)number_arg(a_wavelength_2);
  float out = 0;
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_thickness_from_fringes_f32(v_ambient, v_film_index, v_angle, v_wavelength_1, v_wavelength_2, &out, &detail);
  return finish(status, &detail, status == 0 ? ScalarReal((double)out) : R_NilValue);
}

static SEXP u_film_thickness_from_fringes_f32(SEXP a_nominal, SEXP a_std_dev, SEXP a_correlation) {
  const double *dn = prop_vec(a_nominal, 5);
  const double *ds = prop_vec(a_std_dev, 5);
  const double *dc = a_correlation == R_NilValue ? NULL : prop_vec(a_correlation, 25);
  float fn[5], fs[5], fc[25];
  for (int i = 0; i < 5; i++) { fn[i] = (float)dn[i]; fs[i] = (float)ds[i]; }
  if (dc) for (int i = 0; i < 25; i++) fc[i] = (float)dc[i];
  float ov[1] = {0}, os[1] = {0}, gr[5] = {0};
  int32_t on[1] = {0};
  rm_thinfilm_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_thinfilm_film_thickness_from_fringes_propagate_f32(fn, fs, dc ? fc : NULL, ov, os, on, gr, &detail);
  double dov[1], dos[1], dgr[5];
  for (int i = 0; i < 1; i++) { dov[i] = ov[i]; dos[i] = os[i]; }
  for (int i = 0; i < 5; i++) dgr[i] = gr[i];
  return finish(status, &detail, status == 0 ? mk_u(dov, dos, on, dgr, 1, 5) : R_NilValue);
}

static const R_CallMethodDef call_methods[] = {
  {"normal_index", (DL_FUNC)&w_normal_index, 2},
  {"normal_index_f32", (DL_FUNC)&w_normal_index_f32, 2},
  {"fresnel_reflection", (DL_FUNC)&w_fresnel_reflection, 4},
  {"fresnel_reflection_f32", (DL_FUNC)&w_fresnel_reflection_f32, 4},
  {"fresnel_transmission", (DL_FUNC)&w_fresnel_transmission, 4},
  {"fresnel_transmission_f32", (DL_FUNC)&w_fresnel_transmission_f32, 4},
  {"interface_reflectance", (DL_FUNC)&w_interface_reflectance, 4},
  {"interface_reflectance_f32", (DL_FUNC)&w_interface_reflectance_f32, 4},
  {"interface_transmittance", (DL_FUNC)&w_interface_transmittance, 4},
  {"interface_transmittance_f32", (DL_FUNC)&w_interface_transmittance_f32, 4},
  {"brewster_angle", (DL_FUNC)&w_brewster_angle, 2},
  {"brewster_angle_f32", (DL_FUNC)&w_brewster_angle_f32, 2},
  {"critical_angle", (DL_FUNC)&w_critical_angle, 2},
  {"critical_angle_f32", (DL_FUNC)&w_critical_angle_f32, 2},
  {"refraction_angle", (DL_FUNC)&w_refraction_angle, 3},
  {"refraction_angle_f32", (DL_FUNC)&w_refraction_angle_f32, 3},
  {"film_reflection", (DL_FUNC)&w_film_reflection, 6},
  {"film_reflection_f32", (DL_FUNC)&w_film_reflection_f32, 6},
  {"film_transmission", (DL_FUNC)&w_film_transmission, 6},
  {"film_transmission_f32", (DL_FUNC)&w_film_transmission_f32, 6},
  {"film_reflectance", (DL_FUNC)&w_film_reflectance, 6},
  {"film_reflectance_f32", (DL_FUNC)&w_film_reflectance_f32, 6},
  {"film_transmittance", (DL_FUNC)&w_film_transmittance, 6},
  {"film_transmittance_f32", (DL_FUNC)&w_film_transmittance_f32, 6},
  {"internal_transmittance", (DL_FUNC)&w_internal_transmittance, 3},
  {"internal_transmittance_f32", (DL_FUNC)&w_internal_transmittance_f32, 3},
  {"cascade_reflectance", (DL_FUNC)&w_cascade_reflectance, 6},
  {"cascade_reflectance_f32", (DL_FUNC)&w_cascade_reflectance_f32, 6},
  {"cascade_transmittance", (DL_FUNC)&w_cascade_transmittance, 5},
  {"cascade_transmittance_f32", (DL_FUNC)&w_cascade_transmittance_f32, 5},
  {"slab_reflectance", (DL_FUNC)&w_slab_reflectance, 6},
  {"slab_reflectance_f32", (DL_FUNC)&w_slab_reflectance_f32, 6},
  {"slab_transmittance", (DL_FUNC)&w_slab_transmittance, 6},
  {"slab_transmittance_f32", (DL_FUNC)&w_slab_transmittance_f32, 6},
  {"pseudo_dielectric", (DL_FUNC)&w_pseudo_dielectric, 4},
  {"pseudo_dielectric_f32", (DL_FUNC)&w_pseudo_dielectric_f32, 4},
  {"quarter_wave_thickness", (DL_FUNC)&w_quarter_wave_thickness, 3},
  {"quarter_wave_thickness_f32", (DL_FUNC)&w_quarter_wave_thickness_f32, 3},
  {"bragg_reflectance", (DL_FUNC)&w_bragg_reflectance, 5},
  {"bragg_reflectance_f32", (DL_FUNC)&w_bragg_reflectance_f32, 5},
  {"bragg_bandwidth", (DL_FUNC)&w_bragg_bandwidth, 2},
  {"bragg_bandwidth_f32", (DL_FUNC)&w_bragg_bandwidth_f32, 2},
  {"ellipsometric_angles", (DL_FUNC)&w_ellipsometric_angles, 2},
  {"ellipsometric_angles_f32", (DL_FUNC)&w_ellipsometric_angles_f32, 2},
  {"chromaticity", (DL_FUNC)&w_chromaticity, 1},
  {"chromaticity_f32", (DL_FUNC)&w_chromaticity_f32, 1},
  {"cielab", (DL_FUNC)&w_cielab, 2},
  {"cielab_f32", (DL_FUNC)&w_cielab_f32, 2},
  {"stack_reflection", (DL_FUNC)&w_stack_reflection, 6},
  {"stack_reflection_f32", (DL_FUNC)&w_stack_reflection_f32, 6},
  {"stack_transmission", (DL_FUNC)&w_stack_transmission, 6},
  {"stack_transmission_f32", (DL_FUNC)&w_stack_transmission_f32, 6},
  {"stack_reflectance", (DL_FUNC)&w_stack_reflectance, 6},
  {"stack_reflectance_f32", (DL_FUNC)&w_stack_reflectance_f32, 6},
  {"stack_transmittance", (DL_FUNC)&w_stack_transmittance, 6},
  {"stack_transmittance_f32", (DL_FUNC)&w_stack_transmittance_f32, 6},
  {"stack_absorptance", (DL_FUNC)&w_stack_absorptance, 6},
  {"stack_absorptance_f32", (DL_FUNC)&w_stack_absorptance_f32, 6},
  {"tristimulus", (DL_FUNC)&w_tristimulus, 4},
  {"tristimulus_f32", (DL_FUNC)&w_tristimulus_f32, 4},
  {"ideal_ar_index", (DL_FUNC)&w_ideal_ar_index, 2},
  {"ideal_ar_index_f32", (DL_FUNC)&w_ideal_ar_index_f32, 2},
  {"quarter_wave_ar_reflectance", (DL_FUNC)&w_quarter_wave_ar_reflectance, 3},
  {"quarter_wave_ar_reflectance_f32", (DL_FUNC)&w_quarter_wave_ar_reflectance_f32, 3},
  {"v_coat_thicknesses", (DL_FUNC)&w_v_coat_thicknesses, 5},
  {"v_coat_thicknesses_f32", (DL_FUNC)&w_v_coat_thicknesses_f32, 5},
  {"rho_from_angles", (DL_FUNC)&w_rho_from_angles, 2},
  {"rho_from_angles_f32", (DL_FUNC)&w_rho_from_angles_f32, 2},
  {"ellipsometric_nsc", (DL_FUNC)&w_ellipsometric_nsc, 2},
  {"ellipsometric_nsc_f32", (DL_FUNC)&w_ellipsometric_nsc_f32, 2},
  {"pseudo_dielectric_from_angles", (DL_FUNC)&w_pseudo_dielectric_from_angles, 4},
  {"pseudo_dielectric_from_angles_f32", (DL_FUNC)&w_pseudo_dielectric_from_angles_f32, 4},
  {"incoherent_stack_reflectance", (DL_FUNC)&w_incoherent_stack_reflectance, 6},
  {"incoherent_stack_reflectance_f32", (DL_FUNC)&w_incoherent_stack_reflectance_f32, 6},
  {"incoherent_stack_transmittance", (DL_FUNC)&w_incoherent_stack_transmittance, 6},
  {"incoherent_stack_transmittance_f32", (DL_FUNC)&w_incoherent_stack_transmittance_f32, 6},
  {"incoherent_stack_absorptance", (DL_FUNC)&w_incoherent_stack_absorptance, 6},
  {"incoherent_stack_absorptance_f32", (DL_FUNC)&w_incoherent_stack_absorptance_f32, 6},
  {"stack_layer_absorptance", (DL_FUNC)&w_stack_layer_absorptance, 7},
  {"stack_layer_absorptance_f32", (DL_FUNC)&w_stack_layer_absorptance_f32, 7},
  {"stack_flux_at", (DL_FUNC)&w_stack_flux_at, 8},
  {"stack_flux_at_f32", (DL_FUNC)&w_stack_flux_at_f32, 8},
  {"stack_absorption_density", (DL_FUNC)&w_stack_absorption_density, 8},
  {"stack_absorption_density_f32", (DL_FUNC)&w_stack_absorption_density_f32, 8},
  {"stack_layer_absorptances", (DL_FUNC)&w_stack_layer_absorptances, 6},
  {"stack_layer_absorptances_f32", (DL_FUNC)&w_stack_layer_absorptances_f32, 6},
  {"stack_ellipsometric_angles", (DL_FUNC)&w_stack_ellipsometric_angles, 5},
  {"stack_ellipsometric_angles_f32", (DL_FUNC)&w_stack_ellipsometric_angles_f32, 5},
  {"tir_phase_shifts", (DL_FUNC)&w_tir_phase_shifts, 3},
  {"tir_phase_shifts_f32", (DL_FUNC)&w_tir_phase_shifts_f32, 3},
  {"tir_phase_difference", (DL_FUNC)&w_tir_phase_difference, 3},
  {"tir_phase_difference_f32", (DL_FUNC)&w_tir_phase_difference_f32, 3},
  {"penetration_depth", (DL_FUNC)&w_penetration_depth, 4},
  {"penetration_depth_f32", (DL_FUNC)&w_penetration_depth_f32, 4},
  {"xyz_from_cielab", (DL_FUNC)&w_xyz_from_cielab, 2},
  {"xyz_from_cielab_f32", (DL_FUNC)&w_xyz_from_cielab_f32, 2},
  {"cielch", (DL_FUNC)&w_cielch, 1},
  {"cielch_f32", (DL_FUNC)&w_cielch_f32, 1},
  {"delta_e76", (DL_FUNC)&w_delta_e76, 2},
  {"delta_e76_f32", (DL_FUNC)&w_delta_e76_f32, 2},
  {"delta_e2000", (DL_FUNC)&w_delta_e2000, 2},
  {"delta_e2000_f32", (DL_FUNC)&w_delta_e2000_f32, 2},
  {"rough_reflection", (DL_FUNC)&w_rough_reflection, 6},
  {"rough_reflection_f32", (DL_FUNC)&w_rough_reflection_f32, 6},
  {"debye_waller_reflection", (DL_FUNC)&w_debye_waller_reflection, 6},
  {"debye_waller_reflection_f32", (DL_FUNC)&w_debye_waller_reflection_f32, 6},
  {"rough_transmission", (DL_FUNC)&w_rough_transmission, 6},
  {"rough_transmission_f32", (DL_FUNC)&w_rough_transmission_f32, 6},
  {"rough_interface_reflectance", (DL_FUNC)&w_rough_interface_reflectance, 6},
  {"rough_interface_reflectance_f32", (DL_FUNC)&w_rough_interface_reflectance_f32, 6},
  {"film_phase_thickness", (DL_FUNC)&w_film_phase_thickness, 4},
  {"film_phase_thickness_f32", (DL_FUNC)&w_film_phase_thickness_f32, 4},
  {"film_extremum_wavelength", (DL_FUNC)&w_film_extremum_wavelength, 5},
  {"film_extremum_wavelength_f32", (DL_FUNC)&w_film_extremum_wavelength_f32, 5},
  {"film_thickness_from_fringes", (DL_FUNC)&w_film_thickness_from_fringes, 5},
  {"film_thickness_from_fringes_f32", (DL_FUNC)&w_film_thickness_from_fringes_f32, 5},
  {"normal_index_propagate", (DL_FUNC)&u_normal_index, 3},
  {"normal_index_f32_propagate", (DL_FUNC)&u_normal_index_f32, 3},
  {"fresnel_reflection_propagate", (DL_FUNC)&u_fresnel_reflection, 4},
  {"fresnel_reflection_f32_propagate", (DL_FUNC)&u_fresnel_reflection_f32, 4},
  {"fresnel_transmission_propagate", (DL_FUNC)&u_fresnel_transmission, 4},
  {"fresnel_transmission_f32_propagate", (DL_FUNC)&u_fresnel_transmission_f32, 4},
  {"interface_reflectance_propagate", (DL_FUNC)&u_interface_reflectance, 4},
  {"interface_reflectance_f32_propagate", (DL_FUNC)&u_interface_reflectance_f32, 4},
  {"interface_transmittance_propagate", (DL_FUNC)&u_interface_transmittance, 4},
  {"interface_transmittance_f32_propagate", (DL_FUNC)&u_interface_transmittance_f32, 4},
  {"brewster_angle_propagate", (DL_FUNC)&u_brewster_angle, 3},
  {"brewster_angle_f32_propagate", (DL_FUNC)&u_brewster_angle_f32, 3},
  {"critical_angle_propagate", (DL_FUNC)&u_critical_angle, 3},
  {"critical_angle_f32_propagate", (DL_FUNC)&u_critical_angle_f32, 3},
  {"refraction_angle_propagate", (DL_FUNC)&u_refraction_angle, 3},
  {"refraction_angle_f32_propagate", (DL_FUNC)&u_refraction_angle_f32, 3},
  {"film_reflection_propagate", (DL_FUNC)&u_film_reflection, 4},
  {"film_reflection_f32_propagate", (DL_FUNC)&u_film_reflection_f32, 4},
  {"film_transmission_propagate", (DL_FUNC)&u_film_transmission, 4},
  {"film_transmission_f32_propagate", (DL_FUNC)&u_film_transmission_f32, 4},
  {"film_reflectance_propagate", (DL_FUNC)&u_film_reflectance, 4},
  {"film_reflectance_f32_propagate", (DL_FUNC)&u_film_reflectance_f32, 4},
  {"film_transmittance_propagate", (DL_FUNC)&u_film_transmittance, 4},
  {"film_transmittance_f32_propagate", (DL_FUNC)&u_film_transmittance_f32, 4},
  {"internal_transmittance_propagate", (DL_FUNC)&u_internal_transmittance, 3},
  {"internal_transmittance_f32_propagate", (DL_FUNC)&u_internal_transmittance_f32, 3},
  {"cascade_reflectance_propagate", (DL_FUNC)&u_cascade_reflectance, 3},
  {"cascade_reflectance_f32_propagate", (DL_FUNC)&u_cascade_reflectance_f32, 3},
  {"cascade_transmittance_propagate", (DL_FUNC)&u_cascade_transmittance, 3},
  {"cascade_transmittance_f32_propagate", (DL_FUNC)&u_cascade_transmittance_f32, 3},
  {"slab_reflectance_propagate", (DL_FUNC)&u_slab_reflectance, 4},
  {"slab_reflectance_f32_propagate", (DL_FUNC)&u_slab_reflectance_f32, 4},
  {"slab_transmittance_propagate", (DL_FUNC)&u_slab_transmittance, 4},
  {"slab_transmittance_f32_propagate", (DL_FUNC)&u_slab_transmittance_f32, 4},
  {"pseudo_dielectric_propagate", (DL_FUNC)&u_pseudo_dielectric, 3},
  {"pseudo_dielectric_f32_propagate", (DL_FUNC)&u_pseudo_dielectric_f32, 3},
  {"quarter_wave_thickness_propagate", (DL_FUNC)&u_quarter_wave_thickness, 3},
  {"quarter_wave_thickness_f32_propagate", (DL_FUNC)&u_quarter_wave_thickness_f32, 3},
  {"bragg_reflectance_propagate", (DL_FUNC)&u_bragg_reflectance, 4},
  {"bragg_reflectance_f32_propagate", (DL_FUNC)&u_bragg_reflectance_f32, 4},
  {"bragg_bandwidth_propagate", (DL_FUNC)&u_bragg_bandwidth, 3},
  {"bragg_bandwidth_f32_propagate", (DL_FUNC)&u_bragg_bandwidth_f32, 3},
  {"ellipsometric_angles_propagate", (DL_FUNC)&u_ellipsometric_angles, 3},
  {"ellipsometric_angles_f32_propagate", (DL_FUNC)&u_ellipsometric_angles_f32, 3},
  {"ideal_ar_index_propagate", (DL_FUNC)&u_ideal_ar_index, 3},
  {"ideal_ar_index_f32_propagate", (DL_FUNC)&u_ideal_ar_index_f32, 3},
  {"quarter_wave_ar_reflectance_propagate", (DL_FUNC)&u_quarter_wave_ar_reflectance, 3},
  {"quarter_wave_ar_reflectance_f32_propagate", (DL_FUNC)&u_quarter_wave_ar_reflectance_f32, 3},
  {"v_coat_thicknesses_propagate", (DL_FUNC)&u_v_coat_thicknesses, 3},
  {"v_coat_thicknesses_f32_propagate", (DL_FUNC)&u_v_coat_thicknesses_f32, 3},
  {"rho_from_angles_propagate", (DL_FUNC)&u_rho_from_angles, 3},
  {"rho_from_angles_f32_propagate", (DL_FUNC)&u_rho_from_angles_f32, 3},
  {"ellipsometric_nsc_propagate", (DL_FUNC)&u_ellipsometric_nsc, 3},
  {"ellipsometric_nsc_f32_propagate", (DL_FUNC)&u_ellipsometric_nsc_f32, 3},
  {"pseudo_dielectric_from_angles_propagate", (DL_FUNC)&u_pseudo_dielectric_from_angles, 3},
  {"pseudo_dielectric_from_angles_f32_propagate", (DL_FUNC)&u_pseudo_dielectric_from_angles_f32, 3},
  {"tir_phase_shifts_propagate", (DL_FUNC)&u_tir_phase_shifts, 3},
  {"tir_phase_shifts_f32_propagate", (DL_FUNC)&u_tir_phase_shifts_f32, 3},
  {"tir_phase_difference_propagate", (DL_FUNC)&u_tir_phase_difference, 3},
  {"tir_phase_difference_f32_propagate", (DL_FUNC)&u_tir_phase_difference_f32, 3},
  {"penetration_depth_propagate", (DL_FUNC)&u_penetration_depth, 3},
  {"penetration_depth_f32_propagate", (DL_FUNC)&u_penetration_depth_f32, 3},
  {"rough_reflection_propagate", (DL_FUNC)&u_rough_reflection, 4},
  {"rough_reflection_f32_propagate", (DL_FUNC)&u_rough_reflection_f32, 4},
  {"debye_waller_reflection_propagate", (DL_FUNC)&u_debye_waller_reflection, 4},
  {"debye_waller_reflection_f32_propagate", (DL_FUNC)&u_debye_waller_reflection_f32, 4},
  {"rough_transmission_propagate", (DL_FUNC)&u_rough_transmission, 4},
  {"rough_transmission_f32_propagate", (DL_FUNC)&u_rough_transmission_f32, 4},
  {"rough_interface_reflectance_propagate", (DL_FUNC)&u_rough_interface_reflectance, 4},
  {"rough_interface_reflectance_f32_propagate", (DL_FUNC)&u_rough_interface_reflectance_f32, 4},
  {"film_phase_thickness_propagate", (DL_FUNC)&u_film_phase_thickness, 3},
  {"film_phase_thickness_f32_propagate", (DL_FUNC)&u_film_phase_thickness_f32, 3},
  {"film_extremum_wavelength_propagate", (DL_FUNC)&u_film_extremum_wavelength, 4},
  {"film_extremum_wavelength_f32_propagate", (DL_FUNC)&u_film_extremum_wavelength_f32, 4},
  {"film_thickness_from_fringes_propagate", (DL_FUNC)&u_film_thickness_from_fringes, 3},
  {"film_thickness_from_fringes_f32_propagate", (DL_FUNC)&u_film_thickness_from_fringes_f32, 3},
  {"thinfilm_version", (DL_FUNC)&w_version, 0},
  {"error_kind_name", (DL_FUNC)&w_error_kind_name, 1},
  {"uncertain_note_text", (DL_FUNC)&w_note_text, 1},
  {NULL, NULL, 0}
};

void R_init_ricemaththinfilm(DllInfo *dll) {
  R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
