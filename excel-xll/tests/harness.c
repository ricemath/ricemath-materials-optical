/* Console harness: a stand-in for the Excel callback, loads the XLL, checks the registration and the UDFs. */
#include <corecrt.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h>
#include <fileapi.h>
#include <libloaderapi.h>
#include <minwindef.h>
#include <stringapiset.h>
#include <winnls.h>
#include <wchar.h>

#include "ricemath_materialsoptical.h"
#include "xll_abi.h"

#define MAX_REG 32U
#define FIXED_OPERS 10

typedef struct {
  char proc[64], types[32], name[64];
  int nopers;
} Reg;
typedef struct {
  const char *proc, *id, *types;
} Expect;
typedef XLOPER12 *(*FnOsc)(double, double, double, double, XLOPER12 *);
typedef XLOPER12 *(*FnTerms)(double, double, XLOPER12 *);
typedef XLOPER12 *(*FnC4)(double, double, double, double);
typedef XLOPER12 *(*FnC6)(double, XLOPER12 *);

__declspec(dllexport) int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result);

static Reg g_reg[MAX_REG];
static size_t g_reg_count;
static int g_failures;
static XCHAR g_dll_name[16] = {10, 'h', 'a', 'r', 'n', 'e', 's', 's', '.', 'x', 'l'};

static void decode(const XLOPER12 *o, char *dst, size_t cap) {
  size_t len = 0U;
  size_t i;
  dst[0] = '\0';
  if ((o->xltype & xltypeMask) != xltypeStr || cap == 0U) {
    return;
  }
  len = o->val.str[0];
  for (i = 0U; i < len && i + 1U < cap; i++) {
    dst[i] = (char)o->val.str[i + 1U];
    dst[i + 1U] = '\0';
  }
}

int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result) {
  if (xlfn == xlGetName) {
    result->xltype = xltypeStr;
    result->val.str = g_dll_name;
    return xlretSuccess;
  }
  if (xlfn == xlFree) {
    return xlretSuccess;
  }
  if (xlfn == xlCoerce && count == 2 && (opers[0]->xltype & xltypeMask) == xltypeMulti) {
    *result = *opers[0];
    return xlretSuccess;
  }
  if (xlfn == xlfRegister && count >= FIXED_OPERS && g_reg_count < MAX_REG) {
    Reg *reg = &g_reg[g_reg_count];
    g_reg_count++;
    decode(opers[1], reg->proc, sizeof reg->proc);
    decode(opers[2], reg->types, sizeof reg->types);
    decode(opers[3], reg->name, sizeof reg->name);
    reg->nopers = count;
    result->xltype = xltypeNum;
    result->val.num = 1.0;
    return xlretSuccess;
  }
  return xlretFailed;
}

static void check(const char *what, int ok) {
  (void)printf("%s: %s\n", ok ? "ok  " : "FAIL", what);
  if (!ok) {
    g_failures++;
  }
}

static void multi(XLOPER12 *m, XLOPER12 *cells, const double *v, size_t n, int32_t rows, int32_t cols) {
  size_t i;
  (void)memset(m, 0, sizeof *m);
  for (i = 0U; i < n; i++) {
    (void)memset(&cells[i], 0, sizeof cells[i]);
    cells[i].xltype = xltypeNum;
    cells[i].val.num = v[i];
  }
  m->xltype = xltypeMulti;
  m->val.array.lparray = cells;
  m->val.array.rows = rows;
  m->val.array.columns = cols;
}

static int is_num_bits(const XLOPER12 *r, double want) {
  uint64_t got = 0U;
  uint64_t exp = 0U;
  (void)memcpy(&got, &r->val.num, sizeof got);
  (void)memcpy(&exp, &want, sizeof exp);
  return r->xltype == xltypeNum && got == exp;
}

static int is_err(const XLOPER12 *r, int32_t code) { return r->xltype == xltypeErr && r->val.err == code; }

static void load_fn(HMODULE dll, const char *name, void *dst, size_t size) {
  FARPROC p = GetProcAddress(dll, name);
  if (p == NULL) {
    (void)printf("FAIL: export %s missing\n", name);
    g_failures++;
    (void)memset(dst, 0, size);
    return;
  }
  (void)memcpy(dst, (const void *)&p, size);
}

