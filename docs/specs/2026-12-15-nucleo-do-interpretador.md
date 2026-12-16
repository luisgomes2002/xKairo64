# Núcleo do interpretador (etapa 1)

Status: aprovada por Luis em 2026-12-15
Branch: feature/nucleo-do-interpretador

## Por quê

É a base do emulador: estado da CPU, memória com limites, decodificador e interpretador. As etapas seguintes acrescentam instruções, carregadores e o JIT sobre esse mesmo código.

## O que funciona no fim

```bash
cargo run -- tests/programs/soma.bin
```

`soma.bin` tem 16 bytes: `MOVZ X0, #2`, `MOVZ X1, #3`, `ADD X0, X0, X1`, `RET`. A saída são os registradores, um por linha, de `X0` a `X30`, depois `SP` e `PC`:

```
X0  = 0x0000000000000005
X1  = 0x0000000000000003
X2  = 0x0000000000000000
...
X30 = 0xfffffffffffffff0
SP  = 0x0000000000000000
PC  = 0xfffffffffffffff0
```

## Fora do escopo

Flags (`ADDS`, `SUBS`, `B.cond`), loads e stores, pilha, ELF, chamadas de sistema, JIT, Mach-O e interface gráfica.

## Comportamento

### Entrada

- Um argumento: o caminho de um arquivo com instruções de 32 bits em little-endian, sem cabeçalho.
- O arquivo é carregado no endereço `0x10000` e a execução começa ali.
- Registradores e `SP` começam em zero. `X30` começa em `0xfffffffffffffff0`, o endereço de retorno que encerra o programa.

### Instruções

| Instrução | Formas aceitas |
| --- | --- |
| `MOVZ` | `W` e `X`, com deslocamento de 0 ou 16 (mais 32 ou 48 em `X`) |
| `ADD`, `SUB` | imediato de 12 bits (com ou sem `LSL #12`) e registrador deslocado (`LSL`, `LSR`, `ASR`), em `W` e `X` |
| `B` | deslocamento de 26 bits com sinal, vezes 4 |
| `RET` | `RET Xn`; sem operando, `X30` |

- O registrador 31 é `SP` na forma imediata de `ADD`/`SUB` e zero (`XZR`) nas demais.
- Escrever em um registrador `W` zera os 32 bits de cima.
- Codificações reservadas dessas instruções contam como instrução desconhecida.

### Fim e erros

O programa termina com sucesso quando um `RET` salta para `0xfffffffffffffff0`. O código de saída é 0.

Os erros vão para a saída de erro, sem `panic!`:

| Caso | Mensagem informa | Código |
| --- | --- | --- |
| Sem argumento ou com argumentos demais | como usar | 2 |
| Arquivo ilegível, vazio, maior que 16 MiB ou de tamanho não múltiplo de 4 | o caminho e o motivo | 1 |
| Instrução desconhecida | o endereço e os 4 bytes em hexadecimal | 1 |
| `PC` fora do programa (inclusive chegar ao fim sem `RET`) | o endereço | 1 |
| `PC` não múltiplo de 4 | o endereço | 1 |
| Mais de 1.000.000 de instruções (laço sem fim) | o limite e o `PC` | 1 |

## O que se aprende

Em Rust: `struct`, `enum`, `match`, `Result`, módulos e testes. Em A64: a codificação dessas cinco instruções e a diferença entre `SP` e `XZR`.

## Decisões

### Do Luis

- Começar direto pelo projeto, sem exercícios separados.

### Do agente

- O agente escreve o código em passos pequenos e explica cada conceito novo. O Luis pode assumir qualquer trecho.
- Um único pacote Cargo (`xkairo64`, edição 2024), com biblioteca e executável, sem dependências.
- Decodificador e interpretador em módulos separados; a leitura do arquivo fica em `src/host/`.
- Entrada em arquivo binário, o caminho mais curto até o carregador de ELF da etapa 2.
- `ADD`/`SUB` já com as formas imediata e de registrador, que são as que um compilador gera.
- Mensagens de erro em português.
- As codificações de `soma.bin` são conferidas com um montador ARM64 em container Docker.

## Perguntas em aberto

Nenhuma.
