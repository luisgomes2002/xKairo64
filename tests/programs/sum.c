__attribute__((noinline)) static long sum(const int *v, int n) {
    long total = 0;
    for (int i = 0; i < n; i++) total += v[i];
    return total;
}
__attribute__((section(".text.start"))) long start(void) {
    volatile int v[10];
    for (int i = 0; i < 10; i++) v[i] = i + 1;
    return sum((const int *)v, 10);
}
