void phase_5(char *input) {
  char output[7];

  char table[16] = {'m', 'a', 'd', 'u', 'i', 'e', 'r', 's',
                    'n', 'f', 'o', 't', 'v', 'b', 'y', 'l'};

  char target[] = "flyers";

  if (strlen(input) != 6) {
    explode_bomb();
  }

  for (int i = 0; i < 6; i++) {
    unsigned char c = input[c];
    int index = c & 0xff;
    output[i] = table[index];
  }

  output[6] = '\0';

  if (strcmp(output, target) != 0) {
    explode_bomb();
  }
}
