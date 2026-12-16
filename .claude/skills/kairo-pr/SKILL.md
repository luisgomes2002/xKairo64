---
name: kairo-pr
description: Use when an xKairo64 branch has been reviewed and is ready to merge, or when someone asks to open, update or describe a PR.
argument-hint: "[branch, padrão: atual]"
---

# xKairo64: entregar (etapa 5)

1. `git status --short` vazio (ou as sobras explicadas). Pelo `kairo-test-runner`:
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
Vermelho para aqui. Nunca afirme um check que não rodou.

2. Atualize o `README.md` (o que já roda e como) e o `AGENTS.md` quando uma regra ou etapa mudar.

3. Só se o Luis pediu para publicar e houver remoto: `git push -u origin <branch>` e `gh pr create --base main`, com o token do dono do repositório (instruções globais dele). O texto leva: o que passou a funcionar, o que se aprendeu, os testes com os números, decisões e pendências. Sem remoto, apenas diga que a branch está pronta.

4. **O Luis faz o merge.** Informe o que falta e, depois do merge, apague `.kairo/work/<slug>/`.
