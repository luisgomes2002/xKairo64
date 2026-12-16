// Escreve um texto na saída e encerra com código 0, pelas chamadas de sistema do iOS.
    adr x1, message         // X1: onde está o texto
    movz x0, #1             // X0: saída padrão
    movz x2, #15            // X2: quantos bytes
    movz x16, #4            // X16: chamada 4, write
    svc #0x80
    movz x0, #0             // código de saída
    movz x16, #1            // chamada 1, exit
    svc #0x80
message:
    .ascii "hello from ARM\n"
    .balign 4
