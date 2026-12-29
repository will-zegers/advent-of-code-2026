#include "partridge.h"

const size_t INPUT_MAX = 1024;
const size_t UNSET = 0;

const size_t getProductOf3(const size_t count[INPUT_MAX], const int (*compare)(const size_t, const size_t)) {
  size_t first = UNSET, second = UNSET, third = UNSET;

  for (size_t i = 0; i < INPUT_MAX; i++) {
    if (count[i] == 0) continue; // ignore any that don't show up at all

    if (isUnset(first) || compare(count[i], count[first])) {
      third = second;
      second = first;
      first = i;
    } else if (isUnset(second) || compare(count[i], count[second])) {
      third = second;
      second = i;
    } else if (isUnset(third) || compare(count[i], count[third])) {
      third = i;
    }
  }

  return first * second * third;
}

const int gte(const size_t a, const size_t b) {
  return a >= b;
}

const int lte(const size_t a, const size_t b) {
  return a <= b;
}

const int isUnset(const size_t n) {
  return n == UNSET;
}
