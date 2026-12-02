#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define RED   "\x1b[31m"
#define GREEN "\x1b[32m"
#define RESET "\x1b[0m"

const size_t PART_1_EXPECTED = 147517440;
const size_t PART_2_EXPECTED = 333520242;

const size_t BUFFER_SZ = 8;
const size_t INPUT_SZ = 1024;

void usage();
size_t getProductOf3(const size_t[], int(*)(size_t, size_t));
int gte(const size_t, const size_t);
int lte(const size_t, const size_t);
void expect(const size_t, const size_t);

int main(int argc, char* argv[]) {
  if (argc != 2) {
    usage();
  }

  int (*fnptr)(size_t, size_t);
  fnptr = &gte;
  int q = fnptr(5, 2);

  size_t count[INPUT_SZ];
  char line[BUFFER_SZ];
  char *filename = argv[1];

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

size_t getProductOf3(const size_t count[INPUT_SZ], int (*compare)(size_t, size_t)) {
  size_t first = 0, second = 0, third = 0;
  for (size_t i = 0; i < INPUT_SZ; i++) {
    if (count[i] == 0) continue; // ignore any that don't show up at all

    if (compare(count[i], count[first])) {
      third = second;
      second = first;
      first = i;
    } else if (compare(count[i], count[second])) {
      third = second;
      second = i;
    } else if (compare(count[i], count[third])) {
      third = i;
    }
  }

  return first * second * third;
}

int gte(const size_t a, const size_t b) {
  return b == 0 || a >= b;
}

int lte(const size_t a, const size_t b) {
  return b == 0 || a <= b;
}

void expect(const size_t expected, const size_t actual) {
  if (expected != actual) {
    printf(RED "[-] Expected result: %ld, actual result: %ld\n" RESET, expected, actual);
    exit(EXIT_FAILURE);
  }
}

void usage() {
  printf("usage: partridge <filename>\n");
  exit(EXIT_FAILURE);
}
