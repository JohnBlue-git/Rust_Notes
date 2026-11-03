#include "mathlib.h"

#include <limits.h>
#include <stdlib.h>

bool mathlib_sum(const int *values, size_t len, int *out) {
    int total = 0;
    for (size_t i = 0; i < len; i++) {
        int v = values[i];
        /* Checked before adding: signed overflow is undefined behavior. */
        if ((v > 0 && total > INT_MAX - v) || (v < 0 && total < INT_MIN - v)) {
            return false;
        }
        total += v;
    }
    *out = total;
    return true;
}

long long mathlib_manhattan_distance(mathlib_point a, mathlib_point b) {
    return llabs((long long)a.x - b.x) + llabs((long long)a.y - b.y);
}
