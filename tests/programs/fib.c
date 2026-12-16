__attribute__((noinline)) static long fib(int n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
__attribute__((section(".text.start"))) long start(void) { return fib(15); }
