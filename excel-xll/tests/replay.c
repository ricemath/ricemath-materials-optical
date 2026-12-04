/* Replay of the results file (the R lines of the fixture rows) through the registered UDFs. Included by harness.c. */
#define REP_FUNCS 46U
#define REP_ARGS 4200U
#define REP_TEXT 4096U
#define REP_CELLS 1024U
#define REP_RES 1100U
#define REP_LINE 262144U
#define REP_SHOW 10U
/* The function number of a line is the index here, in the order of the export lines of the C header. */
static const char *const k_names[REP_FUNCS] = {
    "brendel_bormann", "cauchy", "conrady", "herzberger", "cauchy_derivatives", "conrady_derivatives", "herzberger_derivatives",
    "group_index", "group_velocity_dispersion", "dispersion_parameter", "abbe_number", "gas", "retro", "exotic", "gas_derivatives",
    "retro_derivatives", "exotic_derivatives", "parse_formula", "parse_tabulated", "nk_from_permittivity", "permittivity_from_nk",
    "absorption_coefficient", "photon_energy_ev", "wavelength_um", "extinction_coefficient", "wavenumber_per_cm",
    "wavelength_from_wavenumber_um", "frequency_thz", "wavelength_from_frequency_um", "drude", "tauc_lorentz", "lorentz",
    "drude_lorentz", "polynomial", "polynomial_derivatives", "sellmeier", "sellmeier2", "sellmeier_derivatives", "formula4",
    "formula4_derivatives", "evaluate", "material", "find", "refractive_index", "interpolate_nk", "kk_eps1"};
