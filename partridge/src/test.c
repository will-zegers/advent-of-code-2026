#include <stdlib.h>
#include <stdio.h>
#include <string.h>

#include "partridge.h"

#define RED   "\x1b[31m"
#define GREEN "\x1b[32m"
#define RESET "\x1b[0m"

const size_t PART_1_EXPECTED = 186276;
const size_t PART_2_EXPECTED = 193050;

void expect(const size_t, const size_t);

int main(void) {
  int input[] = {
    57, 57, 55, 57, 76, 78, 57,
    45, 43, 78, 43, 76, 43, 78,
    57, 45, 57, 76, 43, 43, 76
  };

  size_t count[INPUT_MAX];
  memset(count, 0, sizeof(count));
  for (size_t i = 0; i < 21; i++) {
    count[input[i]] += 1;
  }

  // Get product of most frequent numbers
  size_t res = getProductOf3(count, &gte);
  expect(PART_1_EXPECTED, res);

  // Get product of least frequent numbers
  res = getProductOf3(count, &lte);
  expect(PART_2_EXPECTED, res);

  printf(GREEN "[+] All tests passed\n" RESET);
}

void expect(const size_t expected, const size_t actual) {
  if (expected != actual) {
    printf(RED "[-] Expected result: %ld, actual result: %ld\n" RESET, expected, actual);
    exit(EXIT_FAILURE);
  }
}
