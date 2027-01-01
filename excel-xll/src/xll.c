/* Excel XLL over the static library of capi/: registration, error mapping and the UDFs. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <libloaderapi.h>
#include <minwindef.h>
#include "ricemath_materialsoptical.h"
#include "ricemath_materials_optical_uncertain.h"
#include "xll_abi.h"
#define XLL_EXPORT __declspec(dllexport)
#define MAX_CELLS 1024U
#define MAX_ROWS ((MAX_CELLS - 1U) / 3U)
#define MAX_COUNT 1.0e6
#define TEXT_MAX 4096U
#define TEXT_CHARS 255U
#define MAX_OPERS 24U
#define FIXED_OPERS 10U
#define ERR(c) (g_out.xltype = xltypeErr, g_out.val.err = (c), &g_out)
typedef int (*Excel12Fn)(int, int, XLOPER12 **, XLOPER12 *);
typedef XLOPER12 *UdfResult;
typedef struct { double v[MAX_CELLS]; size_t n; } Cells;
typedef struct { XCHAR s[TEXT_CHARS + 1U]; } Text;
typedef struct { uint8_t b[TEXT_MAX]; size_t n; } Bytes;
typedef struct { const char *proc, *id, *types, *args, *help, *arg_help; } UdfRow;
typedef RmMaterialsopticalComplex Cplx;
typedef RmMaterialsopticalOptionalMaterial OptMat;
/* One to three values, or one complex value: the output argument of a C export. */
typedef union { double v[3]; Cplx z; } Out;
static const char *const k_category = "ricemath matoptical";
static Excel12Fn g_excel12;
static _Thread_local XLOPER12 g_out;
static _Thread_local XLOPER12 g_cells[MAX_CELLS];
static _Thread_local Text g_info;
static void set_cstr(XLOPER12 *oper, Text *text, const char *s);
/* Shapes: the parameter list and the body of each UDF; the body calls the C export F directly. */
#define XLL_RUN(F, N, OUT, ...) Out o = {{0.0, 0.0, 0.0}}; const int32_t rc = F(__VA_ARGS__, OUT, NULL); return finish(0, rc, o.v, N);
#define XLL_SLICE(F, W, N, OUT, ...) Out o = {{0.0, 0.0, 0.0}}; Cells cells = {{0.0}, 0U}; const int32_t err = load_cells(q, &cells, W); const double(*rows)[W] = (const double(*)[W])cells.v; const int32_t rc = err == 0 ? F(__VA_ARGS__, rows, cells.n / (W), OUT, NULL) : 0; return finish(err, rc, o.v, N);
#define XLL_FIXED(F, W, N, OUT, ...) Out o = {{0.0, 0.0, 0.0}}; Cells cells = {{0.0}, 0U}; int32_t err = load_cells(q, &cells, W); const double(*rows)[W] = (const double(*)[W])cells.v; err = err == 0 && cells.n != (W) ? xlerrNum : err; const int32_t rc = err == 0 ? F(__VA_ARGS__, rows, OUT, NULL) : 0; return finish(err, rc, o.v, N);
#define XLL_PARAMS_VERSION void
#define XLL_BODY_VERSION(F) set_cstr(&g_out, &g_info, F()); return &g_out;
#define XLL_PARAMS_D1 double a
#define XLL_BODY_D1(F) XLL_RUN(F, 1U, o.v, a)
#define XLL_PARAMS_D2 double a, double b
#define XLL_BODY_D2(F) XLL_RUN(F, 1U, o.v, a, b)
#define XLL_PARAMS_D3 double a, double b, double c
#define XLL_BODY_D3(F) XLL_RUN(F, 1U, o.v, a, b, c)
#define XLL_PARAMS_D4 double a, double b, double c, double d
#define XLL_BODY_D4(F) XLL_RUN(F, 1U, o.v, a, b, c, d)
#define XLL_PARAMS_D4T XLL_PARAMS_D4
#define XLL_BODY_D4T(F) XLL_RUN(F, 3U, &o.v, a, b, c, d)
#define XLL_PARAMS_D2Z XLL_PARAMS_D2
#define XLL_BODY_D2Z(F) XLL_RUN(F, 2U, &o.z, a, b)
#define XLL_PARAMS_D4Z XLL_PARAMS_D4
#define XLL_BODY_D4Z(F) XLL_RUN(F, 2U, &o.z, a, b, c, d)
#define XLL_PARAMS_D6Z double a, double b, double c, double d, double e, double f
#define XLL_BODY_D6Z(F) XLL_RUN(F, 2U, &o.z, a, b, c, d, e, f)
#define XLL_PARAMS_TERMS double a, double b, XLOPER12 *q
#define XLL_BODY_TERMS(F) XLL_SLICE(F, 2U, 1U, o.v, a, b)
#define XLL_PARAMS_TERMST XLL_PARAMS_TERMS
#define XLL_BODY_TERMST(F) XLL_SLICE(F, 2U, 3U, &o.v, a, b)
#define XLL_PARAMS_F4 double a, XLOPER12 *q
#define XLL_BODY_F4(F) XLL_FIXED(F, 4U, 1U, o.v, a)
#define XLL_PARAMS_F4T XLL_PARAMS_F4
#define XLL_BODY_F4T(F) XLL_FIXED(F, 4U, 3U, &o.v, a)
#define XLL_PARAMS_F6 XLL_PARAMS_F4
#define XLL_BODY_F6(F) XLL_FIXED(F, 6U, 1U, o.v, a)
#define XLL_PARAMS_F6T XLL_PARAMS_F4
#define XLL_BODY_F6T(F) XLL_FIXED(F, 6U, 3U, &o.v, a)
#define XLL_PARAMS_F17 XLL_PARAMS_F4
#define XLL_BODY_F17(F) XLL_FIXED(F, 17U, 1U, o.v, a)
#define XLL_PARAMS_F17T XLL_PARAMS_F4
#define XLL_BODY_F17T(F) XLL_FIXED(F, 17U, 3U, &o.v, a)
#define XLL_PARAMS_OSC double a, double b, double c, double d, XLOPER12 *q
#define XLL_BODY_OSC(F) XLL_SLICE(F, 4U, 2U, &o.z, a, b, c, d)
#define XLL_PARAMS_LOR XLL_PARAMS_TERMS
#define XLL_BODY_LOR(F) XLL_SLICE(F, 3U, 2U, &o.z, a, b)
#define XLL_PARAMS_DL XLL_PARAMS_OSC
#define XLL_BODY_DL(F) XLL_SLICE(F, 3U, 2U, &o.z, a, b, c, d)
#define XLL_PARAMS_INTERP XLL_PARAMS_F4
#define XLL_BODY_INTERP(F) XLL_SLICE(F, 3U, 2U, &o.z, a)
#define XLL_PARAMS_EPS XLOPER12 *q
#define XLL_BODY_EPS(F) Out o = {{0.0, 0.0, 0.0}}; Cells cells = {{0.0}, 0U}; int32_t err = load_cells(q, &cells, 2U); const Cplx eps = {cells.v[0], cells.v[1]}; err = err == 0 && cells.n != 2U ? xlerrNum : err; const int32_t rc = err == 0 ? F(eps, &o.z, NULL) : 0; return finish(err, rc, o.v, 2U);
#define XLL_PARAMS_EVAL double a, XLOPER12 *q, double b
#define XLL_BODY_EVAL(F) Out o = {{0.0, 0.0, 0.0}}; Cells cells = {{0.0}, 0U}; int32_t err = load_cells(q, &cells, 1U); err = err == 0 && !is_byte(a) ? xlerrNum : err; const int32_t rc = err == 0 ? F((uint8_t)a, cells.v, cells.n, b, o.v, NULL) : 0; return finish(err, rc, o.v, 1U);
#define XLL_PARAMS_PF XLOPER12 *q
#define XLL_BODY_PF(F) Bytes t = {{0U}, 0U}; double v[MAX_CELLS] = {0.0}; RmMaterialsopticalFormulaEntry e = {0}; const int32_t err = load_text(q, &t); const int32_t rc = err == 0 ? F(t.b, t.n, &e, NULL) : 0; return finish(err, rc, v, err == 0 && rc == RM_MATERIALSOPTICAL_OK ? formula_values(&e, v) : 1U);
#define XLL_PARAMS_FIND XLL_PARAMS_PF
#define XLL_BODY_FIND(F) Bytes t = {{0U}, 0U}; double v[MAX_CELLS] = {0.0}; OptMat m = {{NULL, 0U, 0U, NULL, 0U, {0.0, 0.0}, NULL, 0U}, 0}; const int32_t err = load_text(q, &t); const int32_t rc = err == 0 ? F(t.b, t.n, &m, NULL) : 0; return finish(err, rc, v, err == 0 && rc == RM_MATERIALSOPTICAL_OK ? material_values(&m, v) : 1U);
#define XLL_PARAMS_PT XLOPER12 *q, double a
#define XLL_BODY_PT(F) Bytes t = {{0U}, 0U}; double v[MAX_CELLS] = {0.0}; double rows[MAX_ROWS][3] = {{0.0}}; size_t cap = 0U; size_t written = 0U; int32_t err = load_text(q, &t); err = err == 0 ? to_count(a, &cap) : err; err = err == 0 && cap > MAX_ROWS ? xlerrNum : err; const int32_t rc = err == 0 ? F(t.b, t.n, rows, cap, &written, NULL) : 0; return finish(err, rc, v, err == 0 && rc == RM_MATERIALSOPTICAL_OK ? table_values(rows[0], written, v) : 1U);
#define XLL_PARAMS_MAT double a
#define XLL_BODY_MAT(F) double v[MAX_CELLS] = {0.0}; OptMat m = {{NULL, 0U, 0U, NULL, 0U, {0.0, 0.0}, NULL, 0U}, 0}; size_t idx = 0U; const int32_t err = to_count(a, &idx); const int32_t rc = err == 0 ? F(idx, &m, NULL) : 0; return finish(err, rc, v, err == 0 && rc == RM_MATERIALSOPTICAL_OK ? material_values(&m, v) : 1U);
#define XLL_PARAMS_RI XLL_PARAMS_D2
#define XLL_BODY_RI(F) Out o = {{0.0, 0.0, 0.0}}; OptMat m = {{NULL, 0U, 0U, NULL, 0U, {0.0, 0.0}, NULL, 0U}, 0}; size_t idx = 0U; int32_t err = to_count(a, &idx); int32_t rc = err == 0 ? rm_materialsoptical_material(idx, &m, NULL) : 0; err = err == 0 && rc == RM_MATERIALSOPTICAL_OK && m.present == 0 ? xlerrNum : err; rc = err == 0 && rc == RM_MATERIALSOPTICAL_OK ? F(&m.value, b, o.v, NULL) : rc; return finish(err, rc, o.v, 1U);
#define XLL_UDF(shape, name, id, types, args, help, ah) XLL_EXPORT UdfResult xll_##name(XLL_PARAMS_##shape);
#include "udf_list.h"
#undef XLL_UDF
/* The _U UDFs: N values, then N standard deviations; the body calls the C _propagate export with no correlation. */
typedef int32_t (*PropFn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, RmMaterialsopticalErrorDetail *);
#define XLL_UPARAMS_U1 double a, double sa
#define XLL_UPARAMS_U2 double a, double b, double sa, double sb
#define XLL_UPARAMS_U3 double a, double b, double c, double sa, double sb, double sc
#define XLL_UPARAMS_U4 double a, double b, double c, double d, double sa, double sb, double sc, double sd
#define XLL_UPARAMS_U6 double a, double b, double c, double d, double e, double f, double sa, double sb, double sc, double sd, double se, double sf
#define XLL_UPARAMS_UM double m, double a, double sa
#define XLL_UVALS_U1 {a, sa}
#define XLL_UVALS_U2 {a, b, sa, sb}
#define XLL_UVALS_U3 {a, b, c, sa, sb, sc}
#define XLL_UVALS_U4 {a, b, c, d, sa, sb, sc, sd}
#define XLL_UVALS_U6 {a, b, c, d, e, f, sa, sb, sc, sd, se, sf}
#define XLL_UCOUNT_U1 1U
#define XLL_UCOUNT_U2 2U
#define XLL_UCOUNT_U3 3U
#define XLL_UCOUNT_U4 4U
#define XLL_UCOUNT_U6 6U
#define XLL_UDFU(shape, outs, name, id, types, args, help, ah) XLL_EXPORT UdfResult xll_##name##_u(XLL_UPARAMS_##shape);
#define XLL_UDFM(shape, outs, name, id, types, args, help, ah) XLL_EXPORT UdfResult xll_##name##_u(XLL_UPARAMS_##shape);
#include "udf_u_list.h"
#undef XLL_UDFU
#undef XLL_UDFM
XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
/* Invalid input and no value are #NUM!; every other status is #VALUE!. */
static XLOPER12 *num_result(int32_t rc, double value) {
  const uint32_t kind = (uint32_t)rc & 0xFFU;
  if (rc != RM_MATERIALSOPTICAL_OK) { return ERR(kind == RM_MATERIALSOPTICAL_INVALID_INPUT || kind == RM_MATERIALSOPTICAL_NO_VALUE ? xlerrNum : xlerrValue); }
  g_out.xltype = xltypeNum; g_out.val.num = value;
  return &g_out;
}
/* An argument error wins; else a status error; else one number or a one-row array of n numbers. */
static XLOPER12 *finish(int32_t err, int32_t rc, const double *v, size_t n) {
  size_t i;
  if (err != 0) { return ERR(err); }
  if (rc != RM_MATERIALSOPTICAL_OK || n == 1U) { return num_result(rc, v[0]); }
  if (n > MAX_CELLS) { return ERR(xlerrNum); }
  for (i = 0U; i < n; i++) { g_cells[i].xltype = xltypeNum; g_cells[i].val.num = v[i]; }
  g_out.xltype = xltypeMulti; g_out.val.array.lparray = g_cells; g_out.val.array.rows = 1; g_out.val.array.columns = (int32_t)n;
  return &g_out;
}
static void free_oper(XLOPER12 *oper) {
  XLOPER12 *args[1] = {oper};
  XLOPER12 scratch;
  (void)memset(&scratch, 0, sizeof scratch); (void)g_excel12(xlFree, 1, args, &scratch);
}
/* Ask the host to coerce an argument to a type; 0 or an error code. */
static int32_t coerce(XLOPER12 *arg, uint32_t type, XLOPER12 *res) {
  XLOPER12 want;
  XLOPER12 *ops[2] = {arg, &want};
  (void)memset(&want, 0, sizeof want); (void)memset(res, 0, sizeof *res);
  want.xltype = xltypeInt; want.val.w = (int32_t)type;
  return g_excel12 != NULL && arg != NULL && g_excel12(xlCoerce, 2, ops, res) == xlretSuccess ? 0 : xlerrValue;
}
/* Coerce an argument to xltypeMulti and read it row by row; 0 or an error code. */
static int32_t load_cells(XLOPER12 *arg, Cells *cells, size_t width) {
  XLOPER12 res;
  int32_t err = coerce(arg, xltypeMulti, &res);
  cells->n = 0U;
  if (err != 0) { return err; }
  err = xlerrValue;
  if ((res.xltype & xltypeMask) == xltypeMulti && res.val.array.rows >= 0 && res.val.array.columns >= 0 && res.val.array.lparray != NULL) {
    const size_t count = (size_t)res.val.array.rows * (size_t)res.val.array.columns;
    size_t i = 0U;
    err = count > MAX_CELLS || count % width != 0U ? xlerrNum : 0;
    for (; err == 0 && i < count && i < MAX_CELLS; i++) {
      const XLOPER12 *cell = &res.val.array.lparray[i];
      err = (cell->xltype & xltypeMask) == xltypeNum ? 0 : xlerrValue;
      cells->v[i] = cell->val.num;
    }
    cells->n = count;
  }
  free_oper(&res);
  return err;
}
/* Coerce an argument to text; only ASCII is accepted. */
static int32_t load_text(XLOPER12 *arg, Bytes *text) {
  XLOPER12 res;
  int32_t err = coerce(arg, xltypeStr, &res);
  text->n = 0U;
  if (err != 0) { return err; }
  err = xlerrValue;
  if ((res.xltype & xltypeMask) == xltypeStr && res.val.str != NULL) {
    const size_t len = res.val.str[0];
    err = len > TEXT_MAX ? xlerrNum : 0;
    for (size_t i = 0U; err == 0 && i < len; i++) {
      err = res.val.str[i + 1U] < 0x80U ? 0 : xlerrValue;
      text->b[i] = (uint8_t)res.val.str[i + 1U];
    }
    text->n = len;
  }
  free_oper(&res);
  return err;
}
static int is_byte(double x) { return x >= 0.0 && x <= 255.0 && (double)(uint8_t)x == x; }
/* A whole number from 0 to 1e6 as a size; else #NUM!. */
static int32_t to_count(double x, size_t *n) {
  const int ok = x >= 0.0 && x <= MAX_COUNT;
  *n = ok ? (size_t)x : 0U;
  return ok && (double)*n == x ? 0 : xlerrNum;
}
static size_t put_bytes(double *v, size_t n, const uint8_t *bytes, size_t len) {
  size_t i;
  for (i = 0U; bytes != NULL && i < len; i++) { v[n + i] = bytes[i]; }
  return n + (bytes != NULL ? len : 0U);
}
/* Result values of a parsed formula, in the order of the other language wrappers; MAX_CELLS + 1 if too many. */
static size_t formula_values(const RmMaterialsopticalFormulaEntry *e, double *v) {
  size_t n = 0U;
  size_t i;
  if (e->references_len > MAX_CELLS - 21U) { return MAX_CELLS + 1U; }
  v[n++] = e->formula; v[n++] = e->range_um[0]; v[n++] = e->range_um[1];
  for (i = 0U; i < 17U; i++) { v[n++] = e->coefficients[i]; }
  v[n++] = (double)e->count;
  return put_bytes(v, n, e->references, e->references_len);
}
/* [0] for no material, else [1, formula, range, coefficient count, coefficients, name length, name, references]. */
static size_t material_values(const OptMat *m, double *v) {
  const RmMaterialsopticalMaterial *x = &m->value;
  size_t n = 0U;
  size_t i;
  v[0] = 0.0;
  if (m->present == 0) { return 1U; }
  if (x->coefficients_len + x->name_len + x->references_len > MAX_CELLS - 7U) { return MAX_CELLS + 1U; }
  v[n++] = 1.0; v[n++] = x->formula; v[n++] = x->range_um[0]; v[n++] = x->range_um[1]; v[n++] = (double)x->coefficients_len;
  for (i = 0U; i < x->coefficients_len; i++) { v[n++] = x->coefficients[i]; }
  v[n++] = (double)x->name_len;
  n = put_bytes(v, n, x->name, x->name_len);
  return put_bytes(v, n, x->references, x->references_len);
}
/* The row count, then the rows flat. */
static size_t table_values(const double *flat, size_t written, double *v) {
  const size_t count = written > MAX_ROWS ? MAX_ROWS : written;
  size_t i;
  v[0] = (double)count;
  for (i = 0U; i < count * 3U; i++) { v[i + 1U] = flat[i]; }
  return count * 3U + 1U;
}
#define XLL_UDF(shape, name, id, types, args, help, ah) UdfResult xll_##name(XLL_PARAMS_##shape) { XLL_BODY_##shape(rm_materialsoptical_##name) }
#include "udf_list.h"
#undef XLL_UDF
static XCHAR g_note_text[3][TEXT_CHARS + 1U];
static void put_text(XLOPER12 *cell, XCHAR *buf, const char *s, size_t len) {
  size_t i;
  for (i = 0U; i < len && i < TEXT_CHARS; i++) { buf[i + 1U] = (XCHAR)(unsigned char)s[i]; }
  buf[0] = (XCHAR)i;
  cell->xltype = xltypeStr; cell->val.str = buf;
}
static void put_err(XLOPER12 *cell, int32_t code) { cell->xltype = xltypeErr; cell->val.err = code; }
static void put_num(XLOPER12 *cell, double x) { cell->xltype = xltypeNum; cell->val.num = x; }
/* The note text of an output: empty, or near_limit and the name of the input, or the reason it is unavailable. */
static size_t note_text(int32_t note, const char *args, char *dst, size_t cap) {
  const uint32_t kind = (uint32_t)note & 0xFFU;
  size_t pos = ((uint32_t)note >> 8) != 0U ? (size_t)(((uint32_t)note >> 8) - 1U) : 0U;
  const char *p = args;
  dst[0] = '\0';
  if (note == 0) { return 0U; }
  while (pos > 0U && p != NULL) { p = strchr(p, ','); p = p != NULL ? p + 1 : NULL; pos--; }
  if (kind == (uint32_t)RM_MATERIALS_OPTICAL_NOTE_NEAR_LIMIT) {
    (void)snprintf(dst, cap, "near_limit: input %.*s", p != NULL ? (int)strcspn(p, ",") : 0, p != NULL ? p : "");
  } else {
    (void)snprintf(dst, cap, "%s", rm_materials_optical_note_text(note));
  }
  return strlen(dst);
}
/* The rows [value, std_dev, note] of a measured call: k rows of three cells; an unavailable output is #N/A, #N/A and the reason. */
static XLOPER12 *finish_u(int32_t rc, const double *val, const double *sd, const int32_t *note, size_t k, const char *args) {
  size_t i;
  char text[TEXT_CHARS + 1U];
  if (rc != RM_MATERIALSOPTICAL_OK) { return num_result(rc, 0.0); }
  for (i = 0U; i < k; i++) {
    const size_t len = note_text(note[i], args, text, sizeof text);
    if (((uint32_t)note[i] & 0xFFU) == (uint32_t)RM_MATERIALS_OPTICAL_NOTE_UNAVAILABLE) { put_err(&g_cells[3U * i], xlerrNA); put_err(&g_cells[3U * i + 1U], xlerrNA); }
    else { put_num(&g_cells[3U * i], val[i]); put_num(&g_cells[3U * i + 1U], sd[i]); }
    put_text(&g_cells[3U * i + 2U], g_note_text[i], text, len);
  }
  g_out.xltype = xltypeMulti; g_out.val.array.lparray = g_cells; g_out.val.array.rows = (int32_t)k; g_out.val.array.columns = 3;
  return &g_out;
}
static XLOPER12 *run_u(PropFn fn, const double *v, const double *s, size_t k, const char *args) {
  double val[3] = {0.0, 0.0, 0.0}; double sd[3] = {0.0, 0.0, 0.0}; int32_t note[3] = {0, 0, 0};
  const int32_t rc = fn(v, s, NULL, val, sd, note, NULL, NULL);
  return finish_u(rc, val, sd, note, k, args);
}
static XLOPER12 *run_material_u(double m, double a, double sa, const char *args) {
  double val[3] = {0.0, 0.0, 0.0}; double sd[3] = {0.0, 0.0, 0.0}; int32_t note[3] = {0, 0, 0};
  OptMat mat = {{NULL, 0U, 0U, NULL, 0U, {0.0, 0.0}, NULL, 0U}, 0};
  size_t idx = 0U;
  int32_t err = to_count(m, &idx);
  int32_t rc = err == 0 ? rm_materialsoptical_material(idx, &mat, NULL) : 0;
  err = err == 0 && rc == RM_MATERIALSOPTICAL_OK && mat.present == 0 ? xlerrNum : err;
  if (err != 0) { return ERR(err); }
  if (rc == RM_MATERIALSOPTICAL_OK) { rc = rm_materials_optical_refractive_index_propagate(&mat.value, &a, &sa, NULL, val, sd, note, NULL, NULL); }
  return finish_u(rc, val, sd, note, 1U, args);
}
#define XLL_UDFU(shape, outs, name, id, types, args, help, ah) UdfResult xll_##name##_u(XLL_UPARAMS_##shape) { const double v[2U * XLL_UCOUNT_##shape] = XLL_UVALS_##shape; return run_u(rm_materials_optical_##name##_propagate, v, &v[XLL_UCOUNT_##shape], outs, args); }
#define XLL_UDFM(shape, outs, name, id, types, args, help, ah) UdfResult xll_##name##_u(XLL_UPARAMS_##shape) { return run_material_u(m, a, sa, args); }
#include "udf_u_list.h"
#undef XLL_UDFU
#undef XLL_UDFM
static const UdfRow k_rows[] = {
#define XLL_UDF(shape, name, id, types, args, help, ah) {"xll_" #name, id, types, args, help, ah},
#include "udf_list.h"
#undef XLL_UDF
#define XLL_UDFU(shape, outs, name, id, types, args, help, ah) {"xll_" #name "_u", id, types, args, help, ah},
#define XLL_UDFM(shape, outs, name, id, types, args, help, ah) {"xll_" #name "_u", id, types, args, help, ah},
#include "udf_u_list.h"
#undef XLL_UDFU
#undef XLL_UDFM
};
static void set_text(XLOPER12 *oper, Text *text, const char *s, size_t len) {
  size_t i;
  for (i = 0U; i < len && i < TEXT_CHARS; i++) { text->s[i + 1U] = (XCHAR)(unsigned char)s[i]; }
  text->s[0] = (XCHAR)i;
  oper->xltype = xltypeStr; oper->val.str = text->s;
}
static void set_cstr(XLOPER12 *oper, Text *text, const char *s) { set_text(oper, text, s, strlen(s)); }
static void register_row(const UdfRow *row, const XLOPER12 *dll) {
  XLOPER12 ops[MAX_OPERS]; XLOPER12 *ptrs[MAX_OPERS]; XLOPER12 res;
  Text texts[MAX_OPERS];
  char fname[TEXT_CHARS + 1U] = "MATOPTICAL.";
  size_t n = FIXED_OPERS; size_t i;
  const char *p = row->arg_help;
  (void)memset(ops, 0, sizeof ops); (void)memset(texts, 0, sizeof texts); (void)memset(&res, 0, sizeof res);
  (void)strncat(fname, row->id, 200U);
  ops[0] = *dll;
  set_cstr(&ops[1], &texts[1], row->proc); set_cstr(&ops[2], &texts[2], row->types);
  set_cstr(&ops[3], &texts[3], fname); set_cstr(&ops[4], &texts[4], row->args);
  ops[5].xltype = xltypeNum; ops[5].val.num = 1.0;
  set_cstr(&ops[6], &texts[6], k_category);
  ops[7].xltype = xltypeMissing; ops[8].xltype = xltypeMissing;
  set_cstr(&ops[9], &texts[9], row->help);
  for (; *p != '\0' && n < MAX_OPERS; n++) {
    size_t len = 0U;
    while (len < TEXT_CHARS && p[len] != '\0' && p[len] != '|') { len++; }
    set_text(&ops[n], &texts[n], p, len); p += len + (p[len] == '|' ? 1U : 0U);
  }
  for (i = 0U; i < n; i++) { ptrs[i] = &ops[i]; }
  if (g_excel12((int)xlfRegister, (int)n, ptrs, &res) == xlretSuccess) { free_oper(&res); }
}
int xlAutoOpen(void) {
  const HMODULE host = GetModuleHandleW(NULL);
  FARPROC proc = host == NULL ? NULL : GetProcAddress(host, "MdCallBack12");
  XLOPER12 dll; size_t i;
  if (proc == NULL) { return 0; }
  (void)memcpy((void *)&g_excel12, (const void *)&proc, sizeof g_excel12); (void)memset(&dll, 0, sizeof dll);
  if (g_excel12(xlGetName, 0, NULL, &dll) != xlretSuccess) { return 0; }
  for (i = 0U; i < sizeof k_rows / sizeof k_rows[0]; i++) { register_row(&k_rows[i], &dll); }
  free_oper(&dll); return 1;
}
int xlAutoClose(void) { return 1; }
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
  if (action != NULL && (action->xltype & xltypeMask) == xltypeNum && (int32_t)action->val.num == 1) {
    set_cstr(&g_out, &g_info, k_category); return &g_out;
  }
  return ERR(xlerrValue);
}