static const char k_hex[] = "0123456789abcdef";
static size_t g_cov[REP_FUNCS];
static size_t g_total;
static size_t g_f32;
static size_t g_unreg;
static size_t g_skip;
static size_t g_same;
static size_t g_diff;
static uint64_t g_abits[REP_ARGS];
static uint64_t g_want[REP_RES];
static double g_args[REP_ARGS];
static XLOPER12 g_in[REP_CELLS];
static XCHAR g_str[REP_TEXT + 1U];
static char g_line[REP_LINE];
static void show_diff(const char *name, const char *id, const char *why) {
  if (g_diff < REP_SHOW) { (void)printf("DIFF %s case %s: %s\n", name, id, why); }
  g_diff++;
}
static int hex16(const char *s, uint64_t *v) {
  size_t i;
  *v = 0U;
  for (i = 0U; i < 16U; i++) {
    const char *p = s[i] == '\0' ? NULL : strchr(k_hex, s[i]);
    if (p == NULL) { return 0; }
    *v = (*v << 4) | (uint64_t)(p - k_hex);
  }
  return 1;
}
/* A list of 16 digit hex words, or "-" for none; a "-" field is none, not hex. */
static int hex_list(const char *s, uint64_t *dst, size_t cap, size_t *count) {
  *count = 0U;
  if (strcmp(s, "-") == 0) { return 1; }
  while (*s != '\0') {
    if (*count >= cap || !hex16(s, &dst[*count])) { return 0; }
    (*count)++; s += 16;
    if (*s == ',') { s++; }
  }
  return 1;
}
static size_t split(char *line, char **f, size_t max) {
  size_t n = 0U;
  while (n < max && line != NULL) {
    f[n++] = line; line = strchr(line, '\t');
    if (line != NULL) { *line++ = '\0'; }
  }
  return n;
}
static int64_t parse_int(const char *s) {
  const int neg = *s == '-';
  int64_t v = 0;
  for (s += neg; *s >= '0' && *s <= '9'; s++) { v = v * 10 + (*s - '0'); }
  return neg ? -v : v;
}
static const Reg *find_reg(const char *proc) {
  size_t j;
  for (j = 0U; j < g_reg_count; j++) { if (strcmp(g_reg[j].proc, proc) == 0) { return &g_reg[j]; } }
  return NULL;
}
static void fill_text(XLOPER12 *q, const double *pay, size_t m) {
  size_t i;
  g_str[0] = (XCHAR)m;
  for (i = 0U; i < m; i++) { g_str[i + 1U] = (XCHAR)pay[i]; }
  q->xltype = xltypeStr; q->val.str = g_str;
}
static void fill_cells(XLOPER12 *q, const double *pay, size_t m) {
  size_t i;
  for (i = 0U; i < m; i++) { g_in[i].xltype = xltypeNum; g_in[i].val.num = pay[i]; }
  q->xltype = xltypeMulti; q->val.array.lparray = g_in;
  q->val.array.rows = m == 0U ? 0 : 1; q->val.array.columns = (int32_t)m;
}
/* Put the flat argument list in the order of the UDF parameters; 0 if this row cannot be replayed (too large, not ASCII). */
static int marshal(const char *name, const char *types, const double *a, size_t n, double *d, XLOPER12 *q) {
  const int tab = strcmp(name, "parse_tabulated") == 0;
  const int text = tab || strcmp(name, "parse_formula") == 0 || strcmp(name, "find") == 0;
  size_t head = 0U; size_t i; size_t m;
  for (i = 1U; types[i] != '$'; i++) { head += types[i] == 'B'; }
  if (n < head) { return 0; }
  for (i = 0U; i < head; i++) { d[i] = a[i]; }
  if (tab) { d[1] = a[0]; d[0] = 0.0; }
  if (strcmp(name, "evaluate") == 0) { d[2] = a[1]; }
  m = n - head;
  for (i = 0U; text && i < m; i++) { if (a[head + i] >= 128.0) { return 0; } }
  if (strchr(types + 1, 'Q') == NULL) { return m == 0U; }
  if (m > (text ? REP_TEXT : REP_CELLS)) { return 0; }
  if (text) { fill_text(q, a + head, m); } else { fill_cells(q, a + head, m); }
  return 1;
}
/* The call by the type text of the registration; the parameters are doubles and one XLOPER12 pointer. */
static XLOPER12 *call_udf(FARPROC p, const char *types, const double *d, XLOPER12 *q) {
  if (strcmp(types, "QB$") == 0) { XLOPER12 *(*f)(double) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(d[0]); }
  if (strcmp(types, "QBB$") == 0) { XLOPER12 *(*f)(double, double) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(d[0], d[1]); }
  if (strcmp(types, "QBBB$") == 0) { XLOPER12 *(*f)(double, double, double) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(d[0], d[1], d[2]); }
  if (strcmp(types, "QBBBB$") == 0) { XLOPER12 *(*f)(double, double, double, double) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(d[0], d[1], d[2], d[3]); }
  if (strcmp(types, "QBBBBBB$") == 0) { XLOPER12 *(*f)(double, double, double, double, double, double) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(d[0], d[1], d[2], d[3], d[4], d[5]); }
  if (strcmp(types, "QQ$") == 0) { XLOPER12 *(*f)(XLOPER12 *) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(q); }
  if (strcmp(types, "QBQ$") == 0) { XLOPER12 *(*f)(double, XLOPER12 *) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(d[0], q); }
  if (strcmp(types, "QBBQ$") == 0) { XLOPER12 *(*f)(double, double, XLOPER12 *) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(d[0], d[1], q); }
  if (strcmp(types, "QBBBBQ$") == 0) { XLOPER12 *(*f)(double, double, double, double, XLOPER12 *) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(d[0], d[1], d[2], d[3], q); }
  if (strcmp(types, "QBQB$") == 0) { XLOPER12 *(*f)(double, XLOPER12 *, double) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(d[0], q, d[2]); }
  if (strcmp(types, "QQB$") == 0) { XLOPER12 *(*f)(XLOPER12 *, double) = NULL; (void)memcpy((void *)&f, (const void *)&p, sizeof f); return f(q, d[1]); }
  return NULL;
}
static int num_is(const XLOPER12 *c, uint64_t bits) {
  uint64_t got = 0U;
  (void)memcpy(&got, &c->val.num, sizeof got);
  return c->xltype == xltypeNum && got == bits;
}
/* Status 0: the same bits (one number, or a one-row array); an error status: the mapped Excel error. */
static int same(const XLOPER12 *r, size_t n, uint32_t status) {
  size_t i;
  if (status != 0U) {
    const uint32_t kind = status & 0xFFU;
    return r->xltype == xltypeErr && r->val.err == (kind == 1U || kind == 2U ? xlerrNum : xlerrValue);
  }
  if (n == 1U) { return num_is(r, g_want[0]); }
  if (n == 0U || r->xltype != xltypeMulti || r->val.array.rows != 1 || (size_t)r->val.array.columns != n) { return 0; }
  for (i = 0U; i < n; i++) { if (!num_is(&r->val.array.lparray[i], g_want[i])) { return 0; } }
  return 1;
}
static void replay_row(HMODULE dll, char **f, size_t idx) {
  const Reg *reg; FARPROC p; XLOPER12 q; const XLOPER12 *r;
  double d[6] = {0.0};
  size_t na = 0U; size_t nw = 0U; size_t i;
  char proc[96];
  (void)memset(&q, 0, sizeof q);
  (void)snprintf(proc, sizeof proc, "xll_%s", k_names[idx]);
  reg = find_reg(proc);
  if (reg == NULL) { g_unreg++; return; }
  p = GetProcAddress(dll, proc);
  if (p == NULL || !hex_list(f[4], g_abits, REP_ARGS, &na) || !hex_list(f[5], g_want, REP_RES, &nw)) { show_diff(k_names[idx], f[3], "unreadable row or missing export"); return; }
  for (i = 0U; i < na; i++) { (void)memcpy(&g_args[i], &g_abits[i], sizeof g_args[i]); }
  if (!marshal(k_names[idx], reg->types, g_args, na, d, &q)) { g_skip++; return; }
  r = call_udf(p, reg->types, d, &q);
  g_cov[idx]++;
  if (r != NULL && same(r, nw, (uint32_t)parse_int(f[6]))) { g_same++; } else { show_diff(k_names[idx], f[3], "result differs from the results file"); }
}
static void replay_line(HMODULE dll, char *line) {
  char *f[8];
  size_t idx;
  const size_t length = strcspn(line, "\r\n");
  if (length >= REP_LINE) { show_diff("?", "?", "line exceeds buffer"); return; }
  line[length] = '\0';
  if (split(line, f, 8U) != 8U || strcmp(f[0], "R") != 0 || f[1][0] != 'f' || parse_int(f[2]) < 0 || (size_t)parse_int(f[2]) >= REP_FUNCS) {
    show_diff("?", "?", "malformed line"); return;
  }
  idx = (size_t)parse_int(f[2]); g_total++;
  if (strcmp(f[1], "f64") != 0) { g_f32++; return; }
  replay_row(dll, f, idx);
}
/* Every R line of a registered function must agree; unregistered functions are counted, not failed. */
static int64_t read_lines(HMODULE dll, FILE *fp) {
  int64_t end = -1;
  int c;
  while (fgets(g_line, sizeof g_line, fp) != NULL) {
    if (strncmp(g_line, "END ", 4U) == 0) {
      end = parse_int(g_line + 4);
    } else if (strchr(g_line, '\n') == NULL && !feof(fp)) {
      g_skip++; /* a line longer than the buffer: count it, drop the rest of it */
      for (c = fgetc(fp); c != '\n' && c != EOF; c = fgetc(fp)) {}
      if (c == EOF) { break; }
    } else {
      replay_line(dll, g_line);
    }
  }
  return end;
}
static void replay(HMODULE dll, const char *path) {
  FILE *fp = fopen(path, "r");
  int64_t end;
  size_t i;
  check("results file opens", fp != NULL);
  if (fp == NULL) { return; }
  end = read_lines(dll, fp);
  (void)fclose(fp);
  (void)printf("replay: %lu lines, %lu f64 same, %lu differences, %lu f32 not replayed, %lu of functions not registered yet, %lu skipped\n",
               (unsigned long)g_total, (unsigned long)g_same, (unsigned long)g_diff, (unsigned long)g_f32, (unsigned long)g_unreg, (unsigned long)g_skip);
  check("replay: no differences", g_diff == 0U);
  check("replay: END count", end == (int64_t)g_total);
  for (i = 0U; i < REP_FUNCS; i++) {
    char what[96];
    (void)snprintf(what, sizeof what, "xll_%s", k_names[i]);
    if (find_reg(what) != NULL) {
      (void)snprintf(what, sizeof what, "replay compared a row of %s", k_names[i]);
      check(what, g_cov[i] > 0U);
    }
  }
}
