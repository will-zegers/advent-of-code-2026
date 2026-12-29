#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "partridge.h"

const size_t BUFFER_SZ = 8;

void test(void);
void expect(const size_t, const size_t);
void usage();

int main(int argc, char* argv[]) {
  if (argc != 2) {
    usage();
  }

  char *filename = argv[1];

  size_t count[INPUT_MAX];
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
  printf("Product of most frequent: %ld\n", res);

  // Get product of least frequent numbers
  res = getProductOf3(count, &lte);
  printf("Product of least frequent: %ld\n", res);
}

void usage() {
  printf("usage: partridge <filename>\n");
  exit(EXIT_SUCCESS);
}
