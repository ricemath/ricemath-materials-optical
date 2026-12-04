/* Excel XLL over the static library of capi/: registration, error mapping and the UDFs. */
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <windows.h> // NOLINT(misc-include-cleaner): the sub-headers below need windows.h first
#include <libloaderapi.h>
#include <minwindef.h>

#include "ricemath_materialsoptical.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define MAX_CELLS 256U
#define TEXT_CHARS 255U
#define MAX_OPERS 24U
#define FIXED_OPERS 10U

typedef int (*Excel12Fn)(int, int, XLOPER12 **, XLOPER12 *);
typedef struct {
  double v[MAX_CELLS];
  size_t n;
} Cells;
typedef struct {
  XCHAR s[TEXT_CHARS + 1U];
} Text;
typedef struct {
  const char *proc, *id, *types, *args, *help, *arg_help;
} UdfRow;

static Excel12Fn g_excel12;
static _Thread_local XLOPER12 g_out;
static _Thread_local XLOPER12 g_cells[2];
static _Thread_local Text g_info;

/* Shapes: parameter list and call of each helper. */
#define XLL_PARAMS_OSC double a, double b, double c, double d, XLOPER12 *q
#define XLL_CALL_OSC a, b, c, d, q
#define XLL_HELPER_OSC shape_osc
#define XLL_PARAMS_TERMS double a, double b, XLOPER12 *q
#define XLL_CALL_TERMS a, b, q
#define XLL_HELPER_TERMS shape_terms
#define XLL_PARAMS_C4 double a, double b, double c, double d
#define XLL_CALL_C4 a, b, c, d
#define XLL_HELPER_C4 shape_c4
#define XLL_PARAMS_C6 double a, XLOPER12 *q
#define XLL_CALL_C6 a, q
#define XLL_HELPER_C6 shape_c6

typedef int32_t (*OscFn)(double, double, double, double, const double (*)[4], size_t,
                         RmMaterialsopticalComplex *, RmMaterialsopticalErrorDetail *);
typedef int32_t (*TermsFn)(double, double, const double (*)[2], size_t, double *,
                           RmMaterialsopticalErrorDetail *);
typedef int32_t (*C4Fn)(double, double, double, double, double *, RmMaterialsopticalErrorDetail *);
typedef int32_t (*C6Fn)(double, const double (*)[6], double *, RmMaterialsopticalErrorDetail *);

#define XLL_UDF(shape, name, id, types, args, help, ah) \
  XLL_EXPORT XLOPER12 *xll_##name(XLL_PARAMS_##shape);
#include "udf_list.h"
#undef XLL_UDF

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);

static XLOPER12 *err_result(int32_t code) {
  g_out.xltype = xltypeErr;
  g_out.val.err = code;
  return &g_out;
}

/* invalid input and no value are #NUM!; every other status is #VALUE!. */
static XLOPER12 *from_status(int32_t rc) {
  const uint32_t kind = (uint32_t)rc & 0xFFU;
  const int num = kind == RM_MATERIALSOPTICAL_INVALID_INPUT || kind == RM_MATERIALSOPTICAL_NO_VALUE;
  return err_result(num ? xlerrNum : xlerrValue);
}

static XLOPER12 *num_result(double value) {
  g_out.xltype = xltypeNum;
  g_out.val.num = value;
  return &g_out;
}

static void free_oper(XLOPER12 *oper) {
  XLOPER12 *args[1];
  XLOPER12 scratch;
  args[0] = oper;
  (void)memset(&scratch, 0, sizeof scratch);
  (void)g_excel12(xlFree, 1, args, &scratch);
}

static int32_t copy_cells(const XLOPER12 *multi, Cells *cells) {
  const int32_t rows = multi->val.array.rows;
  const int32_t columns = multi->val.array.columns;
  size_t count;
  size_t i;
  if (rows < 0 || columns < 0) {
    return xlerrValue;
  }
  count = (size_t)rows * (size_t)columns;
  if (count > MAX_CELLS) {
    return xlerrNum;
  }
  if (count > 0U && multi->val.array.lparray == NULL) {
    return xlerrValue;
  }
  for (i = 0U; i < count && i < MAX_CELLS; i++) {
    const XLOPER12 *cell = &multi->val.array.lparray[i];
    if ((cell->xltype & xltypeMask) != xltypeNum) {
      return xlerrValue;
    }
    cells->v[i] = cell->val.num;
  }
  cells->n = count;
  return 0;
}

