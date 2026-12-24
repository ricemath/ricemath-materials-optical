/* .Call wrappers of the R package. Every call goes to the C library of capi/. */
#include <math.h>
#include <stdint.h>
#include <string.h>

#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>

#include "ricemath_materials_optical_uncertain.h"

typedef RmMaterialsopticalErrorDetail Detail;
typedef struct {
  double *v;
  size_t len;
} Out;
typedef int32_t (*Wrap)(const double *a, size_t na, Out *o, Detail *d);
typedef union {
  double v[3];
  RmMaterialsopticalComplex c;
} Res;

#define BAD_CALL 100

/* A malformed argument list: the status 100 and the field "arguments". */
static int32_t bad(Detail *d) {
  memset(d, 0, sizeof *d);
  d->code = BAD_CALL;
  strcpy(d->field, "arguments");
  strcpy(d->reason, "wrong argument list");
  return BAD_CALL;
}

static double *give(Out *o, size_t n) {
  o->v = (double *)R_alloc(n > 0 ? n : 1, sizeof(double));
  o->len = n;
  return o->v;
}

static int32_t finish(Out *o, int32_t s, const void *r, size_t n) {
  if (s == 0 && n > 0) {
    memcpy(give(o, n), r, n * sizeof(double));
  } else {
    give(o, 0);
  }
  return s;
}

#define H1 a[0]
#define H2 a[0], a[1]
#define H3 a[0], a[1], a[2]
#define H4 a[0], a[1], a[2], a[3]
#define H6 a[0], a[1], a[2], a[3], a[4], a[5]

/* k scalars. */
#define SK(n, k, HEAD, PASS, N)                                                  \
  static int32_t w_##n(const double *a, size_t na, Out *o, Detail *d) {          \
    Res u;                                                                       \
    int32_t s;                                                                   \
    if (na != (k)) {                                                             \
      return bad(d);                                                             \
    }                                                                            \
    memset(&u, 0, sizeof u);                                                     \
    s = rm_materialsoptical_##n(HEAD, PASS, d);                                  \
    return finish(o, s, &u, N);                                                  \
  }

/* h scalars, then rows of `cols` values. */
#define RW(n, h, HEAD, cols, PASS, N)                                            \
  static int32_t w_##n(const double *a, size_t na, Out *o, Detail *d) {          \
    Res u;                                                                       \
    int32_t s;                                                                   \
    if (na < (h) || (na - (h)) % (cols) != 0) {                                  \
      return bad(d);                                                             \
    }                                                                            \
    memset(&u, 0, sizeof u);                                                     \
    s = rm_materialsoptical_##n(HEAD, (const double(*)[cols])(a + (h)),          \
                                (na - (h)) / (cols), PASS, d);                   \
    return finish(o, s, &u, N);                                                  \
  }

/* One scalar, then a fixed array of `cols` values. */
#define FX(n, cols, PASS, N)                                                     \
  static int32_t w_##n(const double *a, size_t na, Out *o, Detail *d) {          \
    Res u;                                                                       \
    int32_t s;                                                                   \
    if (na != 1 + (cols)) {                                                      \
      return bad(d);                                                             \
    }                                                                            \
    memset(&u, 0, sizeof u);                                                     \
    s = rm_materialsoptical_##n(a[0], (const double(*)[cols])(a + 1), PASS, d);  \
    return finish(o, s, &u, N);                                                  \
  }

#define U_V u.v
#define U_V3 &u.v
#define U_C &u.c

