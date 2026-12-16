---
name: kairo-status
description: Use when someone asks what is in progress in xKairo64 or where the project stopped, and before starting any spec, plan, build or fix.
argument-hint: "[assunto, opcional]"
---

# xKairo64: o que está em andamento

Procurando: $ARGUMENTS

Só leitura: não cria branch, commit nem comentário.

```bash
git branch --no-merged main --sort=-committerdate
git status --short
git log --oneline -10
```

Para cada branch não mergeada, leia o título e o `Status:` das specs e planos que ela adiciona (`git diff --name-only main...<b> -- docs`, depois `git show <b>:<caminho>`). Se houver remoto, veja também `gh pr list --state open`.

Responda com: a etapa atual do projeto (AGENTS.md §1), uma linha por branch (estágio: spec, plano, construindo, pronta para merge) e o próximo passo. Se não houver nada, diga em uma linha.

Se o repositório ainda não existir, diga isso e sugira `git init`.
