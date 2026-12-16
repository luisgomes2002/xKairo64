// Variáveis globais, tabelas de ponteiros (que o carregador tem de corrigir), erros do
// write e exit. Sai com 7 quando tudo dá certo.
#include "ios.h"

int passed = 4;
int zeroed[64];
static const char *const constant_table[] = {"constant table\n"};
static const char *writable_table[] = {"writable table\n"};
const char *error_message = "to stderr\n";

static void print(int fd, const char *text) {
    unsigned long len = 0;
    while (text[len]) {
        len++;
    }
    sys_write(fd, text, len);
}

int main(void) {
    // `volatile` obriga a ler da memória, sem o compilador adivinhar o resultado.
    volatile int index = 7;
    volatile int first = 0;

    if (zeroed[index] == 0) {
        passed++;
    }
    if (sys_write(99, "x", 1) == -9) {
        passed++;
    }
    if (sys_write(1, (const void *)8, 4) == -14) {
        passed++;
    }
    print(1, constant_table[first]);
    print(1, writable_table[first]);
    print(2, error_message);
    sys_exit(passed);
}