RW(brendel_bormann, 4, H4, 4, U_C, 2)
RW(cauchy, 2, H2, 2, U_V, 1)
SK(conrady, 4, H4, U_V, 1)
FX(herzberger, 6, U_V, 1)
RW(cauchy_derivatives, 2, H2, 2, U_V3, 3)
SK(conrady_derivatives, 4, H4, U_V3, 3)
FX(herzberger_derivatives, 6, U_V3, 3)
SK(group_index, 3, H3, U_V, 1)
SK(group_velocity_dispersion, 2, H2, U_V, 1)
SK(dispersion_parameter, 2, H2, U_V, 1)
SK(abbe_number, 3, H3, U_V, 1)
RW(gas, 2, H2, 2, U_V, 1)
FX(retro, 4, U_V, 1)
FX(exotic, 6, U_V, 1)
RW(gas_derivatives, 2, H2, 2, U_V3, 3)
FX(retro_derivatives, 4, U_V3, 3)
FX(exotic_derivatives, 6, U_V3, 3)
SK(permittivity_from_nk, 2, H2, U_C, 2)
SK(absorption_coefficient, 2, H2, U_V, 1)
SK(photon_energy_ev, 1, H1, U_V, 1)
SK(wavelength_um, 1, H1, U_V, 1)
SK(extinction_coefficient, 2, H2, U_V, 1)
SK(wavenumber_per_cm, 1, H1, U_V, 1)
SK(wavelength_from_wavenumber_um, 1, H1, U_V, 1)
SK(frequency_thz, 1, H1, U_V, 1)
SK(wavelength_from_frequency_um, 1, H1, U_V, 1)
SK(drude, 4, H4, U_C, 2)
SK(tauc_lorentz, 6, H6, U_C, 2)
RW(lorentz, 2, H2, 3, U_C, 2)
RW(drude_lorentz, 4, H4, 3, U_C, 2)
RW(polynomial, 2, H2, 2, U_V, 1)
RW(polynomial_derivatives, 2, H2, 2, U_V3, 3)
RW(sellmeier, 2, H2, 2, U_V, 1)
RW(sellmeier2, 2, H2, 2, U_V, 1)
RW(sellmeier_derivatives, 2, H2, 2, U_V3, 3)
FX(formula4, 17, U_V, 1)
FX(formula4_derivatives, 17, U_V3, 3)
RW(interpolate_nk, 1, H1, 3, U_C, 2)
RW(kk_eps1, 2, H2, 2, U_V, 1)

/* An index or a code: a whole number from 0 to 2^25. */
static int whole(double x, size_t *out) {
  if (!(x >= 0.0) || x > 33554432.0 || x != floor(x)) {
    return 0;
  }
  *out = (size_t)x;
  return 1;
}

/* Bytes from doubles that hold byte values. */
static uint8_t *bytes(const double *a, size_t n, int *ok) {
  uint8_t *b = (uint8_t *)R_alloc(n > 0 ? n : 1, 1);
  size_t i, v;
  for (i = 0; i < n; i++) {
    if (!whole(a[i], &v) || v > 255) {
      *ok = 0;
      return b;
    }
    b[i] = (uint8_t)v;
  }
  return b;
}

static int32_t w_nk_from_permittivity(const double *a, size_t na, Out *o, Detail *d) {
  RmMaterialsopticalComplex eps, r;
  int32_t s;
  if (na != 2) {
    return bad(d);
  }
  eps.re = a[0];
  eps.im = a[1];
  r.re = 0.0;
  r.im = 0.0;
  s = rm_materialsoptical_nk_from_permittivity(eps, &r, d);
  return finish(o, s, &r, 2);
}

static int32_t w_evaluate(const double *a, size_t na, Out *o, Detail *d) {
  size_t f;
  double r = 0.0;
  int32_t s;
  if (na < 2 || !whole(a[0], &f) || f > 255) {
    return bad(d);
  }
  s = rm_materialsoptical_evaluate((uint8_t)f, a + 2, na - 2, a[1], &r, d);
  return finish(o, s, &r, 1);
}

