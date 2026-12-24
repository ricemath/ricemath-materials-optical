/* MEX gateway over the C library of ricemath.materialsoptical (one translation unit).
 * Call: ricemath_materialsoptical_mex(name, args...). One output throws on a C status.
 * Two outputs return [] and a detail struct instead of throwing. The table is generated
 * by tools/matlab/gen_mex.py. Real arguments broadcast; a single argument selects _f32. */
#include <mex.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_materialsoptical_mex_table.h"
#include "ricemath_materialsoptical_mex_uncertain.h"

#define RM_MAX_DIMS 16U
#define RM_MAX_VEC 32U

static int rm_report;
static mxArray *rm_error;

static mxArray *rm_u64(uint64_t x)
{
    mxArray *a = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    if (a != NULL) { (void)memcpy(mxGetData(a), &x, sizeof x); }
    return a;
}
static mxArray *rm_bytes(const void *p, size_t n)
{
    char *buf = mxCalloc(n + 1U, 1);
    if (n != 0U && p != NULL) { (void)memcpy(buf, p, n); }
    mxArray *a = mxCreateString(buf != NULL ? buf : "");
    mxFree(buf);
    return a;
}
static mxArray *rm_row(const double *p, size_t n)
{
    mxArray *a = mxCreateDoubleMatrix(1, (mwSize)n, mxREAL);
    if (n != 0U && p != NULL && a != NULL) {
        (void)memcpy(mxGetData(a), p, n * sizeof(double));
    }
    return a;
}
static mxArray *rm_detail(int32_t status, const RmMaterialsopticalErrorDetail *d)
{
    const char *names[] = {"status", "kind_name", "field", "reason", "set", "expected", "found",
                           "index", "expected_value", "found_value"};
    const char *kind = rm_materialsoptical_error_kind_name(status);
    mxArray *s = mxCreateStructMatrix(1, 1, 10, names);
    mxSetField(s, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(s, 0, "kind_name", mxCreateString(kind != NULL ? kind : "unknown"));
    mxSetField(s, 0, "field", mxCreateString(d->field));
    mxSetField(s, 0, "reason", mxCreateString(d->reason));
    mxSetField(s, 0, "set", mxCreateDoubleScalar((double)d->set));
    mxSetField(s, 0, "expected", rm_u64(d->expected));
    mxSetField(s, 0, "found", rm_u64(d->found));
    mxSetField(s, 0, "index", rm_u64(d->index));
    mxSetField(s, 0, "expected_value", mxCreateDoubleScalar(d->expected_value));
    mxSetField(s, 0, "found_value", mxCreateDoubleScalar(d->found_value));
    return s;
}
static int rm_fail(const char *kind, const char *text)
{
    if (rm_report != 0) {
        RmMaterialsopticalErrorDetail d;
        const int32_t status = strcmp(kind, "invalid_input") == 0 ? 1 : 5;
        (void)memset(&d, 0, sizeof d);
        (void)snprintf(d.reason, sizeof d.reason, "%s", text);
        rm_error = rm_detail(status, &d);
        return 1;
    }
    char id[96];
    (void)snprintf(id, sizeof id, "ricemath:materialsoptical:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
    return 1;
}
static int rm_status(int32_t status, const RmMaterialsopticalErrorDetail *d)
{
    char text[256];
    const char *kind;
    if (status == 0) { return 0; }
    if (rm_report != 0) {
        rm_error = rm_detail(status, d);
        return 1;
    }
    kind = rm_materialsoptical_error_kind_name(status);
    (void)snprintf(text, sizeof text, "%s%s%s%s", (status & 255) == 2 ? "no value: " :
                   "invalid input ", d->field, d->field[0] != '\0' ? ": " : "", d->reason);
    return rm_fail(kind != NULL ? kind : "unknown_error", text);
}
static double rm_get(const void *p, int single, size_t i)
{
    if (p == NULL) { return 0.0; }
    return single != 0 ? (double)((const float *)p)[i] : ((const double *)p)[i];
}
static void rm_put(void *p, int single, size_t i, double x)
{
    if (single != 0) { ((float *)p)[i] = (float)x; } else { ((double *)p)[i] = x; }
}
static int rm_vector(const mxArray *arg)
{
    return mxGetNumberOfDimensions(arg) == 2 &&
           (mxIsEmpty(arg) || mxGetM(arg) == 1 || mxGetN(arg) == 1);
}
static int rm_argument(const RmEntry *e, const mxArray *arg, char kind)
{
    const size_t n = mxGetNumberOfElements(arg);
    if (kind == 'm') {
        if (!mxIsStruct(arg)) { return rm_fail("invalid_input", "material must be a struct"); }
        return 0;
    }
    if (kind == 't') {
        if (!mxIsUint8(arg) || !rm_vector(arg)) {
            return rm_fail("invalid_input", "text must be UTF-8 bytes");
        }
        return 0;
    }
    if (!(mxIsDouble(arg) || mxIsSingle(arg)) || mxIsSparse(arg) ||
        (kind != 'c' && mxIsComplex(arg))) {
        return rm_fail("invalid_input", "arguments must be dense real arrays");
    }
    if ((kind == 's' || kind == 'v') &&
        (!rm_vector(arg) || (kind == 's' && n % e->veclen != 0U) ||
         (kind == 'v' && n != e->veclen))) {
        return rm_fail("invalid_input", "invalid vector length");
    }
    return 0;
}
static int rm_scan(const RmEntry *e, int nargs, const mxArray *args[], size_t *count,
                   const mxArray **shape)
{
    *count = 1U;
    *shape = NULL;
    if (nargs < 0 || (size_t)nargs != strlen(e->kinds)) {
        return rm_fail("invalid_input", "wrong number of arguments");
    }
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        const size_t n = mxGetNumberOfElements(args[i]);
        const char kind = e->kinds[i];
        if (rm_argument(e, args[i], kind) != 0) { return 1; }
        if (strchr("svtm", kind) != NULL) { continue; }
        if (n != 1U && *shape != NULL &&
            (mxGetNumberOfDimensions(args[i]) != mxGetNumberOfDimensions(*shape) ||
             memcmp(mxGetDimensions(args[i]), mxGetDimensions(*shape),
                    (size_t)mxGetNumberOfDimensions(*shape) * sizeof(mwSize)) != 0)) {
            return rm_fail("invalid_input", "arguments must have matching size");
        }
        if (n != 1U) { *shape = args[i]; *count = n; }
    }
    return 0;
}
static mxArray *rm_make(const RmEntry *e, const mxArray *shape, int single)
{
    mwSize dims[RM_MAX_DIMS + 1U] = {1, 1};
    mwSize nd = shape == NULL ? 2 : mxGetNumberOfDimensions(shape);
    if (nd < 2 || nd > RM_MAX_DIMS) {
        (void)rm_fail("invalid_input", "invalid number of dimensions");
        return NULL;
    }
    if (shape != NULL) {
        (void)memcpy(dims, mxGetDimensions(shape), (size_t)nd * sizeof(mwSize));
    }
    if (e->nout > 1U) {
        nd = shape == NULL ? nd : nd + 1U;
        dims[nd - 1U] = (mwSize)e->nout;
    }
    return mxCreateNumericArray(nd, dims, single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                e->cplx != 0 ? mxCOMPLEX : mxREAL);
}
static int rm_gather(const RmEntry *e, const mxArray *args[], size_t k, double *s, double *v)
{
    size_t pos = 0;
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        const char kind = e->kinds[i];
        const int sg = mxIsSingle(args[i]) ? 1 : 0;
        const size_t at = mxGetNumberOfElements(args[i]) == 1U ? 0U : k;
        if (kind == 'v') {
            for (size_t j = 0; j < e->veclen && j < RM_MAX_VEC; j++) {
                v[j] = rm_get(mxGetData(args[i]), sg, j);
            }
        }
        if (kind == 'v' || kind == 's' || kind == 't' || kind == 'm') { continue; }
        {
            const double value = rm_get(mxGetData(args[i]), sg, at);
            if (kind == 'u' && !(value >= 0.0 && value <= 255.0 &&
                                 value == (double)(uint8_t)value)) {
                return rm_fail("invalid_input", "formula must be an integer from 0 to 255");
            }
            s[pos++] = value;
        }
        if (kind == 'c') { s[pos++] = rm_get(mxGetImagData(args[i]), sg, at); }
    }
    return 0;
}
static void *rm_slice(const RmEntry *e, const mxArray *args[], size_t *n)
{
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        if (e->kinds[i] == 't') {
            *n = mxGetNumberOfElements(args[i]);
            uint8_t *bytes = mxCalloc(*n + 1U, sizeof(uint8_t));
            if (*n != 0U) { (void)memcpy(bytes, mxGetData(args[i]), *n); }
            return bytes;
        }
        if (e->kinds[i] == 's') {
            const size_t len = mxGetNumberOfElements(args[i]);
            double *vec = mxCalloc(len + 1U, sizeof(double));
            *n = len / e->veclen;
            for (size_t j = 0; j < len; j++) {
                vec[j] = rm_get(mxGetData(args[i]), mxIsSingle(args[i]) ? 1 : 0, j);
            }
            return vec;
        }
    }
    return NULL;
}
static int rm_bind(const RmEntry *e, const mxArray *args[], RmMaterialsopticalMaterial *m)
{
    const mxArray *arg = NULL;
    (void)memset(m, 0, sizeof *m);
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        if (e->kinds[i] == 'm') { arg = args[i]; }
    }
    if (arg == NULL) { return rm_fail("invalid_input", "material must be a struct"); }
    const mxArray *formula = mxGetField(arg, 0, "formula");
    const mxArray *coeff = mxGetField(arg, 0, "coefficients");
    const mxArray *range = mxGetField(arg, 0, "range_um");
    const mxArray *name = mxGetField(arg, 0, "name");
    const mxArray *refs = mxGetField(arg, 0, "references");
    if (name == NULL || refs == NULL || !mxIsUint8(name) || !mxIsUint8(refs)) {
        return rm_fail("invalid_input", "material text must be UTF-8 bytes");
    }
    m->name = mxGetData(name);
    m->name_len = mxGetNumberOfElements(name);
    m->references = mxGetData(refs);
    m->references_len = mxGetNumberOfElements(refs);
    if (formula == NULL || coeff == NULL || range == NULL || !mxIsDouble(coeff) ||
        !mxIsDouble(range) || mxGetNumberOfElements(range) != 2U) {
        return rm_fail("invalid_input", "material struct is incomplete");
    }
    const double number = mxGetScalar(formula);
    if (!(number >= 0.0 && number <= 255.0 && number == (double)(uint8_t)number)) {
        return rm_fail("invalid_input", "formula must be an integer from 0 to 255");
    }
    m->formula = (uint8_t)number;
    m->coefficients = (const double *)mxGetData(coeff);
    m->coefficients_len = mxGetNumberOfElements(coeff);
    (void)memcpy(m->range_um, mxGetData(range), sizeof m->range_um);
    return 0;
}
static int rm_formula(const RmMaterialsopticalFormulaEntry *e, mxArray *plhs[])
{
    const char *names[] = {"formula", "range_um", "coefficients", "count", "references"};
    mxArray *s = mxCreateStructMatrix(1, 1, 5, names);
    mxSetField(s, 0, "formula", mxCreateDoubleScalar((double)e->formula));
    mxSetField(s, 0, "range_um", rm_row(e->range_um, 2U));
    mxSetField(s, 0, "coefficients", rm_row(e->coefficients, 17U));
    mxSetField(s, 0, "count", mxCreateDoubleScalar((double)e->count));
    mxSetField(s, 0, "references", rm_bytes(e->references, e->references_len));
    plhs[0] = s;
    return 0;
}
static int rm_optional(const RmMaterialsopticalOptionalMaterial *e, mxArray *plhs[])
{
    const char *names[] = {"name", "formula", "coefficients", "range_um", "references"};
    const RmMaterialsopticalMaterial *m = &e->value;
    mxArray *s;
    if (e->present == 0) {
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        return 0;
    }
    s = mxCreateStructMatrix(1, 1, 5, names);
    mxSetField(s, 0, "name", rm_bytes(m->name, m->name_len));
    mxSetField(s, 0, "formula", mxCreateDoubleScalar((double)m->formula));
    mxSetField(s, 0, "coefficients", rm_row(m->coefficients, m->coefficients_len));
    mxSetField(s, 0, "range_um", rm_row(m->range_um, 2U));
    mxSetField(s, 0, "references", rm_bytes(m->references, m->references_len));
    plhs[0] = s;
    return 0;
}
static int rm_record(const RmEntry *e, const double *s, const void *slice, size_t n, mxArray *plhs[])
{
    RmMaterialsopticalErrorDetail d;
    (void)memset(&d, 0, sizeof d);
    if (e->form == 2) {
        RmMaterialsopticalFormulaEntry entry;
        const int32_t status = e->fn(0, s, slice, n, &entry, 0, NULL, &d);
        if (rm_status(status, &d) != 0) { return 1; }
        return rm_formula(&entry, plhs);
    }
    {
        RmMaterialsopticalOptionalMaterial opt;
        const int32_t status = e->fn(0, s, slice, n, &opt, 0, NULL, &d);
        if (rm_status(status, &d) != 0) { return 1; }
        return rm_optional(&opt, plhs);
    }
}
static int rm_buffer(const RmEntry *e, const void *v, size_t n, size_t cap, mxArray *plhs[])
{
    size_t wrote = 0;
    double *rows = mxCalloc(cap + 1U, 3U * sizeof(double));
    const double s[1] = {0};
    RmMaterialsopticalErrorDetail d;
    (void)memset(&d, 0, sizeof d);
    const int32_t status = e->fn(0, s, v, n, rows, cap, &wrote, &d);
    if (rm_status(status, &d) != 0) {
        mxFree(rows);
        return 1;
    }
    plhs[0] = mxCreateDoubleMatrix((mwSize)(3U * wrote), 1, mxREAL);
    if (wrote != 0U && plhs[0] != NULL) {
        (void)memcpy(mxGetData(plhs[0]), rows, 3U * wrote * sizeof(double));
    }
    mxFree(rows);
    return 0;
}
static int rm_values(const RmEntry *e, int nargs, const mxArray *args[], const mxArray *shape,
                     size_t count, void *slice, size_t n, mxArray *plhs[])
{
    int single = 0;
    RmMaterialsopticalMaterial mat;
    mxArray *out;
    int failed = 1;
    void *extra = strchr(e->kinds, 'm') != NULL ? (void *)&mat : slice;
    for (int i = 0; i < nargs; i++) { single |= (int)mxIsSingle(args[i]); }
    if (strchr(e->kinds, 'm') != NULL && rm_bind(e, args, &mat) != 0) { return 1; }
    out = rm_make(e, shape, single);
    if (out == NULL) { return 1; }
    for (size_t k = 0; k < count; k++) {
        double s[16] = {0};
        double v[RM_MAX_VEC] = {0};
        double o[3] = {0};
        RmMaterialsopticalErrorDetail d;
        (void)memset(&d, 0, sizeof d);
        if (rm_gather(e, args, k, s, v) != 0) { goto cleanup; }
        {
            const int32_t status = e->fn(single, s, extra != NULL ? extra : v, n, o, 0, NULL, &d);
            if (rm_status(status, &d) != 0) { goto cleanup; }
        }
        for (size_t j = 0; j < e->nout; j++) {
            rm_put(mxGetData(out), single, k + j * count, o[j]);
        }
        if (e->cplx != 0) { rm_put(mxGetImagData(out), single, k, o[1]); }
    }
    plhs[0] = out;
    failed = 0;
cleanup:
    if (failed != 0) { mxDestroyArray(out); }
    return failed;
}
#define RM_MAX_UNC 16U
#define RM_MAX_OUT 3U

