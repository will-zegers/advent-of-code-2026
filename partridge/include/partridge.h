#pragma once

#include <stdlib.h>

extern const size_t INPUT_MAX;

const size_t getProductOf3(const size_t[INPUT_MAX], const int(*)(const size_t, const size_t));
const int gte(const size_t, const size_t);
const int lte(const size_t, const size_t);
const int isUnset(const size_t);