/* Material record to values: 1, formula, range (2), count, coefficients, name length, name, references. */
static int32_t put_material(Out *o, const RmMaterialsopticalOptionalMaterial *m) {
  const RmMaterialsopticalMaterial *v = &m->value;
  size_t n, i, k = 0;
  double *p;
  if (!m->present) {
    p = give(o, 1);
    p[0] = 0.0;
    return 0;
  }
  n = 6 + v->coefficients_len + v->name_len + v->references_len;
  p = give(o, n);
  p[k++] = 1.0;
  p[k++] = (double)v->formula;
  p[k++] = v->range_um[0];
  p[k++] = v->range_um[1];
  p[k++] = (double)v->coefficients_len;
  for (i = 0; i < v->coefficients_len; i++) {
    p[k++] = v->coefficients[i];
  }
  p[k++] = (double)v->name_len;
  for (i = 0; i < v->name_len; i++) {
    p[k++] = v->name[i];
  }
  for (i = 0; i < v->references_len; i++) {
    p[k++] = v->references[i];
  }
  o->len = k;
  return 0;
}

static int32_t w_material(const double *a, size_t na, Out *o, Detail *d) {
  size_t i;
  RmMaterialsopticalOptionalMaterial m;
  int32_t s;
  if (na != 1 || !whole(a[0], &i)) {
    return bad(d);
  }
  memset(&m, 0, sizeof m);
  s = rm_materialsoptical_material(i, &m, d);
  if (s != 0) {
    give(o, 0);
    return s;
  }
  return put_material(o, &m);
}

static int32_t w_find(const double *a, size_t na, Out *o, Detail *d) {
  int ok = 1;
  const uint8_t *b = bytes(a, na, &ok);
  RmMaterialsopticalOptionalMaterial m;
  int32_t s;
  if (!ok) {
    return bad(d);
  }
  memset(&m, 0, sizeof m);
  s = rm_materialsoptical_find(b, na, &m, d);
  if (s != 0) {
    give(o, 0);
    return s;
  }
  return put_material(o, &m);
}

static int32_t w_refractive_index(const double *a, size_t na, Out *o, Detail *d) {
  size_t i;
  RmMaterialsopticalOptionalMaterial m;
  double r = 0.0;
  int32_t s;
  if (na != 2 || !whole(a[0], &i)) {
    return bad(d);
  }
  memset(&m, 0, sizeof m);
  s = rm_materialsoptical_material(i, &m, d);
  if (s == 0 && !m.present) {
    return bad(d);
  }
  if (s == 0) {
    s = rm_materialsoptical_refractive_index(&m.value, a[1], &r, d);
  }
  return finish(o, s, &r, 1);
}

static int32_t w_parse_formula(const double *a, size_t na, Out *o, Detail *d) {
  int ok = 1;
  const uint8_t *b = bytes(a, na, &ok);
  RmMaterialsopticalFormulaEntry e;
  int32_t s;
  size_t i, k = 0;
  double *p;
  if (!ok) {
    return bad(d);
  }
  memset(&e, 0, sizeof e);
  s = rm_materialsoptical_parse_formula(b, na, &e, d);
  if (s != 0) {
    give(o, 0);
    return s;
  }
  p = give(o, 21 + e.references_len);
  p[k++] = (double)e.formula;
  p[k++] = e.range_um[0];
  p[k++] = e.range_um[1];
  for (i = 0; i < 17; i++) {
    p[k++] = e.coefficients[i];
  }
  p[k++] = (double)e.count;
  for (i = 0; i < e.references_len; i++) {
    p[k++] = e.references[i];
  }
  o->len = k;
  return 0;
}

static int32_t w_parse_tabulated(const double *a, size_t na, Out *o, Detail *d) {
  size_t cap, written = 0, i;
  int ok = 1;
  const uint8_t *b;
  double (*rows)[3];
  double *p;
  int32_t s;
  if (na < 1 || !whole(a[0], &cap) || cap > 4000000) {
    return bad(d);
  }
  b = bytes(a + 1, na - 1, &ok);
  if (!ok) {
    return bad(d);
  }
  rows = (double(*)[3])R_alloc(cap > 0 ? cap * 3 : 1, sizeof(double));
  s = rm_materialsoptical_parse_tabulated(b, na - 1, rows, cap, &written, d);
  if (s != 0) {
    give(o, 0);
    return s;
  }
  p = give(o, 1 + 3 * written);
  p[0] = (double)written;
  for (i = 0; i < written; i++) {
    memcpy(p + 1 + 3 * i, rows[i], 3 * sizeof(double));
  }
  return 0;
}

