#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define RED   "\x1b[31m"
#define GREEN "\x1b[32m"
#define RESET "\x1b[0m"

const size_t UNSET = 0;

const size_t PART_1_EXPECTED = 147517440;
const size_t PART_2_EXPECTED = 333520242;

const size_t BUFFER_SZ = 8;
const size_t INPUT_SZ = 1024;

const size_t getProductOf3(const size_t[], int(*)(size_t, size_t));
const int gte(const size_t, const size_t);
const int lte(const size_t, const size_t);
const int isUnset(const size_t);

void test(void);
void expect(const size_t, const size_t);
void usage();

int main(int argc, char* argv[]) {
  if (argc != 2) {
    usage();
  }

  char *filename;
  if (strcmp(argv[1], "test") == 0) {
    filename = "test.txt";
  } else {
    filename = argv[1];
  }

  size_t count[INPUT_SZ];
  char line[BUFFER_SZ];

  memset(count, 0, sizeof(count));
  FILE *fptr = fopen(filename, "r");
  while (fgets(line, BUFFER_SZ, fptr)) {
    size_t idx = atoi(line);
    count[idx] += 1;
  }
  fclose(fptr);

  // Get product of most frequent numbers
  size_t res = getProductOf3(count, &gte);
  expect(PART_1_EXPECTED, res);

  // Get product of least frequent numbers
  res = getProductOf3(count, &lte);
  expect(PART_2_EXPECTED, res);

  printf(GREEN "[+] All tests passed\n" RESET);
}

const size_t getProductOf3(const size_t count[INPUT_SZ], int (*compare)(size_t, size_t)) {
  size_t first = UNSET, second = UNSET, third = UNSET;

  for (size_t i = 0; i < INPUT_SZ; i++) {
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

void test(void) {
  int data[] = {
    57, 57, 55, 57, 76, 78, 57,
    45, 43, 78, 43, 76, 43, 78,
    57, 45, 57, 76, 43, 43, 76
  };
}

void expect(const size_t expected, const size_t actual) {
  if (expected != actual) {
    printf(RED "[-] Expected result: %ld, actual result: %ld\n" RESET, expected, actual);
    exit(EXIT_FAILURE);
  }
}

void usage() {
  printf("usage: partridge <filename>\n");
  exit(EXIT_SUCCESS);
}
