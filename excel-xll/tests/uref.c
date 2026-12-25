/* Reference check of the _U UDFs: tests/data/uncertain_reference.tsv through the registered UDFs. A part of the harness. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <minwindef.h>
#include "xll_abi.h"
#include "harness.h"
#define UREF_LINE 4096U
#define UREF_ARGS 6U
#define UREF_WORDS 9U
typedef XLOPER12 *(*Fn2)(double, double);
typedef XLOPER12 *(*Fn3)(double, double, double);
typedef XLOPER12 *(*Fn4)(double, double, double, double);
typedef XLOPER12 *(*Fn6)(double, double, double, double, double, double);
typedef XLOPER12 *(*Fn8)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(*Fn12)(double, double, double, double, double, double, double, double, double, double, double, double);
/* Split a line at tabs in place; the number of words. */
static size_t split(char *line, char **word, size_t cap, char sep) {
  size_t n = 0U;
  char *p = line;
  while (n < cap) {
    word[n++] = p;
    p = strchr(p, sep);
    if (p == NULL) { break; }
    *p++ = '\0';
  }
  return n;
}
static size_t numbers(char *text, double *dst) {
  char *word[UREF_ARGS];
  size_t i;
  const size_t n = split(text, word, UREF_ARGS, ',');
  for (i = 0U; i < n; i++) { dst[i] = strtod(word[i], NULL); }
  return n;
}
#define UREF_CALL(T, ...) { T f = NULL; (void)memcpy((void *)&f, (const void *)&fn, sizeof f); return f(__VA_ARGS__); }
static XLOPER12 *call_u(const void *fn, double material, const double *a, const double *s, size_t n) {
  if (material >= 0.0) { UREF_CALL(Fn3, material, a[0], s[0]) }
  switch (n) {
    case 1U: UREF_CALL(Fn2, a[0], s[0])
    case 2U: UREF_CALL(Fn4, a[0], a[1], s[0], s[1])
    case 3U: UREF_CALL(Fn6, a[0], a[1], a[2], s[0], s[1], s[2])
    case 4U: UREF_CALL(Fn8, a[0], a[1], a[2], a[3], s[0], s[1], s[2], s[3])
    default: UREF_CALL(Fn12, a[0], a[1], a[2], a[3], a[4], a[5], s[0], s[1], s[2], s[3], s[4], s[5])
  }
}
static int close_to(double got, double want, double tol) {
  const double diff = got > want ? got - want : want - got;
  const double mag = want > 0.0 ? want : -want;
  return diff <= tol * mag || diff <= 1e-13;
}
static void one_row(HMODULE dll, char **w, size_t *checked) {
  char name[96]; char proc[112]; char args[UREF_LINE]; char sds[UREF_LINE];
  double a[UREF_ARGS] = {0.0}; double s[UREF_ARGS] = {0.0};
  char *end = NULL;
  const double want_sd = strtod(w[7], &end);
  const double tol = strtod(w[8], NULL);
  const double want_val = strtod(w[5], NULL);
  const size_t comp = (size_t)strtoul(w[4], NULL, 10);
  const size_t len = strlen(w[0]);
  const double material = strcmp(w[0], "refractive_index_u") == 0 ? strtod(w[1], NULL) : -1.0;
  void *fn = NULL;
  const XLOPER12 *r;
  size_t n;
  if (end == w[7] || len < 3U || len > 90U || strcmp(w[0], "nk_from_permittivity_u") == 0) { return; }
  (void)snprintf(name, sizeof name, "%s", w[0]);
  (void)snprintf(proc, sizeof proc, "xll_%s", name);
  (void)snprintf(args, sizeof args, "%s", w[2]); (void)snprintf(sds, sizeof sds, "%s", w[3]);
  n = numbers(args, a);
  if (numbers(sds, s) != n || find_reg(proc) == NULL) { return; }
  load_fn(dll, proc, (void *)&fn);
  r = fn == NULL ? NULL : call_u(fn, material, a, s, n);
  (*checked)++;
  check(proc, r != NULL && r->xltype == xltypeMulti && r->val.array.columns == 3 && comp < (size_t)r->val.array.rows &&
                  r->val.array.lparray[3U * comp].xltype == xltypeNum && close_to(r->val.array.lparray[3U * comp].val.num, want_val, tol) &&
                  close_to(r->val.array.lparray[3U * comp + 1U].val.num, want_sd, tol));
}
void uref_check(HMODULE dll, const char *fixtures) {
  char path[MAX_PATH]; char line[UREF_LINE];
  char *word[UREF_WORDS];
  size_t checked = 0U;
  FILE *fp;
  (void)snprintf(path, sizeof path, "%s/../data/uncertain_reference.tsv", fixtures);
  fp = fopen(path, "r");
  check("uncertain reference opens", fp != NULL);
  while (fp != NULL && fgets(line, sizeof line, fp) != NULL) {
    char *eol = strpbrk(line, "\r\n");
    if (eol != NULL) { *eol = '\0'; }
    if (line[0] != '#' && strncmp(line, "function", 8U) != 0 && split(line, word, UREF_WORDS, '\t') == UREF_WORDS && strlen(word[0]) > 2U &&
        strcmp(word[0] + strlen(word[0]) - 2U, "_u") == 0) {
      one_row(dll, word, &checked);
    }
  }
  if (fp != NULL) { (void)fclose(fp); }
  check("uncertain reference rows checked", checked > 20U);
}