#define ENTRY(n) \
  { #n, w_##n }
static const struct {
  const char *name;
  Wrap call;
} TABLE[] = {
    ENTRY(brendel_bormann), ENTRY(cauchy), ENTRY(conrady), ENTRY(herzberger),
    ENTRY(cauchy_derivatives), ENTRY(conrady_derivatives), ENTRY(herzberger_derivatives),
    ENTRY(group_index), ENTRY(group_velocity_dispersion), ENTRY(dispersion_parameter),
    ENTRY(abbe_number), ENTRY(gas), ENTRY(retro), ENTRY(exotic), ENTRY(gas_derivatives),
    ENTRY(retro_derivatives), ENTRY(exotic_derivatives), ENTRY(parse_formula),
    ENTRY(parse_tabulated), ENTRY(nk_from_permittivity), ENTRY(permittivity_from_nk),
    ENTRY(absorption_coefficient), ENTRY(photon_energy_ev), ENTRY(wavelength_um),
    ENTRY(extinction_coefficient), ENTRY(wavenumber_per_cm),
    ENTRY(wavelength_from_wavenumber_um), ENTRY(frequency_thz),
    ENTRY(wavelength_from_frequency_um), ENTRY(drude), ENTRY(tauc_lorentz), ENTRY(lorentz),
    ENTRY(drude_lorentz), ENTRY(polynomial), ENTRY(polynomial_derivatives), ENTRY(sellmeier),
    ENTRY(sellmeier2), ENTRY(sellmeier_derivatives), ENTRY(formula4),
    ENTRY(formula4_derivatives), ENTRY(evaluate), ENTRY(material), ENTRY(find),
    ENTRY(refractive_index), ENTRY(interpolate_nk), ENTRY(kk_eps1),
};
#define COUNT (sizeof TABLE / sizeof TABLE[0])

/* .Call(rm_names): the function names, in table order. */
static SEXP r_names(void) {
  SEXP v = PROTECT(allocVector(STRSXP, (R_xlen_t)COUNT));
  size_t i;
  for (i = 0; i < COUNT; i++) {
    SET_STRING_ELT(v, (R_xlen_t)i, mkChar(TABLE[i].name));
  }
  UNPROTECT(1);
  return v;
}

/* .Call(rm_call, name, args): list(status, field, reason, values). The call never stops R. */
static SEXP r_call(SEXP name, SEXP args) {
  const char *want;
  size_t i;
  Detail d;
  Out o;
  int32_t s;
  SEXP res, nm, v;
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(args) != REALSXP) {
    error("rm_call needs a function name and a double vector");
  }
  want = CHAR(STRING_ELT(name, 0));
  for (i = 0; i < COUNT && strcmp(TABLE[i].name, want) != 0; i++) {
  }
  if (i == COUNT) {
    error("unknown function %s", want);
  }
  memset(&d, 0, sizeof d);
  o.v = NULL;
  o.len = 0;
  s = TABLE[i].call(REAL(args), (size_t)XLENGTH(args), &o, &d);
  d.field[sizeof d.field - 1] = '\0';
  d.reason[sizeof d.reason - 1] = '\0';
  res = PROTECT(allocVector(VECSXP, 4));
  nm = PROTECT(allocVector(STRSXP, 4));
  SET_STRING_ELT(nm, 0, mkChar("status"));
  SET_STRING_ELT(nm, 1, mkChar("field"));
  SET_STRING_ELT(nm, 2, mkChar("reason"));
  SET_STRING_ELT(nm, 3, mkChar("values"));
  setAttrib(res, R_NamesSymbol, nm);
  SET_VECTOR_ELT(res, 0, ScalarInteger((int)s));
  SET_VECTOR_ELT(res, 1, mkString(s == 0 ? "" : d.field));
  SET_VECTOR_ELT(res, 2, mkString(s == 0 ? "" : d.reason));
  v = PROTECT(allocVector(REALSXP, (R_xlen_t)(s == 0 ? o.len : 0)));
  if (s == 0 && o.len > 0) {
    memcpy(REAL(v), o.v, o.len * sizeof(double));
  }
  SET_VECTOR_ELT(res, 3, v);
  UNPROTECT(3);
  return res;
}

