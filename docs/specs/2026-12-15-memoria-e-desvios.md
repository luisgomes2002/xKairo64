# Memória, funções e desvios (etapa 2a)

Status: aprovada por Luis em 2026-12-15
Branch: feature/memoria-e-desvios

## Por quê

Um programa compilado usa a pilha, lê e escreve na memória, chama funções e decide o que fazer logo nas primeiras linhas. Sem isso o emulador não roda nada vindo de um compilador, e o carregador de Mach-O (2b) não teria o que carregar.

## O que funciona no fim

Três programas em C, compilados para ARM64 com `clang`, rodam no terminal e na janela:

| Programa | O que exercita | `X0` no fim |
| --- | --- | --- |
| `sum.c` | laço e vetor na pilha | 55 |
| `fib.c` | `fib(15)` recursivo | 610 |
| `text.c` | bytes: copiar e inverter um texto | 419 |

```bash
cargo run -p xkairo64 -- tests/programs/fib.bin
cargo run -p xkairo64-gui -- tests/programs/fib.bin
```

Cada um é testado compilado sem otimização (`-O0`) e com (`-O1`).

## Fora do escopo

Mach-O, chamadas de sistema, variáveis globais que mudam, ponto flutuante e SIMD, instruções atômicas, JIT, bibliotecas do iOS.

## Comportamento

### Instruções novas

A lista saiu do que o `clang` gera para os três programas, mais as formas vizinhas comuns.

| Grupo | Instruções |
| --- | --- |
| Aritmética | `ADD`/`SUB` com registrador estendido; `ADDS`, `SUBS` (inclusive `CMP`, `CMN`); `MADD`, `MSUB` (`MUL`); `SMULH`, `UMULH`; `SDIV`, `UDIV` |
| Lógica | `AND`, `ORR`, `EOR`, `ANDS`, com registrador deslocado e com imediato; `MOV` de registrador |
| Bits e constantes | `MOVN`, `MOVK`; `SBFM`, `UBFM` (`LSL`, `LSR`, `ASR`, `SXTW`, `UXTB`); `ADR`, `ADRP`; `NOP` |
| Escolha | `CSEL`, `CSINC`, `CSINV`, `CSNEG` (`CSET`, `CINC`) |
| Desvios | `BL`, `BR`, `BLR`, `B.cond`, `CBZ`, `CBNZ`, `TBZ`, `TBNZ` |
| Memória | `LDR`, `STR` (e `LDUR`, `STUR`) de 1, 2, 4 e 8 bytes, com e sem sinal; `LDP`, `STP` |

Modos de endereço: deslocamento, pré-incremento, pós-incremento e registrador.

Codificações reservadas, e as de resultado imprevisível pelo manual (como `LDP` com os dois destinos iguais), contam como instrução desconhecida.

### Flags

`N`, `Z`, `C` e `V` passam a existir e só mudam com `ADDS`, `SUBS` e `ANDS`.

### Memória

| Região | Endereços | Permissão |
| --- | --- | --- |
| Programa (código e constantes) | a partir de `0x10000` | só leitura |
| Pilha, 1 MiB | de `0x7FF00000` a `0x80000000` | leitura e escrita |

- `SP` começa em `0x80000000`.
- Dados podem ser lidos e escritos em endereço não alinhado, como no hardware.
- Divisão por zero dá zero, como no ARM64.

### Janela

Ganha as flags e um painel com as 8 palavras de 8 bytes a partir do `SP`.

### Erros

Sem `panic!`, com o endereço da instrução:

| Caso | Mensagem informa |
| --- | --- |
| Leitura ou escrita fora das regiões (inclusive estouro da pilha) | o endereço acessado, o tamanho e o `PC` |
| Escrita na região do programa | o endereço e o `PC` |
| `SP` fora de múltiplo de 16 usado como base de um acesso | o `SP` e o `PC` |

## Testes

Cada família de instrução tem testes de decodificação (palavras geradas por um montador) e de execução. Os três programas rodam pelo executável. O valor esperado é o do mesmo C compilado e rodado nativamente; havendo diferença, comparo com `qemu-aarch64` em container.

## O que se aprende

Em A64: a convenção de chamada, o quadro de pilha, as flags e os modos de endereço. Em Rust: `trait`, fatias e erros com mais contexto.

## Decisões

### Do Luis

- Começar a etapa 2.

### Do agente

- A etapa 2 é dividida em 2a (esta) e 2b (Mach-O e `write`/`exit`).
- A entrada continua sendo um arquivo sem cabeçalho; os `.c` e os `.bin` ficam em `tests/programs/`, gerados em container.
- Os programas são compilados sem registradores de ponto flutuante (`-mgeneral-regs-only`).
- O limite de 1.000.000 de instruções continua.
- Enquanto o PR #1 não entrar na `main`, esta branch parte da branch da etapa 1.

## Perguntas em aberto

Nenhuma.