static void check_registration(void) {
  static const Expect expect[] = {
#define XLL_UDF(shape, name, id, types, args, help, ah) {"xll_" #name, id, types},
#include "udf_list.h"
#undef XLL_UDF
  };
  size_t i;
  size_t j;
  check("registration count", g_reg_count == sizeof expect / sizeof expect[0]);
  for (i = 0U; i < sizeof expect / sizeof expect[0]; i++) {
    int seen = 0;
    char want[64];
    (void)snprintf(want, sizeof want, "MATOPTICAL.%s", expect[i].id);
    for (j = 0U; j < g_reg_count; j++) {
      if (strcmp(g_reg[j].proc, expect[i].proc) == 0) {
        seen++;
        check(expect[i].proc, strcmp(g_reg[j].name, want) == 0 && strcmp(g_reg[j].types, expect[i].types) == 0 &&
                                  (size_t)g_reg[j].nopers == FIXED_OPERS + strlen(expect[i].types) - 2U);
      }
    }
    check("registered once", seen == 1);
  }
}

static void check_udfs(HMODULE dll) {
  FnOsc osc;
  FnTerms terms;
  FnC4 c4;
  FnC6 c6;
  XLOPER12 m;
  XLOPER12 cells[8];
  XLOPER12 *r;
  RmMaterialsopticalComplex z = {0.0, 0.0};
  double want = 0.0;
  double oscv[4] = {0.3, 1.5, 0.2, 0.1};
  double termv[2] = {0.01, -2.0};
  double herz[6] = {1.5, 0.01, 0.001, 0.0001, 0.00001, 0.000001};
  void *p4 = oscv;
  void *p2 = termv;
  const double(*rows4)[4] = p4;
  const double(*rows2)[2] = p2;
  load_fn(dll, "xll_brendel_bormann", (void *)&osc, sizeof osc);
  load_fn(dll, "xll_cauchy", (void *)&terms, sizeof terms);
  load_fn(dll, "xll_conrady", (void *)&c4, sizeof c4);
  load_fn(dll, "xll_herzberger", (void *)&c6, sizeof c6);
  if (osc == NULL || terms == NULL || c4 == NULL || c6 == NULL) {
    return;
  }
  multi(&m, cells, oscv, 4U, 1, 4);
  (void)rm_materialsoptical_brendel_bormann(2.0, 9.0, 0.5, 0.05, rows4, 1U, &z, NULL);
  r = osc(2.0, 9.0, 0.5, 0.05, &m);
  check("brendel_bormann valid", r->xltype == xltypeMulti && r->val.array.columns == 2 &&
                                     is_num_bits(&r->val.array.lparray[0], z.re) &&
                                     is_num_bits(&r->val.array.lparray[1], z.im));
  check("brendel_bormann invalid", is_err(osc(-1.0, 9.0, 0.5, 0.05, &m), xlerrNum));
  multi(&m, cells, oscv, 3U, 1, 3);
  check("brendel_bormann shape", is_err(osc(2.0, 9.0, 0.5, 0.05, &m), xlerrNum));
  multi(&m, cells, termv, 2U, 1, 2);
  (void)rm_materialsoptical_cauchy(0.55, 1.5, rows2, 1U, &want, NULL);
  check("cauchy valid", is_num_bits(terms(0.55, 1.5, &m), want));
  check("cauchy invalid", is_err(terms(-1.0, 1.5, &m), xlerrNum));
  m.val.array.lparray[1].xltype = xltypeNil;
  check("cauchy non-number cell", is_err(terms(0.55, 1.5, &m), xlerrValue));
  (void)rm_materialsoptical_conrady(0.55, 1.5, 0.01, 0.001, &want, NULL);
  check("conrady valid", is_num_bits(c4(0.55, 1.5, 0.01, 0.001), want));
  check("conrady invalid", is_err(c4(-1.0, 1.5, 0.01, 0.001), xlerrNum));
  {
    XLOPER12 hc[6];
    void *p6 = herz;
    const double(*rows6)[6] = p6;
    multi(&m, hc, herz, 6U, 2, 3);
    (void)rm_materialsoptical_herzberger(0.55, rows6, &want, NULL);
    check("herzberger valid", is_num_bits(c6(0.55, &m), want));
    check("herzberger invalid", is_err(c6(-1.0, &m), xlerrNum));
  }
}

int main(int argc, char **argv) {
  wchar_t path[MAX_PATH];
  wchar_t full[MAX_PATH];
  HMODULE dll;
  int (*open_fn)(void) = NULL;
  if (argc < 2 || MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) == 0) {
    (void)puts("usage: harness <xll> [fixture_results.tsv fixtures-dir]");
    return 2;
  }
  dll = GetFullPathNameW(path, MAX_PATH, full, NULL) == 0U ? NULL : LoadLibraryW(full);
  check("LoadLibraryW", dll != NULL);
  if (dll == NULL) {
    return 1;
  }
  load_fn(dll, "xlAutoOpen", (void *)&open_fn, sizeof open_fn);
  if (open_fn != NULL) {
    check("xlAutoOpen returns 1", open_fn() == 1);
    check_registration();
    check_udfs(dll);
  }
  (void)printf("harness: %d failure(s)\n", g_failures);
  return g_failures == 0 ? 0 : 1;
}