/* ---- Propagation of uncertainty: one table of the C _propagate functions ---- */
typedef int32_t (*Prop)(const double *v, const double *sd, const double *corr, double *ov,
                        double *osd, int32_t *note, double *grad, Detail *d);
typedef struct {
  const char *name;
  Prop call;
  size_t inputs;
  size_t outputs;
} PropEntry;

#define PE(n, in, out) {#n, rm_materials_optical_##n##_propagate, in, out}
static const PropEntry PROPS[] = {
    PE(absorption_coefficient, 2, 1), PE(extinction_coefficient, 2, 1),
    PE(photon_energy_ev, 1, 1), PE(wavelength_um, 1, 1), PE(wavenumber_per_cm, 1, 1),
    PE(wavelength_from_wavenumber_um, 1, 1), PE(frequency_thz, 1, 1),
    PE(wavelength_from_frequency_um, 1, 1), PE(permittivity_from_nk, 2, 2),
    PE(nk_from_permittivity, 2, 2), PE(drude, 4, 2), PE(tauc_lorentz, 6, 2), PE(conrady, 4, 1),
    PE(conrady_derivatives, 4, 3), PE(group_index, 3, 1), PE(group_velocity_dispersion, 2, 1),
    PE(dispersion_parameter, 2, 1), PE(abbe_number, 3, 1),
};
#define PCOUNT (sizeof PROPS / sizeof PROPS[0])

static SEXP dvec(const double *p, size_t n) {
  SEXP v = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
  if (n > 0) {
    memcpy(REAL(v), p, n * sizeof(double));
  }
  UNPROTECT(1);
  return v;
}

/* .Call(rm_propagate, name, nominal, std_dev, corr, material): list of the C propagation result.
   corr is NULL or a row-major matrix; material is the index for refractive_index, else -1. */
