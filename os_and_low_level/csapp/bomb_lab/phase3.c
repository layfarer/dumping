void phase_3(char *input) {
    int x, y; // x at rsp+8, y at rsp+12

    // format string at 0x4025cf is "%d %d"
    int n = sscanf(input, "%d %d", &x, &y);
    if (n <= 1) explode_bomb(); // +29..+34: need at least 2 items

    if ((unsigned)x > 7) explode_bomb(); // +39..+44: ja is unsigned, so x in 0..7

    int expected;
    switch (x) {                          // +50: jmp *0x402470(,%rax,8)
        case 0: expected = 0xcf;  break;  // 207
        case 1: expected = 0x137; break;  // 311
        case 2: expected = 0x2c3; break;  // 707
        case 3: expected = 0x100; break;  // 256
        case 4: expected = 0x185; break;  // 389
        case 5: expected = 0xce;  break;  // 206
        case 6: expected = 0x2aa; break;  // 682
        case 7: expected = 0x147; break;  // 327
    }

    if (y != expected) explode_bomb();    // +123..+129
}
