/* State and functions that the translation units of the harness share: harness.c, replay.c and docs.c. */
#ifndef RICEMATH_XLL_HARNESS_H
#define RICEMATH_XLL_HARNESS_H
#include <stddef.h>
#include <minwindef.h>
#define MAX_REG 128U
typedef struct { char proc[64], types[32], name[64]; } Reg;
extern Reg g_reg[MAX_REG];
extern size_t g_reg_count;
void check(const char *what, int ok);
void load_fn(HMODULE dll, const char *name, void *dst);
const Reg *find_reg(const char *proc);
void replay(HMODULE dll, const char *path);
void doc_check(HMODULE dll);
void uref_check(HMODULE dll, const char *fixtures);
#endif
