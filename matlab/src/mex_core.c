/* MEX gateway over the C library of ricemath.materialsoptical (one translation unit).
 * Call: ricemath_materialsoptical_mex(name, args...). One output throws on a C status.
 * Two outputs return [] and a detail struct instead of throwing. The table is generated
 * by tools/matlab/gen_mex.py. Real arguments broadcast; a single argument selects _f32. */
#include <mex.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_materialsoptical_mex_table.h"

#define RM_MAX_DIMS 16U
#define RM_MAX_VEC 32U

static int rm_report;
static mxArray *rm_error;

static mxArray *rm_scalar(double x)
{
    mxArray *a = mxCreateDoubleMatrix(1, 1, mxREAL);
    if (a != NULL) { *(double *)mxGetData(a) = x; }
    return a;
}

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

static void rm_words(int32_t status, const char *field, const char *reason, char *buf, size_t n)
{
    const int kind = status & 255;
    const char *name = rm_materialsoptical_error_kind_name(status);
    if (kind == 1 && field[0] != '\0') {
        (void)snprintf(buf, n, "invalid input %s: %s", field, reason);
    } else if (kind == 2) {
        (void)snprintf(buf, n, "no value: %s", reason);
    } else if (reason[0] != '\0') {
        (void)snprintf(buf, n, "%s", reason);
    } else if (kind == 4) {
        (void)snprintf(buf, n, "the library had an internal error");
    } else {
        (void)snprintf(buf, n, "%s", name != NULL ? name : "unknown");
    }
}

