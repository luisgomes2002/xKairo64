---
name: kairo-build
description: Use when an xKairo64 plan in docs/plans/ is approved and its tasks need implementing, or when resuming a build that stopped midway.
argument-hint: "[docs/plans/<arquivo>.md]"
---

# xKairo64: construir o plano (etapa 3)

Plano: $ARGUMENTS

Recuse começar se o plano não estiver aprovado.

## Preparar
1. Leia o plano e a spec. Guarde Restrições e Pontos de atenção.
2. Vá para a branch do plano. Nunca trabalhe em `main`.
3. Registro de progresso: `.kairo/work/<slug>/progress.md`, primeira linha `# plano: <caminho>`. Tarefa marcada `concluída` não se refaz; confie no `git log`, não na memória.

## Cada tarefa, em ordem
1. Releia o texto dela.
2. Explique o conceito do campo **Aprende** (AGENTS.md §2) e pergunte se o Luis quer escrever esse trecho.
3. Se envolver instrução ARM64, carregue `kairo-isa`.
4. Escreva o teste e **veja falhar pelo motivo previsto**. Teste que passa antes do código está errado.
5. Implemente o mínimo e rode o comando da tarefa.
   - Funções curtas, no máximo 3 níveis de indentação, saída antecipada em vez de `else` aninhado. O decodificador pode ser um `match` longo, desde que cada braço chame uma função.
   - Código errado: ache a causa antes de mudar (`kairo-fix`). Plano errado: faça a menor mudança que ainda atende a spec e anote `Tarefa N: decisão: <o quê> — <por quê> — <custo se estiver errada>`.
6. Rode `cargo test` inteiro. Teste que roda o executável segue `kairo-e2e`.
   - O que você não consegue conferir (uma janela, o teclado, o ícone) vira um passo a passo no registro: `Tarefa N: verificação manual pendente: <passos> → <esperado>`. Nunca diga que viu o que não viu.
7. Commit com a mensagem do plano. Sem push.
8. Anote `Tarefa N: concluída (<sha>, <comando> → <resultado>)`.

Tarefa grande e bem definida pode ir para o `kairo-implementer`, só se o Luis não quiser escrevê-la. Confira o resultado rodando os testes você mesmo.

## Só isto para o build
Algo destrutivo ou irreversível, dependência nova, ou um plano tão errado que todo caminho vira chute. No resto, decida, anote e siga.

Com todas as tarefas concluídas, siga para `kairo-review`.