/* Coerce an argument to xltypeMulti and read it row by row; 0 or an error code. */
static int32_t load_cells(XLOPER12 *arg, Cells *cells) {
  XLOPER12 want;
  XLOPER12 res;
  XLOPER12 *ops[2];
  int32_t err;
  cells->n = 0U;
  if (g_excel12 == NULL || arg == NULL) {
    return xlerrValue;
  }
  (void)memset(&want, 0, sizeof want);
  (void)memset(&res, 0, sizeof res);
  want.xltype = xltypeInt;
  want.val.w = (int32_t)xltypeMulti;
  ops[0] = arg;
  ops[1] = &want;
  if (g_excel12(xlCoerce, 2, ops, &res) != xlretSuccess) {
    return xlerrValue;
  }
  err = (res.xltype & xltypeMask) == xltypeMulti ? copy_cells(&res, cells) : xlerrValue;
  free_oper(&res);
  return err;
}

/* The untyped pointer lets the caller view the flat cells as rows without a cast. */
// cppcheck-suppress constParameterPointer ; the writable void pointer avoids a const array cast
static void *cells_ptr(Cells *cells) { return cells->v; }

static XLOPER12 *shape_osc(OscFn fn, XLL_PARAMS_OSC) {
  Cells cells = {{0.0}, 0U};
  RmMaterialsopticalComplex out = {0.0, 0.0};
  const int32_t err = load_cells(q, &cells);
  int32_t rc;
  if (err != 0) {
    return err_result(err);
  }
  if (cells.n % 4U != 0U) {
    return err_result(xlerrNum);
  }
  const double(*rows)[4] = cells_ptr(&cells);
  rc = fn(a, b, c, d, rows, cells.n / 4U, &out, NULL);
  if (rc != RM_MATERIALSOPTICAL_OK) {
    return from_status(rc);
  }
  g_cells[0].xltype = xltypeNum;
  g_cells[0].val.num = out.re;
  g_cells[1].xltype = xltypeNum;
  g_cells[1].val.num = out.im;
  g_out.xltype = xltypeMulti;
  g_out.val.array.lparray = g_cells;
  g_out.val.array.rows = 1;
  g_out.val.array.columns = 2;
  return &g_out;
}

static XLOPER12 *shape_terms(TermsFn fn, XLL_PARAMS_TERMS) {
  Cells cells = {{0.0}, 0U};
  double out = 0.0;
  const int32_t err = load_cells(q, &cells);
  int32_t rc;
  if (err != 0) {
    return err_result(err);
  }
  if (cells.n % 2U != 0U) {
    return err_result(xlerrNum);
  }
  const double(*rows)[2] = cells_ptr(&cells);
  rc = fn(a, b, rows, cells.n / 2U, &out, NULL);
  return rc == RM_MATERIALSOPTICAL_OK ? num_result(out) : from_status(rc);
}

static XLOPER12 *shape_c4(C4Fn fn, XLL_PARAMS_C4) {
  double out = 0.0;
  const int32_t rc = fn(a, b, c, d, &out, NULL);
  return rc == RM_MATERIALSOPTICAL_OK ? num_result(out) : from_status(rc);
}

static XLOPER12 *shape_c6(C6Fn fn, XLL_PARAMS_C6) {
  Cells cells = {{0.0}, 0U};
  double out = 0.0;
  const int32_t err = load_cells(q, &cells);
  int32_t rc;
  if (err != 0) {
    return err_result(err);
  }
  if (cells.n != 6U) {
    return err_result(xlerrNum);
  }
  const double(*rows)[6] = cells_ptr(&cells);
  rc = fn(a, rows, &out, NULL);
  return rc == RM_MATERIALSOPTICAL_OK ? num_result(out) : from_status(rc);
}

#define XLL_UDF(shape, name, id, types, args, help, ah) XLOPER12 *xll_##name(XLL_PARAMS_##shape) { return XLL_HELPER_##shape(rm_materialsoptical_##name, XLL_CALL_##shape); } // NOLINT(bugprone-macro-parentheses): a function definition cannot be parenthesised
#include "udf_list.h"
#undef XLL_UDF

