/* Stateless MEX dispatch; typed C adapters are generated from the header. */
#include <mex.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_thinfilm.h"
typedef int32_t (*Call)(const mxArray *const *, size_t, double *, rm_thinfilm_error_detail *);
typedef struct { const char *name; int inputs; size_t outputs; int vectors; Call wide; Call narrow; } Entry;
static double read_value(const mxArray *value, size_t at)
{
    if (mxIsSingle(value)) { return (double)((const float *)mxGetData(value))[at]; }
    return ((const double *)mxGetData(value))[at];
}
static double read_integer(const mxArray *value, size_t at, int polarization)
{
    double number = read_value(value, at);
    if (!isfinite(number) || number < 0 || number > (polarization ? 1.0 : 4294967295.0) || floor(number) != number) {
        mexErrMsgIdAndTxt("ricemath:thinfilm:invalid_input", "Invalid integer or polarization");
    }
    return number;
}
#include "ricemath_thinfilm_mex_table.h"
static void check_inputs(int nrhs, const mxArray *prhs[], const Entry *entry)
{
    if (nrhs - 1 != entry->inputs) { mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Wrong argument count"); }
    for (int k = 1; k < nrhs; ++k) {
        if ((!mxIsDouble(prhs[k]) && !mxIsSingle(prhs[k])) || mxIsComplex(prhs[k]) || mxIsSparse(prhs[k])) {
            mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected real full single or double");
        }
        if (mxGetClassID(prhs[k]) != mxGetClassID(prhs[1]) || mxGetNumberOfDimensions(prhs[k]) != mxGetNumberOfDimensions(prhs[1]) || memcmp(mxGetDimensions(prhs[k]), mxGetDimensions(prhs[1]), (size_t)mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Input shapes and precision must match");
        }
    }
}
static void check_slices(int nrhs, const mxArray *prhs[], const Entry *entry)
{
    if (nrhs - 1 != entry->inputs) { mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Wrong argument count"); }
    int first = entry->vectors < 0 ? 1 : entry->vectors;
    int end = entry->vectors < 0 ? nrhs : first + 3;
    size_t length = (size_t)mxGetNumberOfElements(prhs[first]);
    if (entry->vectors > 0 && length > RM_THINFILM_MAX_LAYERS) {
        mexErrMsgIdAndTxt("ricemath:thinfilm:invalid_input", "Too many layers");
    }
    for (int k = 1; k < nrhs; ++k) {
        size_t count = (size_t)mxGetNumberOfElements(prhs[k]);
        int vector = k >= first && k < end;
        if ((!mxIsDouble(prhs[k]) && !mxIsSingle(prhs[k])) || mxIsComplex(prhs[k]) || mxIsSparse(prhs[k]) || mxGetClassID(prhs[k]) != mxGetClassID(prhs[1])) {
            mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected matching real full precision");
        }
        if ((vector && (count != length || (count > 0 && mxGetM(prhs[k]) != 1 && mxGetN(prhs[k]) != 1) || mxGetNumberOfDimensions(prhs[k]) > 2)) || (!vector && count != 1)) {
            mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected equal vector lengths and scalar parameters");
        }
    }
}
static void check_status(int32_t status, const rm_thinfilm_error_detail *detail, mxArray *result)
{
    if (status != 0) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:thinfilm:%s", rm_thinfilm_error_kind_name(status));
        mxDestroyArray(result);
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
}
static mxArray *evaluate_slices(int nrhs, const mxArray *prhs[], const Entry *entry)
{
    check_slices(nrhs, prhs, entry);
    size_t count = entry->outputs == 0 ? (size_t)mxGetNumberOfElements(prhs[entry->vectors]) : entry->outputs;
    size_t cells = entry->outputs == 0 ? 1 : count;
    mxArray *result = mxCreateCellMatrix(1, (mwSize)cells);
    double values[RM_THINFILM_MAX_LAYERS] = {0};
    rm_thinfilm_error_detail detail = {0};
    int32_t status = (mxIsSingle(prhs[1]) ? entry->narrow : entry->wide)(prhs + 1, 0, values, &detail);
    check_status(status, &detail, result);
    for (size_t k = 0; k < cells; ++k) {
        size_t rows = entry->outputs == 0 ? count : 1;
        mxArray *part = mxCreateNumericMatrix((mwSize)rows, 1, mxGetClassID(prhs[1]), mxREAL);
        mxSetCell(result, (mwIndex)k, part);
        for (size_t j = 0; j < rows; ++j) {
            double value = values[entry->outputs == 0 ? j : k];
            if (mxIsSingle(part)) { ((float *)mxGetData(part))[j] = (float)value; }
            else { ((double *)mxGetData(part))[j] = value; }
        }
    }
    return result;
}
static mxArray *evaluate(int nrhs, const mxArray *prhs[], const Entry *entry)
{
    if (entry->vectors != 0) { return evaluate_slices(nrhs, prhs, entry); }
    check_inputs(nrhs, prhs, entry);
    mxArray *result = mxCreateCellMatrix(1, (mwSize)entry->outputs);
    for (size_t k = 0; k < entry->outputs; ++k) {
        mxSetCell(result, (mwIndex)k, mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]), mxGetDimensions(prhs[1]), mxGetClassID(prhs[1]), mxREAL));
    }
    for (size_t at = 0; at < mxGetNumberOfElements(prhs[1]); ++at) {
        double values[3] = {0};
        rm_thinfilm_error_detail detail = {0};
        int32_t status = (mxIsSingle(prhs[1]) ? entry->narrow : entry->wide)(prhs + 1, at, values, &detail);
        check_status(status, &detail, result);
        for (size_t k = 0; k < entry->outputs; ++k) {
            mxArray *part = mxGetCell(result, (mwIndex)k);
            if (mxIsSingle(part)) { ((float *)mxGetData(part))[at] = (float)values[k]; }
            else { ((double *)mxGetData(part))[at] = values[k]; }
        }
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected a function name and at most one output");
    }
    if (strcmp(name, "version") == 0 && nrhs == 1) { plhs[0] = mxCreateString(rm_thinfilm_version()); return; }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)(sizeof(entries) / sizeof(entries[0]) + 1));
        for (size_t k = 0; k < sizeof(entries) / sizeof(entries[0]); ++k) { mxSetCell(plhs[0], (mwIndex)k, mxCreateString(entries[k].name)); }
        mxSetCell(plhs[0], (mwIndex)(sizeof(entries) / sizeof(entries[0])), mxCreateString("version"));
        return;
    }
    for (size_t k = 0; k < sizeof(entries) / sizeof(entries[0]); ++k) {
        if (strcmp(name, entries[k].name) == 0) { plhs[0] = evaluate(nrhs, prhs, &entries[k]); return; }
    }
    mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Unknown function: %s", name);
}
