---
name: kairo-e2e
description: Use when writing or fixing xKairo64 end-to-end tests that run the real executable on a test program, when a test is flaky, or when measuring emulator performance (interpreter or JIT).
---

# xKairo64: testes de ponta a ponta e desempenho

## Testes
- Ficam em `tests/` e rodam o executável de verdade, achado com `env!("CARGO_BIN_EXE_xkairo64")`.
- Os programas emulados ficam em `tests/programs/`: o fonte (`.s`) **e** o binário pronto, para `cargo test` não depender do Docker. Um script gera os binários de novo num container descartável; mudou o fonte, gere e commite os dois juntos.
- Cada teste confere a saída padrão, o código de saída e, no caso de erro, a mensagem (endereço e bytes da instrução).
- Todo teste tem limite de tempo: um salto errado vira laço infinito.
- Nada de esperar um tempo fixo nem de depender da ordem dos testes. Cada um usa os próprios arquivos.
- A partir da etapa 3, o mesmo programa roda no interpretador e no JIT, e os dois resultados têm de ser iguais.

## Teste que falha e passa sozinho
Não rode de novo até ficar verde. Leia a falha e ache a causa (arquivo compartilhado, ordem, memória não inicializada, `unsafe`) antes de seguir.

## Desempenho
- Meça só com `cargo build --release`, cinco vezes, e anote a mediana e a pior, com o programa usado e a máquina.
- **A estimativa vem da medição.** Não coloque limite de tempo num teste antes de ter esses números; depois, o limite é a pior medição x 1,5.
- Só otimize o que a medição mostrou ser lento, e meça de novo depois.
- Limite estourado é um achado: descubra o motivo antes de aumentar o número.