static const RmUncEntry *rm_unc_find(const char *name)
{
    for (size_t i = 0; i < RM_UNC_LEN; i++) {
        if (strcmp(rm_unc_table[i].name, name) == 0) { return &rm_unc_table[i]; }
    }
    return NULL;
}
/* Copy the idx-th comma separated word of list into buf; an unknown index gives "". */
static void rm_word(const char *list, size_t idx, char *buf, size_t cap)
{
    size_t at = 0;
    buf[0] = '\0';
    while (at < idx && list != NULL) {
        list = strchr(list, ',');
        if (list != NULL) { list++; }
        at++;
    }
    if (list == NULL) { return; }
    size_t n = strcspn(list, ",");
    if (n >= cap) { n = cap - 1U; }
    (void)memcpy(buf, list, n);
    buf[n] = '\0';
}
static int rm_real_scalar(const mxArray *a)
{
    return a != NULL && (mxIsDouble(a) || mxIsSingle(a)) && !mxIsComplex(a) && !mxIsSparse(a) &&
           mxGetNumberOfElements(a) == 1U;
}
/* A measured argument: a real scalar (exact, std_dev 0) or a scalar struct with value, std_dev. */
static int rm_measured(const mxArray *arg, double *value, double *sd)
{
    if (mxIsStruct(arg)) {
        if (mxGetNumberOfElements(arg) != 1U) {
            return rm_fail("invalid_input", "struct arrays are not supported: use a scalar struct");
        }
        const mxArray *v = mxGetField(arg, 0, "value");
        const mxArray *s = mxGetField(arg, 0, "std_dev");
        if (v == NULL || s == NULL) {
            return rm_fail("invalid_input", "a measured struct needs the fields value and std_dev");
        }
        if (!rm_real_scalar(v)) { return rm_fail("invalid_input", "value must be a real scalar"); }
        if (!rm_real_scalar(s)) { return rm_fail("invalid_input", "std_dev must be a real scalar"); }
        *value = mxGetScalar(v);
        *sd = mxGetScalar(s);
        return 0;
    }
    if (!rm_real_scalar(arg)) {
        return rm_fail("invalid_input", "uncertain calls take real scalars or measured structs");
    }
    *value = mxGetScalar(arg);
    *sd = 0.0;
    return 0;
}
static mxArray *rm_names_cell(const char *outs, size_t k)
{
    mxArray *c = mxCreateCellMatrix(1, (mwSize)k);
    char word[16];
    for (size_t j = 0; j < k; j++) {
        rm_word(outs, j, word, sizeof word);
        mxSetCell(c, (mwIndex)j, mxCreateString(word));
    }
    return c;
}
/* Notes: warn for near_limit, collect unavailable outputs; an error when nothing is left. */
static int rm_notes(const RmUncEntry *u, const int32_t *note, const double *ov,
                    const double *os, const double *og, mxArray *plhs[])
{
    const size_t k = u->nout;
    const size_t n = u->nin + (size_t)u->mat;
    const char *fields[RM_MAX_OUT] = {NULL};
    const char *reasons[RM_MAX_OUT] = {NULL};
    char names[RM_MAX_OUT][16];
    char reason[RM_MAX_OUT][160];
    size_t bad = 0;
    for (size_t j = 0; j < k; j++) {
        char in[32];
        const int32_t kind = note[j] & 255;
        const int32_t pos = note[j] >> 8;
        rm_word(u->outs, j, names[j], sizeof names[j]);
        rm_word(u->ins, pos > 0 ? (size_t)(pos - 1) : 0U, in, sizeof in);
        if (kind == RM_MATERIALS_OPTICAL_NOTE_NEAR_LIMIT) {
            mexWarnMsgIdAndTxt("ricemath:materialsoptical:near_limit",
                               "near_limit: output %s, input %s: %s", names[j], in,
                               rm_materials_optical_note_text(note[j]));
        } else if (kind == RM_MATERIALS_OPTICAL_NOTE_UNAVAILABLE) {
            (void)snprintf(reason[bad], sizeof reason[bad], "input %s: %s", in,
                           rm_materials_optical_note_text(note[j]));
            fields[bad] = names[j];
            reasons[bad] = reason[bad];
            bad++;
        }
    }
    if (bad == k) {
        char text[200];
        (void)snprintf(text, sizeof text, "%s: %s", k == 1U ? "no value" : "no outputs left",
                       reasons[0]);
        return rm_fail("no_value", text);
    }
    const char *top[] = {"value", "std_dev", "gradient", "outputs", "unavailable"};
    mxArray *r = mxCreateStructMatrix(1, 1, 5, top);
    mxArray *grad = mxCreateDoubleMatrix((mwSize)k, (mwSize)n, mxREAL);
    mxArray *un = mxCreateStructMatrix(1, 1, (int)bad, fields);
    for (size_t j = 0; j < k; j++) {
        for (size_t i = 0; i < n; i++) {
            mxGetPr(grad)[j + i * k] = og[j * n + i];
        }
    }
    for (size_t j = 0; j < bad; j++) {
        mxSetField(un, 0, fields[j], mxCreateString(reasons[j]));
    }
    mxSetField(r, 0, "value", rm_row(ov, k));
    mxSetField(r, 0, "std_dev", rm_row(os, k));
    mxSetField(r, 0, "gradient", grad);
    mxSetField(r, 0, "outputs", rm_names_cell(u->outs, k));
    mxSetField(r, 0, "unavailable", un);
    plhs[0] = r;
    return 0;
}
static int rm_uncertain(const RmEntry *e, const RmUncEntry *u, int nargs, const mxArray *args[],
                        mxArray *plhs[])
{
    double v[RM_MAX_UNC] = {0};
    double sd[RM_MAX_UNC] = {0};
    double ov[RM_MAX_OUT] = {0};
    double os[RM_MAX_OUT] = {0};
    double og[RM_MAX_OUT * RM_MAX_UNC] = {0};
    int32_t note[RM_MAX_OUT] = {0};
    RmMaterialsopticalMaterial mat;
    RmMaterialsopticalErrorDetail d;
    size_t at = 0;
    (void)memset(&mat, 0, sizeof mat);
    (void)memset(&d, 0, sizeof d);
    if (nargs < 0 || (size_t)nargs != strlen(e->kinds) || u->nin > RM_MAX_UNC) {
        return rm_fail("invalid_input", "wrong number of arguments");
    }
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        if (e->kinds[i] == 'm') { continue; }
        if (rm_measured(args[i], &v[at], &sd[at]) != 0) { return 1; }
        at++;
    }
    if (u->mat != 0 && rm_bind(e, args, &mat) != 0) { return 1; }
    if (rm_status(u->fn(&mat, v, sd, ov, os, note, og, &d), &d) != 0) { return 1; }
    return rm_notes(u, note, ov, os, og, plhs);
}
static int rm_has_struct(const RmEntry *e, int nargs, const mxArray *args[])
{
    for (int i = 0; i < nargs && e->kinds[i] != '\0'; i++) {
        if (e->kinds[i] != 'm' && mxIsStruct(args[i])) { return 1; }
    }
    return 0;
}
static int rm_run(const RmEntry *e, int nargs, const mxArray *args[], mxArray *plhs[])
{
    const mxArray *shape = NULL;
    size_t count = 0;
    size_t n = 0;
    void *slice;
    int rc;
    const int capacity = e->form == 1 && nargs == 2;
    const RmUncEntry *unc = rm_unc_find(e->name);
    if (unc != NULL && rm_has_struct(e, nargs, args)) { return rm_uncertain(e, unc, nargs, args, plhs); }
    if (rm_scan(e, capacity != 0 ? 1 : nargs, args, &count, &shape) != 0) { return 1; }
    if (capacity != 0 && (!mxIsDouble(args[1]) || mxIsComplex(args[1]) ||
        mxIsSparse(args[1]) || mxGetNumberOfElements(args[1]) != 1U ||
        !(mxGetScalar(args[1]) >= 0.0 && mxGetScalar(args[1]) <= 16777216.0 &&
          mxGetScalar(args[1]) == (double)(size_t)mxGetScalar(args[1])))) {
        return rm_fail("invalid_input", "capacity must be an integer from 0 to 16777216");
    }
    slice = rm_slice(e, args, &n);
    if (e->form == 1) {
        const size_t cap = capacity != 0 ? (size_t)mxGetScalar(args[1]) : n;
        rc = rm_buffer(e, slice, n, cap, plhs);
    } else if (e->form == 2 || e->form == 3) {
        double s[16] = {0};
        double v[RM_MAX_VEC] = {0};
        const int ready = rm_gather(e, args, 0, s, v);
        rc = ready == 0 ? rm_record(e, s, slice, n, plhs) : 1;
    } else {
        rc = rm_values(e, nargs, args, shape, count, slice, n, plhs);
    }
    mxFree(slice);
    return rc;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    rm_report = nlhs > 1 ? 1 : 0;
    rm_error = NULL;
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, (mwSize)sizeof name) != 0) {
        (void)rm_fail("invalid_input", "the first argument is a function name");
    } else if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_materialsoptical_version());
    } else if (strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RM_TABLE_LEN);
        for (size_t i = 0; i < RM_TABLE_LEN; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
        }
    } else {
        size_t i;
        for (i = 0; i < RM_TABLE_LEN; i++) {
            if (strcmp(rm_table[i].name, name) == 0) {
                (void)rm_run(&rm_table[i], nrhs - 1, prhs + 1, plhs);
                break;
            }
        }
        if (i == RM_TABLE_LEN) { (void)rm_fail("invalid_input", "unknown function"); }
    }
    if (rm_report != 0) {
        if (rm_error != NULL) { plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL); }
        plhs[1] = rm_error != NULL ? rm_error : mxCreateDoubleMatrix(0, 0, mxREAL);
    }
}
