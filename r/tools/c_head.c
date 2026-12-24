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