static mxArray *rm_detail(int32_t status, const RmMaterialsopticalErrorDetail *d)
{
    const char *names[] = {"status", "kind_name", "field", "reason", "set", "expected", "found",
                           "index", "expected_value", "found_value"};
    const char *kind = rm_materialsoptical_error_kind_name(status);
    mxArray *s = mxCreateStructMatrix(1, 1, 10, names);
    mxSetField(s, 0, "status", rm_scalar((double)status));
    mxSetField(s, 0, "kind_name", mxCreateString(kind != NULL ? kind : "unknown"));
    mxSetField(s, 0, "field", mxCreateString(d->field));
    mxSetField(s, 0, "reason", mxCreateString(d->reason));
    mxSetField(s, 0, "set", rm_scalar((double)d->set));
    mxSetField(s, 0, "expected", rm_u64(d->expected));
    mxSetField(s, 0, "found", rm_u64(d->found));
    mxSetField(s, 0, "index", rm_u64(d->index));
    mxSetField(s, 0, "expected_value", rm_scalar(d->expected_value));
    mxSetField(s, 0, "found_value", rm_scalar(d->found_value));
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
    rm_words(status, d->field, d->reason, text, sizeof text);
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

static const mxArray *rm_member(const mxArray *s, const char *name)
{
    if (mxGetFieldNumber(s, name) < 0) { return NULL; }
    return mxGetField(s, 0, name);
}

static int rm_copy_text(const mxArray *a, uint8_t **out, size_t *len)
{
    *out = NULL;
    *len = 0U;
    if (a == NULL) { return rm_fail("invalid_input", "material text is missing"); }
    if (mxIsUint8(a)) {
        *len = mxGetNumberOfElements(a);
        *out = mxCalloc(*len + 1U, 1);
        if (*len != 0U) { (void)memcpy(*out, mxGetData(a), *len); }
        return 0;
    }
    if (!mxIsChar(a)) { return rm_fail("invalid_input", "material text must be characters"); }
    *len = mxGetNumberOfElements(a);
    *out = mxCalloc(*len + 1U, 1);
    if (mxGetString(a, (char *)*out, (mwSize)(*len + 1U)) != 0) {
        return rm_fail("invalid_input", "material text must be characters");
    }
    return 0;
}

static int rm_bind(const RmEntry *e, const mxArray *args[], RmMaterialsopticalMaterial *m,
                   uint8_t **name, uint8_t **refs)
{
    const mxArray *arg = NULL;
    const mxArray *formula;
    const mxArray *coeff;
    const mxArray *range;
    double number;
    *name = NULL;
    *refs = NULL;
    (void)memset(m, 0, sizeof *m);
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        if (e->kinds[i] == 'm') { arg = args[i]; }
    }
    if (arg == NULL) { return rm_fail("invalid_input", "material must be a struct"); }
    formula = rm_member(arg, "formula");
    coeff = rm_member(arg, "coefficients");
    range = rm_member(arg, "range_um");
    if (rm_copy_text(rm_member(arg, "name"), name, &m->name_len) != 0) { return 1; }
    m->name = *name;
    if (rm_copy_text(rm_member(arg, "references"), refs, &m->references_len) != 0) { return 1; }
    m->references = *refs;
    if (formula == NULL || coeff == NULL || range == NULL || !mxIsDouble(coeff) ||
        !mxIsDouble(range) || mxGetNumberOfElements(range) != 2U) {
        return rm_fail("invalid_input", "material struct is incomplete");
    }
    number = *(const double *)mxGetData(formula);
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
    mxSetField(s, 0, "formula", rm_scalar((double)e->formula));
    mxSetField(s, 0, "range_um", rm_row(e->range_um, 2U));
    mxSetField(s, 0, "coefficients", rm_row(e->coefficients, 17U));
    mxSetField(s, 0, "count", rm_scalar((double)e->count));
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
    mxSetField(s, 0, "formula", rm_scalar((double)m->formula));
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
    uint8_t *name = NULL;
    uint8_t *refs = NULL;
    mxArray *out;
    for (int i = 0; i < nargs; i++) { single |= mxIsSingle(args[i]) ? 1 : 0; }
    if (strchr(e->kinds, 'm') != NULL && rm_bind(e, args, &mat, &name, &refs) != 0) { return 1; }
    out = rm_make(e, shape, single);
    if (out == NULL) {
        mxFree(name);
        mxFree(refs);
        return 1;
    }
    for (size_t k = 0; k < count; k++) {
        double s[16] = {0};
        double v[RM_MAX_VEC] = {0};
        double o[3] = {0};
        void *extra = strchr(e->kinds, 'm') != NULL ? (void *)&mat : slice;
        RmMaterialsopticalErrorDetail d;
        (void)memset(&d, 0, sizeof d);
        if (rm_gather(e, args, k, s, v) != 0) {
            mxDestroyArray(out);
            mxFree(name);
            mxFree(refs);
            return 1;
        }
        {
            const int32_t status = e->fn(single, s, extra != NULL ? extra : v, n, o, 0, NULL, &d);
            if (rm_status(status, &d) != 0) {
                mxDestroyArray(out);
                mxFree(name);
                mxFree(refs);
                return 1;
            }
        }
        for (size_t j = 0; j < e->nout; j++) {
            rm_put(mxGetData(out), single, k + j * count, o[j]);
        }
        if (e->cplx != 0) { rm_put(mxGetImagData(out), single, k, o[1]); }
    }
    mxFree(name);
    mxFree(refs);
    plhs[0] = out;
    return 0;
}

static int rm_run(const RmEntry *e, int nargs, const mxArray *args[], mxArray *plhs[])
{
    const mxArray *shape = NULL;
    size_t count = 0;
    size_t n = 0;
    void *slice;
    const int capacity = e->form == 1 && nargs == 2;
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
        const int rc = rm_buffer(e, slice, n, cap, plhs);
        mxFree(slice);
        return rc;
    }
    if (e->form == 2 || e->form == 3) {
        double s[16] = {0};
        double v[RM_MAX_VEC] = {0};
        const int ready = rm_gather(e, args, 0, s, v);
        const int rc = ready == 0 ? rm_record(e, s, slice, n, plhs) : 1;
        mxFree(slice);
        return rc;
    }
    if (e->form != 0) {
        mxFree(slice);
        return rm_fail("invalid_input", "record forms require a record wrapper");
    }
    {
        const int rc = rm_values(e, nargs, args, shape, count, slice, n, plhs);
        mxFree(slice);
        return rc;
    }
}

static void rm_finish(mxArray *plhs[])
{
    if (rm_report == 0) { return; }
    if (rm_error != NULL) {
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        plhs[1] = rm_error;
        return;
    }
    plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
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
                rm_finish(plhs);
                return;
            }
        }
        (void)rm_fail("invalid_input", "unknown function");
    }
    rm_finish(plhs);
}