static SEXP r_propagate(SEXP name, SEXP nominal, SEXP sd, SEXP corr, SEXP material) {
  const char *want;
  size_t i, n, k, m, j;
  Detail d;
  int32_t s;
  double *ov, *osd, *grad;
  int32_t *note;
  SEXP res, nm, notes;
  const char *labels[] = {"status", "field", "reason", "value", "std_dev", "note", "gradient"};
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(nominal) != REALSXP ||
      TYPEOF(sd) != REALSXP || XLENGTH(sd) != XLENGTH(nominal) ||
      (corr != R_NilValue && (TYPEOF(corr) != REALSXP || XLENGTH(corr) != XLENGTH(nominal) * XLENGTH(nominal))) ||
      TYPEOF(material) != INTSXP || XLENGTH(material) != 1) {
    error("rm_propagate needs a name, two double vectors, a matrix or NULL, and an integer");
  }
  want = CHAR(STRING_ELT(name, 0));
  n = (size_t)XLENGTH(nominal);
  if (strcmp(want, "refractive_index") == 0) {
    RmMaterialsopticalOptionalMaterial om;
    memset(&d, 0, sizeof d);
    memset(&om, 0, sizeof om);
    ov = (double *)R_alloc(1, sizeof(double));
    osd = (double *)R_alloc(1, sizeof(double));
    note = (int32_t *)R_alloc(1, sizeof(int32_t));
    grad = (double *)R_alloc(1, sizeof(double));
    k = 1;
    m = 1;
    if (n != 1 || INTEGER(material)[0] < 0 ||
        rm_materialsoptical_material((size_t)INTEGER(material)[0], &om, &d) != 0 || !om.present) {
      s = bad(&d);
    } else {
      s = rm_materials_optical_refractive_index_propagate(&om.value, REAL(nominal), REAL(sd),
                                                          corr == R_NilValue ? NULL : REAL(corr),
                                                          ov, osd, note, grad, &d);
    }
  } else {
    for (i = 0; i < PCOUNT && strcmp(PROPS[i].name, want) != 0; i++) {
    }
    if (i == PCOUNT) {
      error("unknown function %s", want);
    }
    memset(&d, 0, sizeof d);
    k = PROPS[i].outputs;
    m = PROPS[i].inputs;
    ov = (double *)R_alloc(k, sizeof(double));
    osd = (double *)R_alloc(k, sizeof(double));
    note = (int32_t *)R_alloc(k, sizeof(int32_t));
    grad = (double *)R_alloc(k * m, sizeof(double));
    if (n != m) {
      s = bad(&d);
    } else {
      s = PROPS[i].call(REAL(nominal), REAL(sd), corr == R_NilValue ? NULL : REAL(corr), ov, osd,
                        note, grad, &d);
    }
  }
  d.field[sizeof d.field - 1] = '\0';
  d.reason[sizeof d.reason - 1] = '\0';
  res = PROTECT(allocVector(VECSXP, 7));
  nm = PROTECT(allocVector(STRSXP, 7));
  for (j = 0; j < 7; j++) {
    SET_STRING_ELT(nm, (R_xlen_t)j, mkChar(labels[j]));
  }
  setAttrib(res, R_NamesSymbol, nm);
  SET_VECTOR_ELT(res, 0, ScalarInteger((int)s));
  SET_VECTOR_ELT(res, 1, mkString(s == 0 ? "" : d.field));
  SET_VECTOR_ELT(res, 2, mkString(s == 0 ? "" : d.reason));
  SET_VECTOR_ELT(res, 3, dvec(s == 0 ? ov : NULL, s == 0 ? k : 0));
  SET_VECTOR_ELT(res, 4, dvec(s == 0 ? osd : NULL, s == 0 ? k : 0));
  notes = PROTECT(allocVector(INTSXP, (R_xlen_t)(s == 0 ? k : 0)));
  for (j = 0; s == 0 && j < k; j++) {
    INTEGER(notes)[j] = (int)note[j];
  }
  SET_VECTOR_ELT(res, 5, notes);
  SET_VECTOR_ELT(res, 6, dvec(s == 0 ? grad : NULL, s == 0 ? k * m : 0));
  UNPROTECT(3);
  return res;
}

/* .Call(rm_note_text, note): the C text of a note. */
static SEXP r_note_text(SEXP note) {
  if (TYPEOF(note) != INTSXP || XLENGTH(note) != 1) {
    error("rm_note_text needs one integer");
  }
  return mkString(rm_materials_optical_note_text(INTEGER(note)[0]));
}

static SEXP r_version(void) {
  return mkString(rm_materialsoptical_version());
}

static SEXP r_kind_name(SEXP code) {
  if (TYPEOF(code) != INTSXP || XLENGTH(code) != 1) {
    error("rm_kind_name needs one integer");
  }
  return mkString(rm_materialsoptical_error_kind_name(INTEGER(code)[0]));
}

static const R_CallMethodDef CALLS[] = {
    {"rm_names", (DL_FUNC)&r_names, 0},
    {"rm_call", (DL_FUNC)&r_call, 2},
    {"rm_version", (DL_FUNC)&r_version, 0},
    {"rm_kind_name", (DL_FUNC)&r_kind_name, 1},
    {"rm_propagate", (DL_FUNC)&r_propagate, 5},
    {"rm_note_text", (DL_FUNC)&r_note_text, 1},
    {NULL, NULL, 0},
};

void R_init_ricemathmaterialsoptical(DllInfo *info) {
  R_registerRoutines(info, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(info, FALSE);
}
