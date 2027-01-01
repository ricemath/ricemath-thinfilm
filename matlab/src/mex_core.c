/* Stateless MEX dispatch; typed C adapters are generated from the header. */
#include <mex.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_thinfilm.h"
#include "ricemath_thinfilm_uncertain.h"
typedef int32_t (*Call)(const mxArray *const *, size_t, double *, rm_thinfilm_error_detail *);
typedef struct { const char *name; size_t outputs; Call wide; Call narrow; int inputs; int vectors; } Entry;
typedef int32_t (*Propagate_call)(double, const double *, const double *, double *, double *, int32_t *, double *, rm_thinfilm_error_detail *);
typedef struct { const char *name; size_t inputs; size_t outputs; int lead; Propagate_call call; } Propagate;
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
    size_t length = mxGetNumberOfElements(prhs[first]);
    for (int k = 1; k < nrhs; ++k) {
        size_t count = mxGetNumberOfElements(prhs[k]);
        int vector = k >= first && k < end;
        if ((!mxIsDouble(prhs[k]) && !mxIsSingle(prhs[k])) || mxIsComplex(prhs[k]) || mxIsSparse(prhs[k]) || mxGetClassID(prhs[k]) != mxGetClassID(prhs[1])) {
            mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected matching real full precision");
        }
        if ((vector && (count != length || (count > 0 && mxGetM(prhs[k]) != 1 && mxGetN(prhs[k]) != 1) || mxGetNumberOfDimensions(prhs[k]) > 2)) || (!vector && count != 1)) {
            mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected equal vector lengths and scalar parameters");
        }
    }
}
static int check_status(int32_t status, const rm_thinfilm_error_detail *detail, mxArray *result, mxArray **error)
{
    if (status == 0) { return 0; }
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    mxDestroyArray(*error);
    *error = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(*error, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(*error, 0, "kind_name", mxCreateString(rm_thinfilm_error_kind_name(status)));
    mxSetField(*error, 0, "field", mxCreateString(detail->field));
    mxSetField(*error, 0, "reason", mxCreateString(detail->reason));
    if (status >= 256) {
        (void)mxAddField(*error, "position");
        mxSetField(*error, 0, "position", mxCreateDoubleScalar((double)((status >> 8) - 1)));
    }
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    for (unsigned int k = 0; k < 5; ++k) {
        if ((detail->set & (1u << k)) == 0) { continue; }
        mxArray *value;
        if (k < 3) {
            value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
            *((uint64_t *)mxGetData(value)) = integers[k];
        } else { value = mxCreateDoubleScalar(k == 3 ? detail->expected_value : detail->found_value); }
        (void)mxAddField(*error, numbers[k]);
        mxSetField(*error, 0, numbers[k], value);
    }
    mxDestroyArray(result);
    return 1;
}
static mxArray *evaluate_slices(int nrhs, const mxArray *prhs[], const Entry *entry, mxArray **error)
{
    check_slices(nrhs, prhs, entry);
    size_t count = entry->outputs == 0 ? mxGetNumberOfElements(prhs[entry->vectors]) : entry->outputs;
    size_t cells = entry->outputs == 0 ? 1 : count;
    mxArray *result = mxCreateCellMatrix(1, (mwSize)cells);
    double values[RM_THINFILM_MAX_LAYERS] = {0};
    rm_thinfilm_error_detail detail = {0};
    int32_t status = (mxIsSingle(prhs[1]) ? entry->narrow : entry->wide)(prhs + 1, 0, values, &detail);
    if (check_status(status, &detail, result, error)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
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
static mxArray *evaluate(int nrhs, const mxArray *prhs[], const Entry *entry, mxArray **error)
{
    if (entry->vectors != 0) { return evaluate_slices(nrhs, prhs, entry, error); }
    check_inputs(nrhs, prhs, entry);
    mxArray *result = mxCreateCellMatrix(1, (mwSize)entry->outputs);
    for (size_t k = 0; k < entry->outputs; ++k) {
        mxSetCell(result, (mwIndex)k, mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]), mxGetDimensions(prhs[1]), mxGetClassID(prhs[1]), mxREAL));
    }
    for (size_t at = 0; at < mxGetNumberOfElements(prhs[1]); ++at) {
        double values[3] = {0};
        rm_thinfilm_error_detail detail = {0};
        int32_t status = (mxIsSingle(prhs[1]) ? entry->narrow : entry->wide)(prhs + 1, at, values, &detail);
        if (check_status(status, &detail, result, error)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        for (size_t k = 0; k < entry->outputs; ++k) {
            mxArray *part = mxGetCell(result, (mwIndex)k);
            if (mxIsSingle(part)) { ((float *)mxGetData(part))[at] = (float)values[k]; }
            else { ((double *)mxGetData(part))[at] = values[k]; }
        }
    }
    return result;
}
static mxArray *make_matrix(const double *data, size_t rows, size_t columns)
{
    mxArray *part = mxCreateDoubleMatrix((mwSize)rows, (mwSize)columns, mxREAL);
    for (size_t k = 0; k < rows * columns; ++k) { mxGetPr(part)[k] = data[k]; }
    return part;
}
static double propagate_lead(const Propagate *entry, const mxArray *lead)
{
    if (entry->lead == 0) { return 0; }
    if (!mxIsDouble(lead) || mxGetNumberOfElements(lead) != 1) {
        mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected a scalar lead argument");
    }
    return entry->lead == 3 ? read_value(lead, 0) : read_integer(lead, 0, entry->lead == 1);
}
static mxArray *run_propagate(const Propagate *entry, const mxArray *prhs[], mxArray **error)
{
    if (!mxIsDouble(prhs[3]) || !mxIsDouble(prhs[4]) || mxGetNumberOfElements(prhs[3]) != entry->inputs ||
        mxGetNumberOfElements(prhs[4]) != entry->inputs) {
        mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected real double values and std_devs, one per input");
    }
    double lead = propagate_lead(entry, prhs[2]);
    double out_value[4] = {0};
    double out_std_dev[4] = {0};
    double gradient[64] = {0};
    int32_t notes[4] = {0};
    rm_thinfilm_error_detail detail = {0};
    mxArray *result = mxCreateCellMatrix(1, 4);
    int32_t status = entry->call(lead, mxGetPr(prhs[3]), mxGetPr(prhs[4]), out_value, out_std_dev, notes, gradient, &detail);
    if (check_status(status, &detail, result, error)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
    double note_values[4] = {0};
    double by_output[64] = {0};
    for (size_t j = 0; j < entry->outputs; ++j) { note_values[j] = (double)notes[j]; }
    for (size_t j = 0; j < entry->outputs * entry->inputs; ++j) {
        by_output[(j % entry->inputs) * entry->outputs + j / entry->inputs] = gradient[j];
    }
    mxSetCell(result, 0, make_matrix(out_value, entry->outputs, 1));
    mxSetCell(result, 1, make_matrix(out_std_dev, entry->outputs, 1));
    mxSetCell(result, 2, make_matrix(note_values, entry->outputs, 1));
    mxSetCell(result, 3, make_matrix(by_output, entry->outputs, entry->inputs));
    return result;
}
static mxArray *propagate(int nrhs, const mxArray *prhs[], mxArray **error)
{
    char name[128];
    if (nrhs != 5 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected propagate, name, lead, values, std_devs");
    }
    for (size_t k = 0; k < sizeof(propagates) / sizeof(propagates[0]); ++k) {
        if (strcmp(name, propagates[k].name) == 0) { return run_propagate(&propagates[k], prhs, error); }
    }
    mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Unknown uncertain function: %s", name);
    return NULL;
}
static void propagate_command(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    mxArray *error = mxCreateDoubleMatrix(0, 0, mxREAL);
    plhs[0] = propagate(nrhs, prhs, &error);
    if (nlhs > 1) { plhs[1] = error; return; }
    if (!mxIsEmpty(error)) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:thinfilm:%s", mxArrayToString(mxGetField(error, 0, "kind_name")));
        mexErrMsgIdAndTxt(identifier, "%s: %s", mxArrayToString(mxGetField(error, 0, "field")), mxArrayToString(mxGetField(error, 0, "reason")));
    }
    mxDestroyArray(error);
}
static void note_text_command(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nrhs != 2 || nlhs > 1 || (!mxIsDouble(prhs[1]) && !mxIsSingle(prhs[1])) || mxIsComplex(prhs[1]) || mxIsSparse(prhs[1]) || mxGetNumberOfElements(prhs[1]) != 1) {
        mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected one int32 note code");
    }
    double note = mxGetScalar(prhs[1]);
    if (!isfinite(note) || note < INT32_MIN || note > INT32_MAX || floor(note) != note) {
        mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected one int32 note code");
    }
    plhs[0] = mxCreateString(rm_thinfilm_uncertain_note_text((int32_t)note));
}
static mxArray *function_names(void)
{
    mxArray *result = mxCreateCellMatrix(1, (mwSize)(sizeof(entries) / sizeof(entries[0]) + 1));
    for (size_t k = 0; k < sizeof(entries) / sizeof(entries[0]); ++k) { mxSetCell(result, (mwIndex)k, mxCreateString(entries[k].name)); }
    mxSetCell(result, (mwIndex)(sizeof(entries) / sizeof(entries[0])), mxCreateString("version"));
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Expected a function name and at most two outputs");
    }
    if (strcmp(name, "uncertain_note_text") == 0) { note_text_command(nlhs, plhs, nrhs, prhs); return; }
    if (strcmp(name, "version") == 0 && nrhs == 1) { plhs[0] = mxCreateString(rm_thinfilm_version()); return; }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = function_names();
        return;
    }
    if (strcmp(name, "propagate") == 0) { propagate_command(nlhs, plhs, nrhs, prhs); return; }
    for (size_t k = 0; k < sizeof(entries) / sizeof(entries[0]); ++k) {
        if (strcmp(name, entries[k].name) == 0) {
            mxArray *error = mxCreateDoubleMatrix(0, 0, mxREAL);
            plhs[0] = evaluate(nrhs, prhs, &entries[k], &error);
            if (nlhs > 1) { plhs[1] = error; }
            else {
                if (!mxIsEmpty(error)) {
                    char identifier[96];
                    const char *kind = mxArrayToString(mxGetField(error, 0, "kind_name"));
                    const char *field = mxArrayToString(mxGetField(error, 0, "field"));
                    const char *reason = mxArrayToString(mxGetField(error, 0, "reason"));
                    (void)snprintf(identifier, sizeof(identifier), "ricemath:thinfilm:%s", kind);
                    mxDestroyArray(error);
                    mexErrMsgIdAndTxt(identifier, "%s: %s", field, reason);
                }
                mxDestroyArray(error);
            }
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:thinfilm:arguments", "Unknown function: %s", name);
}
