/* Own declarations of the Excel C API facts that this XLL uses (64-bit Windows only).
 * Source: the public C API reference (XLOPER12 and the function numbers). This file is own text; it is
 * not a copy of the Microsoft SDK header, and no SDK file is in this tree.
 * Layout of XLOPER12 on 64-bit: the value union is as large as its largest member, the "flow" member
 * (8 byte union, 4 byte row, 4 byte column, 1 byte flag, 7 byte padding) = 24 bytes; the DWORD xltype
 * follows at offset 24; with 8 byte alignment the structure is 32 bytes. The union below keeps the
 * members of this XLL and pads to the 24 bytes. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>

#ifndef _WIN64
#error "xll_abi.h: 64-bit Windows only"
#endif

typedef uint16_t XCHAR; /* UTF-16 unit; a counted string has its length in element 0 */

typedef struct xloper12 XLOPER12;
struct xloper12 {
  union {
    double num;
    XCHAR *str;
    int32_t xbool;
    int32_t err;
    int32_t w;
    struct {
      XLOPER12 *lparray;
      int32_t rows;
      int32_t columns;
    } array;
    unsigned char padding[24];
  } val;
  uint32_t xltype;
};

_Static_assert(sizeof(XLOPER12) == 32U, "XLOPER12 is 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24U, "xltype follows the 24 byte value union");

#define xltypeNum 0x0001U
#define xltypeStr 0x0002U
#define xltypeBool 0x0004U
#define xltypeErr 0x0010U
#define xltypeMulti 0x0040U
#define xltypeMissing 0x0080U
#define xltypeNil 0x0100U
#define xltypeInt 0x0800U
#define xltypeMask 0x0FFFU

#define xlerrNull 0
#define xlerrDiv0 7
#define xlerrValue 15
#define xlerrRef 23
#define xlerrName 29
#define xlerrNum 36
#define xlerrNA 42

#define xlretSuccess 0
#define xlretFailed 32

#define xlSpecial 0x4000
#define xlFree (0 | xlSpecial)
#define xlCoerce (2 | xlSpecial)
#define xlGetName (9 | xlSpecial)
#define xlfRegister 149

#endif
