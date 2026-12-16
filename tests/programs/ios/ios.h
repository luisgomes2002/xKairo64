// As duas chamadas de sistema que o emulador atende, sem SDK da Apple e sem libSystem.
// No Linux usa a libc, para saber o resultado que os programas devem dar.

#ifdef __linux__

#include <errno.h>
#include <unistd.h>

static long sys_write(int fd, const void *buffer, unsigned long len) {
    long result = write(fd, buffer, len);
    return result < 0 ? -errno : result;
}

#define sys_exit _exit

#else

// Como no iOS: número em x16, argumentos a partir de x0 e a flag C ligada no erro.
static long sys_write(int fd, const void *buffer, unsigned long len) {
    register long x16 __asm__("x16") = 4;
    register long x0 __asm__("x0") = fd;
    register const void *x1 __asm__("x1") = buffer;
    register unsigned long x2 __asm__("x2") = len;
    long failed;
    __asm__ volatile("svc #0x80\n\tcset %1, cs"
                     : "+r"(x0), "=r"(failed)
                     : "r"(x16), "r"(x1), "r"(x2)
                     : "memory", "cc");
    return failed ? -x0 : x0;
}

static _Noreturn void sys_exit(int code) {
    register long x16 __asm__("x16") = 1;
    register long x0 __asm__("x0") = code;
    __asm__ volatile("svc #0x80" : : "r"(x16), "r"(x0));
    __builtin_unreachable();
}

#endif
