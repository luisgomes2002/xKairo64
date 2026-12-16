---
name: kairo-spec
description: Use when a new xKairo64 capability is asked for (a group of instructions, a loader, syscalls, the JIT, a UI) and there is no approved spec in docs/specs/ yet, including "quick" requests.
argument-hint: "[o que construir]"
---

# xKairo64: escrever a spec (etapa 1)

Pedido: $ARGUMENTS

Nenhum código ou plano até o Luis aprovar.

1. Rode `kairo-status`. Leia `AGENTS.md` e as specs sobre o mesmo assunto.
2. Pergunte uma coisa por mensagem, em linguagem simples: o que ele quer ver funcionando, o que fica de fora, o que quer aprender com isso. Quando ele disser "decide você", proponha algo concreto e marque como decisão sua.
3. Crie a branch `feature/<slug>` a partir de `main`.
4. Escreva `docs/specs/YYYY-MM-DD-<slug>.md`, curto:

```markdown
# <Nome>

Status: rascunho
Branch: feature/<slug>

## Por quê
## O que funciona no fim
<!-- o comando que se roda e a saída esperada -->
## Fora do escopo
## Comportamento
<!-- instruções, formatos, chamadas de sistema, limites e cada caso de erro -->
## O que se aprende
## Decisões
<!-- do Luis e, separadas, as do agente -->
## Perguntas em aberto
<!-- vazio antes de aprovar -->
```

5. Mostre o caminho e um resumo de 5 linhas e pergunte: "Aprova a spec?" Espere. Com o sim: `Status: aprovada por Luis em <data>`, commit `<slug>: spec`, e siga para `kairo-plan`.

Só o Luis aprova. Nunca escreva a aprovação por conta própria.
