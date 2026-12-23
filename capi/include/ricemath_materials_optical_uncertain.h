/* Optional uncertainty interface of ricemath-materials-optical (C99 and C++11).
 * This header includes the plain header, which is unchanged; a caller that
 * wants no uncertainty types includes only ricemath_materialsoptical.h.
 *
 * Measured input: value and std_dev (a standard deviation, finite and not
 * negative). Measured output: value, std_dev and an int32_t note.
 * Layouts are frozen: double: input 16 bytes (value 0, std_dev 8), output 24
 * bytes (value 0, std_dev 8, note 16); float: input 8 bytes (value 0,
 * std_dev 4), output 12 bytes (value 0, std_dev 4, note 8).
 *
 * Note encoding: 0 is no warning; otherwise note = kind + 256 * (zero-based
 * input position + 1), with kind 1 near_limit (the two-standard-deviation
 * interval crosses a limit or seam) and kind 2 unavailable (no finite single
 * linear uncertainty; std_dev is not a usable number).
 * OBLIGATION: a caller must inspect the note of every output before it uses
 * std_dev. A note that is not 0 qualifies or withdraws the uncertainty.
 * rm_materials_optical_note_text returns static text for a note; the caller
 * does not free it. Status and error numbers are those of the plain header.
 *
 * Each measured type has its own guard, so that another header may define the
 * same layout under the same guard and both headers can be included in any
 * order.
 */
#ifndef RICEMATH_MATERIALS_OPTICAL_UNCERTAIN_H
#define RICEMATH_MATERIALS_OPTICAL_UNCERTAIN_H
#include "ricemath_materialsoptical.h"
#ifdef __cplusplus
extern "C" {
#endif
#define RM_MATERIALS_OPTICAL_NOTE_NONE 0
#define RM_MATERIALS_OPTICAL_NOTE_NEAR_LIMIT 1
#define RM_MATERIALS_OPTICAL_NOTE_UNAVAILABLE 2
#ifndef RM_MEASURED_F64_DEFINED
#define RM_MEASURED_F64_DEFINED
typedef struct { double value; double std_dev; } RmMeasured;
typedef struct { double value; double std_dev; int32_t note; } RmMeasuredOut;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value; float std_dev; } RmMeasured_f32;
typedef struct { float value; float std_dev; int32_t note; } RmMeasuredOut_f32;
#endif
/* Static nul-terminated text for a note; unknown notes give "unknown note". */
const char *rm_materials_optical_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
