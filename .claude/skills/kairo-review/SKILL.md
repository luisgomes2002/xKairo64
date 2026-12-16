---
name: kairo-review
description: Use when an xKairo64 branch is implemented (all plan tasks done, or a fix is done) and needs review before the PR or merge, or when someone asks to review a branch.
argument-hint: "[branch, padrão: atual]"
---

# xKairo64: revisar a branch (etapa 4)

Branch: $ARGUMENTS

## 1. Empacotar
```bash
slug=<slug>; mkdir -p .kairo/work/$slug
{ git log --oneline main..HEAD; echo; git diff --stat main...HEAD; echo; git diff -U10 main...HEAD; } > .kairo/work/$slug/review.diff
```

## 2. Despachar
Cada revisor recebe o pacote, os caminhos da spec e do plano, os Pontos de atenção e o registro de progresso.

| O que mudou | Agente |
| --- | --- |
| sempre | `kairo-reviewer` |
| memória do programa emulado, carregador ELF ou Mach-O, syscalls, JIT, `src/host/`, qualquer `unsafe` | `kairo-security-reviewer` |

Mudança pequena (menos de 150 linhas e nada na segunda linha): só o `kairo-reviewer`, com `model: sonnet`.

## 3. Triar
Reclassifique cada achado pelo efeito real.
- **Crítico ou importante:** teste que reproduz, falha, correção, passa. Se não for corrigir, anote o motivo e o custo.
- **Menor:** anote como adiado e não corrija sem pedido.

Problema achado no caminho, fora do diff (teste instável, check quebrado): se for pequeno, corrija nesta branch com o teste que prova; senão, avise o Luis e cite no PR. Não fica só no relatório.

Uma rodada só. Faça o commit das correções e siga para `kairo-pr`.
