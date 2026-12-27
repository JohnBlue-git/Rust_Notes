#ifndef MATHLIB_H
#define MATHLIB_H

#include <stdbool.h>
#include <stddef.h>

typedef struct {
    int x;
    int y;
} mathlib_point;

/* Writes the sum of `len` ints starting at `values` to `*out` and returns
   true, or returns false (leaving `*out` untouched) if the sum would
   overflow an int. `values` must point to at least `len` readable ints and
   `out` to a writable int — preconditions C's type system has no way to
   express or check. */
bool mathlib_sum(const int *values, size_t len, int *out);

/* Defined for every input: the arithmetic is done in `long long`, which
   can't overflow for any pair of int coordinates. */
long long mathlib_manhattan_distance(mathlib_point a, mathlib_point b);

#endif
