int func4(int x, int lo, int hi) {
    int mid = lo + (hi - lo) / 2; // +4..+17
    if (mid > x) // fall through at +22
        return 2 * func4(x, lo, mid - 1); // +32
    if (mid == x) // +36
        return 0;
    return 2 * func4(x, mid + 1, hi) + 1;
}

/*
mid < x return 2 * r + 1 (always odd)
mid > x return 2 * r (== 0 when r = 0)
*/


