---
name: kairo-isa
description: Use when adding or changing the decoding, interpretation or JIT translation of an ARM64 instruction in xKairo64, or when debugging wrong registers, flags or branches.
---

# Instruções ARM64

Fonte de verdade: o *Arm Architecture Reference Manual for A-profile* (seção A64). Não confie na memória para codificação de bits: confira no manual ou monte a instrução com um assembler e compare os bytes.

## Base
- Toda instrução tem 4 bytes, little-endian.
- `X0` a `X30` têm 64 bits; `W0` a `W30` são a metade baixa, e escrever em `W` **zera** os 32 bits altos.
- O número 31 é `XZR` (lê zero, ignora escrita) **ou** `SP`, conforme a instrução. Em `ADD`/`SUB` com imediato é `SP`; nas versões que alteram flags (`ADDS`, `SUBS`), o destino 31 é `XZR` (é assim que existe `CMP`).
- Flags `NZCV`: só mudam nas instruções que as pedem. Na subtração, `C = 1` significa que **não** houve empréstimo.
- Saltos: deslocamento com sinal, em instruções (multiplique por 4), relativo ao endereço da própria instrução.
- `RET` sem operando usa `X30`.
- `MOV` é apelido de outras instruções (`MOVZ`, `ORR`, `ADD`).

## Linux em AArch64 (etapa 2)
Chamada de sistema com `svc #0`: número em `x8`, argumentos em `x0` a `x5`, retorno em `x0`. `write` = 64, `exit` = 93, `exit_group` = 94.

## Para cada instrução nova
1. Variante no `enum`, decodificação e execução, nessa ordem.
2. Teste de decodificação com os bytes gerados por um assembler de verdade, anotando no teste o texto em assembly.
3. Teste de execução com os casos de borda: 0, valor máximo, mínimo com sinal, estouro, registrador 31, versão de 32 bits.
4. Teste de que um padrão de bits parecido, mas não suportado, vira erro.
5. Quando houver JIT: o mesmo programa no interpretador e no JIT dá o mesmo estado final.
6. Divergência ou dúvida: compare com `qemu-aarch64` num container descartável.
