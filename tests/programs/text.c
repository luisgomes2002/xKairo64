__attribute__((noinline)) static int length(const volatile char *s) {
    int n = 0;
    while (s[n]) n++;
    return n;
}
__attribute__((noinline)) static void reverse(volatile char *s, int n) {
    for (int i = 0, j = n - 1; i < j; i++, j--) { char t = s[i]; s[i] = s[j]; s[j] = t; }
}
__attribute__((section(".text.start"))) long start(void) {
    volatile char s[16];
    const volatile char *hello = "xKairo64";
    int i = 0;
    do { s[i] = hello[i]; } while (hello[i++]);
    int n = length(s);
    reverse(s, n);
    long h = 0;
    for (i = 0; i < n; i++) h = h * 31 + (unsigned char)s[i];
    return h % 1000 + (h / 7 > 3 ? 1 : 0);
}
