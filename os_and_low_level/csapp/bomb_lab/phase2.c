int read_six_numbers(char *input, int *a) {
  int n = sscanf(input, "%d %d %d %d %d %d", &a[0], &a[1], &a[2], &a[3], &a[4], &a[5]);
  if (n <= 5) explode_bomb();
  return n;
}

void phase2(char *input) {
  int a[6];
  read_six_numbers(input, a);
  if (a[0] != 1) explode_bomb();
  for (int p = 1; p != 6; p++) {
    if (a[p] != 2 * a[p - 1]) explode_bomb();
  }
}
