// Escreve um texto e termina quando o main retorna.
#include "ios.h"

int main(void) {
    sys_write(1, "hello, iOS\n", 11);
    return 0;
}
