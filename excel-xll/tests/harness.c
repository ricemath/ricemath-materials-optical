/* Console harness: a stand-in for the Excel callback, loads the XLL, checks the registration and the UDFs. */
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
#include "harness.h"
#define FIXED_OPERS 10
typedef XLOPER12 *(*FnOsc)(double, double, double, double, XLOPER12 *);
typedef XLOPER12 *(*FnTerms)(double, double, XLOPER12 *);
typedef XLOPER12 *(*FnC4)(double, double, double, double);
typedef XLOPER12 *(*FnC6)(double, XLOPER12 *);
__declspec(dllexport) int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result);
Reg g_reg[MAX_REG];
size_t g_reg_count;
static int g_failures;
static XCHAR g_dll_name[16] = {10, 'h', 'a', 'r', 'n', 'e', 's', 's', '.', 'x', 'l'};
static void decode(const XLOPER12 *o, char *dst, size_t cap) {
  size_t i;
  dst[0] = '\0';
  for (i = 0U; (o->xltype & xltypeMask) == xltypeStr && i < o->val.str[0] && i + 1U < cap; i++) {
    dst[i] = (char)o->val.str[i + 1U]; dst[i + 1U] = '\0'; }
}
int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result) {
  if (xlfn == xlGetName) { result->xltype = xltypeStr; result->val.str = g_dll_name; return xlretSuccess; }
  if (xlfn == xlFree) { return xlretSuccess; }
  if (xlfn == xlCoerce && count == 2 && ((opers[0]->xltype & xltypeMask) == xltypeMulti || (opers[0]->xltype & xltypeMask) == xltypeStr)) {
    *result = *opers[0]; return xlretSuccess;
  }
  if (xlfn == xlfRegister && count >= FIXED_OPERS && g_reg_count < MAX_REG) {
    Reg *reg = &g_reg[g_reg_count++];
    decode(opers[1], reg->proc, sizeof reg->proc);
    decode(opers[2], reg->types, sizeof reg->types);
    decode(opers[3], reg->name, sizeof reg->name);
    result->xltype = xltypeNum; result->val.num = 1.0; return xlretSuccess;
  }
  return xlretFailed;
}
void check(const char *what, int ok) {
  (void)printf("%s: %s\n", ok ? "ok  " : "FAIL", what); g_failures += ok ? 0 : 1;
}
static XLOPER12 *multi(XLOPER12 *m, XLOPER12 *cells, const double *v, size_t n, int32_t cols) {
  size_t i;
  (void)memset(m, 0, sizeof *m);
  for (i = 0U; i < n; i++) { (void)memset(&cells[i], 0, sizeof cells[i]); cells[i].xltype = xltypeNum; cells[i].val.num = v[i]; }
  m->xltype = xltypeMulti; m->val.array.lparray = cells; m->val.array.rows = (int32_t)n / cols; m->val.array.columns = cols;
  return m;
}
static int is_num_bits(const XLOPER12 *r, double want) {
  uint64_t got = 0U; uint64_t exp = 0U;
  (void)memcpy(&got, &r->val.num, sizeof got);
  (void)memcpy(&exp, &want, sizeof exp);
  return r->xltype == xltypeNum && got == exp;
}
static int is_err(const XLOPER12 *r, int32_t code) { return r->xltype == xltypeErr && r->val.err == code; }
void load_fn(HMODULE dll, const char *name, void *dst) {
  FARPROC p = GetProcAddress(dll, name);
  check(name, p != NULL);
  (void)memcpy(dst, (const void *)&p, sizeof p);
}
const Reg *find_reg(const char *proc) {
  size_t j;
  for (j = 0U; j < g_reg_count; j++) { if (strcmp(g_reg[j].proc, proc) == 0) { return &g_reg[j]; } }
  return NULL;
}
static void check_registration(void) {
  static const char *const expect[][3] = {
#define XLL_UDF(shape, name, id, types, args, help, ah) {"xll_" #name, "MATOPTICAL." id, types},
#include "udf_list.h"
#undef XLL_UDF
#define XLL_UDFU(shape, outs, name, id, types, args, help, ah) {"xll_" #name "_u", "MATOPTICAL." id, types},
#define XLL_UDFM(shape, outs, name, id, types, args, help, ah) {"xll_" #name "_u", "MATOPTICAL." id, types},
#include "udf_u_list.h"
#undef XLL_UDFU
#undef XLL_UDFM
  };
  size_t i; size_t j;
  check("registration count", g_reg_count == sizeof expect / sizeof expect[0]);
  for (i = 0U; i < sizeof expect / sizeof expect[0]; i++) {
    int seen = 0;
    for (j = 0U; j < g_reg_count; j++) {
      seen += strcmp(g_reg[j].proc, expect[i][0]) == 0 && strcmp(g_reg[j].name, expect[i][1]) == 0 && strcmp(g_reg[j].types, expect[i][2]) == 0;
    }
    check(expect[i][0], seen == 1);
  }
}
/* Given the C version, when the UDF runs twice, then both text results match. */
static void check_version(HMODULE dll) {
  XLOPER12 *(*version)(void) = NULL;
  char got[256];
  const Reg *reg = find_reg("xll_version");
  load_fn(dll, "xll_version", (void *)&version);
  check("version registration", reg != NULL && strcmp(reg->name, "MATOPTICAL.VERSION") == 0 && strcmp(reg->types, "Q$") == 0);
  if (version == NULL) { return; }
  for (size_t i = 0U; i < 2U; i++) {
    decode(version(), got, sizeof got);
    check("version text equals C version", strcmp(got, rm_materialsoptical_version()) == 0);
  }
}
static void check_udfs(HMODULE dll) {
  FnOsc osc = NULL; FnTerms terms = NULL; FnC4 c4 = NULL; FnC6 c6 = NULL;
  XLOPER12 m; XLOPER12 cells[8]; XLOPER12 *r;
  RmMaterialsopticalComplex z = {0.0, 0.0};
  double want = 0.0;
  const double rows4[1][4] = {{0.3, 1.5, 0.2, 0.1}};
  const double rows2[1][2] = {{0.01, -2.0}};
  const double rows6[1][6] = {{1.5, 0.01, 0.001, 0.0001, 0.00001, 0.000001}};
  load_fn(dll, "xll_brendel_bormann", (void *)&osc); load_fn(dll, "xll_cauchy", (void *)&terms);
  load_fn(dll, "xll_conrady", (void *)&c4); load_fn(dll, "xll_herzberger", (void *)&c6);
  if (osc == NULL || terms == NULL || c4 == NULL || c6 == NULL) { return; }
  (void)rm_materialsoptical_brendel_bormann(2.0, 9.0, 0.5, 0.05, rows4, 1U, &z, NULL);
  r = osc(2.0, 9.0, 0.5, 0.05, multi(&m, cells, rows4[0], 4U, 4));
  check("brendel_bormann valid", r->xltype == xltypeMulti && r->val.array.columns == 2 && is_num_bits(&r->val.array.lparray[0], z.re) &&
                                     is_num_bits(&r->val.array.lparray[1], z.im));
  check("brendel_bormann invalid", is_err(osc(-1.0, 9.0, 0.5, 0.05, &m), xlerrNum));
  (void)rm_materialsoptical_cauchy(0.55, 1.5, rows2, 1U, &want, NULL);
  check("cauchy valid", is_num_bits(terms(0.55, 1.5, multi(&m, cells, rows2[0], 2U, 2)), want));
  check("cauchy invalid", is_err(terms(-1.0, 1.5, &m), xlerrNum));
  (void)rm_materialsoptical_conrady(0.55, 1.5, 0.01, 0.001, &want, NULL);
  check("conrady valid", is_num_bits(c4(0.55, 1.5, 0.01, 0.001), want));
  check("conrady invalid", is_err(c4(-1.0, 1.5, 0.01, 0.001), xlerrNum));
  (void)rm_materialsoptical_herzberger(0.55, rows6, &want, NULL);
  check("herzberger valid", is_num_bits(c6(0.55, multi(&m, cells, rows6[0], 6U, 3)), want));
  check("herzberger invalid", is_err(c6(-1.0, &m), xlerrNum));
}
/* A C export of the header (no f32 variant, no error helper) without a UDF row fails and is named. */
static void export_row(const char *line) {
  static const char prefix[] = "int32_t rm_materialsoptical_";
  const char *end = strchr(line, '(');
  const char *name = line + sizeof prefix - 1U;
  char proc[96] = "xll_";
  size_t len;
  if (strncmp(line, prefix, sizeof prefix - 1U) != 0 || end == NULL) { return; }
  len = (size_t)(end - name);
  if ((len > 4U && strncmp(name + len - 4U, "_f32", 4U) == 0) || strncmp(name, "error_kind", 10U) == 0 || len > 80U) { return; }
  (void)strncat(proc, name, len);
  check(proc, find_reg(proc) != NULL);
}
static void check_exports(const char *fixtures) {
  char path[MAX_PATH]; char line[1024];
  FILE *fp;
  (void)snprintf(path, sizeof path, "%s/../../capi/include/ricemath_materialsoptical.h", fixtures);
  fp = fopen(path, "r");
  check("header opens", fp != NULL);
  while (fp != NULL && fgets(line, sizeof line, fp) != NULL) { export_row(line); }
  if (fp != NULL) { (void)fclose(fp); }
}
int main(int argc, char **argv) {
  wchar_t path[MAX_PATH]; wchar_t full[MAX_PATH];
  HMODULE dll = NULL;
  int (*open_fn)(void) = NULL;
  if (argc > 1 && MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) != 0 && GetFullPathNameW(path, MAX_PATH, full, NULL) != 0U) {
    dll = LoadLibraryW(full);
  }
  check("LoadLibraryW", dll != NULL);
  if (dll == NULL) { return 1; }
  load_fn(dll, "xlAutoOpen", (void *)&open_fn);
  if (open_fn != NULL) {
    check("xlAutoOpen returns 1", open_fn() == 1); check_registration(); check_udfs(dll); check_version(dll);
    check_exports(argc > 3 ? argv[3] : "tests/fixtures");
    doc_check(dll);
    uref_check(dll, argc > 3 ? argv[3] : "tests/fixtures");
    replay(dll, argc > 2 ? argv[2] : "");
  }
  (void)printf("harness: %d failure(s)\n", g_failures);
  return g_failures == 0 ? 0 : 1;
}