static const UdfRow k_rows[] = {
#define XLL_UDF(shape, name, id, types, args, help, ah) {"xll_" #name, id, types, args, help, ah},
#include "udf_list.h"
#undef XLL_UDF
};

static size_t bounded_len(const char *s, size_t cap) {
  size_t n = 0U;
  while (n < cap && s[n] != '\0') {
    n++;
  }
  return n;
}

static void set_text(XLOPER12 *oper, Text *text, const char *s, size_t len) {
  size_t i;
  for (i = 0U; i < len && i < TEXT_CHARS; i++) {
    text->s[i + 1U] = (XCHAR)(unsigned char)s[i];
  }
  text->s[0] = (XCHAR)i;
  oper->xltype = xltypeStr;
  oper->val.str = text->s;
}

static void set_cstr(XLOPER12 *oper, Text *text, const char *s) {
  set_text(oper, text, s, bounded_len(s, TEXT_CHARS));
}

static void set_missing(XLOPER12 *oper) { oper->xltype = xltypeMissing; }

static void register_row(const UdfRow *row, const XLOPER12 *dll) {
  static const char prefix[] = "MATOPTICAL.";
  XLOPER12 ops[MAX_OPERS];
  XLOPER12 *ptrs[MAX_OPERS];
  Text texts[MAX_OPERS];
  XLOPER12 res;
  char fname[TEXT_CHARS + 1U] = {0};
  size_t n = FIXED_OPERS;
  const size_t plen = sizeof prefix - 1U;
  const size_t idlen = bounded_len(row->id, 200U);
  size_t i;
  const char *p = row->arg_help;
  (void)memset(ops, 0, sizeof ops);
  (void)memset(texts, 0, sizeof texts);
  (void)memset(&res, 0, sizeof res);
  (void)memcpy(fname, prefix, plen);
  (void)memcpy(&fname[plen], row->id, idlen);
  ops[0] = *dll;
  set_cstr(&ops[1], &texts[1], row->proc);
  set_cstr(&ops[2], &texts[2], row->types);
  set_text(&ops[3], &texts[3], fname, plen + idlen);
  set_cstr(&ops[4], &texts[4], row->args);
  ops[5].xltype = xltypeNum;
  ops[5].val.num = 1.0;
  set_cstr(&ops[6], &texts[6], "ricemath matoptical");
  set_missing(&ops[7]);
  set_missing(&ops[8]);
  set_cstr(&ops[9], &texts[9], row->help);
  while (*p != '\0' && n < MAX_OPERS) {
    size_t len = 0U;
    while (len < TEXT_CHARS && p[len] != '\0' && p[len] != '|') {
      len++;
    }
    set_text(&ops[n], &texts[n], p, len);
    n++;
    p += len;
    if (*p == '|') {
      p++;
    }
  }
  for (i = 0U; i < n; i++) {
    ptrs[i] = &ops[i];
  }
  if (g_excel12((int)xlfRegister, (int)n, ptrs, &res) == xlretSuccess) {
    free_oper(&res);
  }
}

int xlAutoOpen(void) {
  const HMODULE host = GetModuleHandleW(NULL);
  FARPROC proc;
  XLOPER12 dll;
  size_t i;
  if (host == NULL) {
    return 0;
  }
  proc = GetProcAddress(host, "MdCallBack12");
  if (proc == NULL) {
    return 0;
  }
  (void)memcpy((void *)&g_excel12, (const void *)&proc, sizeof g_excel12);
  (void)memset(&dll, 0, sizeof dll);
  if (g_excel12(xlGetName, 0, NULL, &dll) != xlretSuccess) {
    return 0;
  }
  for (i = 0U; i < sizeof k_rows / sizeof k_rows[0]; i++) {
    register_row(&k_rows[i], &dll);
  }
  free_oper(&dll);
  return 1;
}

int xlAutoClose(void) { return 1; }

XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
  const char *const name = "ricemath matoptical";
  if (action != NULL && (action->xltype & xltypeMask) == xltypeNum && (int32_t)action->val.num == 1) {
    set_text(&g_out, &g_info, name, bounded_len(name, TEXT_CHARS));
    return &g_out;
  }
  return err_result(xlerrValue);
}
