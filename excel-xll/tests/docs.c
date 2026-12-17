/* Document check: the example lines of docs/excel-xll.md equal the output of the exported UDFs, and the document names every registered id. A part of the harness. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h>
#include <libloaderapi.h>
#include <minwindef.h>
#include "xll_abi.h"
#include "harness.h"
#define DOC_PATH "docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_MAX 131072U
#define DOC_LINES 8U
#define DOC_LINE 160U
typedef XLOPER12 *(*DocFn4)(double, double, double, double);
typedef XLOPER12 *(*DocFn1)(double);
typedef XLOPER12 *(*DocFn3)(double, double, double);
static char g_doc[DOC_MAX];
static void doc_value(char *dst, size_t cap, const XLOPER12 *r) {
  if (r->xltype == xltypeNum) { (void)snprintf(dst, cap, "%.12g", r->val.num); }
  else if (r->xltype == xltypeErr && r->val.err == xlerrNum) { (void)snprintf(dst, cap, "#NUM!"); }
  else { (void)snprintf(dst, cap, "unexpected result type %u", (unsigned)r->xltype); }
}
/* The example lines, made by calling the exported UDFs. */
static size_t doc_example(HMODULE dll, char (*out)[DOC_LINE]) {
  DocFn4 conrady = NULL; DocFn1 energy = NULL; DocFn3 group = NULL;
  char val[64];
  load_fn(dll, "xll_conrady", (void *)&conrady); load_fn(dll, "xll_photon_energy_ev", (void *)&energy);
  load_fn(dll, "xll_group_index", (void *)&group);
  if (conrady == NULL || energy == NULL || group == NULL) { return 0U; }
  doc_value(val, sizeof val, conrady(0.55, 1.5, 0.01, 0.001));
  (void)snprintf(out[0], DOC_LINE, "=MATOPTICAL.CONRADY(0.55,1.5,0.01,0.001) -> %s", val);
  doc_value(val, sizeof val, energy(0.55));
  (void)snprintf(out[1], DOC_LINE, "=MATOPTICAL.PHOTON_ENERGY_EV(0.55) -> %s", val);
  doc_value(val, sizeof val, group(0.55, 1.5, -0.1));
  (void)snprintf(out[2], DOC_LINE, "=MATOPTICAL.GROUP_INDEX(0.55,1.5,-0.1) -> %s", val);
  doc_value(val, sizeof val, conrady(-1.0, 1.5, 0.01, 0.001));
  (void)snprintf(out[3], DOC_LINE, "=MATOPTICAL.CONRADY(-1,1.5,0.01,0.001) -> %s", val);
  return 4U;
}
static int doc_read(void) {
  FILE *fp = fopen(DOC_PATH, "rb");
  size_t n;
  if (fp == NULL) { return 0; }
  n = fread(g_doc, 1U, DOC_MAX - 1U, fp);
  g_doc[n] = '\0';
  (void)fclose(fp);
  return n > 0U;
}
/* Compare the lines of the text block that follows the marker. */
static void doc_compare(char (*want)[DOC_LINE], size_t count) {
  const char *p = strstr(g_doc, DOC_MARKER);
  size_t i;
  int equal = p != NULL;
  if (p != NULL) { p = strstr(p, "```text\n"); }
  equal = equal && p != NULL;
  if (p != NULL) { p += 8; }
  for (i = 0U; equal && i < count; i++) {
    const char *eol = strchr(p, '\n');
    char have[DOC_LINE];
    size_t len = eol == NULL ? strlen(p) : (size_t)(eol - p);
    (void)snprintf(have, sizeof have, "%.*s", (int)(len < DOC_LINE - 1U ? len : DOC_LINE - 1U), p);
    if (strcmp(have, want[i]) != 0) {
      (void)printf("DOC differs at example line %u\n  document: %s\n  xll:      %s\n", (unsigned)(i + 1U), have, want[i]);
      equal = 0;
    }
    p = eol == NULL ? p + len : eol + 1;
  }
  if (equal && strncmp(p, "```", 3U) != 0) { (void)printf("DOC has more example lines than the harness\n"); equal = 0; }
  check("document example equals the XLL output", equal);
}
void doc_check(HMODULE dll) {
  char want[DOC_LINES][DOC_LINE];
  size_t count;
  size_t j;
  int named = 1;
  check("document opens", doc_read());
  if (g_doc[0] == '\0') { return; }
  count = doc_example(dll, want);
  doc_compare(want, count);
  for (j = 0U; j < g_reg_count; j++) {
    char id[80];
    (void)snprintf(id, sizeof id, "`%s`", g_reg[j].name);
    if (strstr(g_doc, id) == NULL) { (void)printf("DOC lacks %s\n", g_reg[j].name); named = 0; }
  }
  check("document names every registered id", named);
}
