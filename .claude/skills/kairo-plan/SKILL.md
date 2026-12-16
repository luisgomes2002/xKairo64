---
name: kairo-plan
description: Use when an xKairo64 spec in docs/specs/ is approved and has no plan in docs/plans/ yet, or when an approved plan must change mid-build.
argument-hint: "[docs/specs/<arquivo>.md]"
---

# xKairo64: escrever o plano (etapa 2)

Spec: $ARGUMENTS

Recuse começar se a spec não estiver aprovada.

O plano guarda as decisões que quem implementa não consegue tomar sozinho: arquivos, nomes, assinaturas, valores e os testes que provam cada tarefa. Não é o código.

Escreva `docs/plans/YYYY-MM-DD-<slug>.md`:

```markdown
# Plano: <nome>

Status: rascunho
Spec: docs/specs/<arquivo>.md
Branch: feature/<slug>

**Objetivo:** uma frase. **Arquitetura:** 2 ou 3 frases.

## Restrições
<!-- valores exatos da spec e do AGENTS.md -->
## Pontos de atenção
<!-- até 5 entradas ou falhas mais prováveis, com o comportamento esperado e "testado na Tarefa N" -->

### Tarefa N: <nome>
**Arquivos:** criar / mudar / testar
**Interfaces:** usa (assinaturas de tarefas anteriores) / produz
**Aprende:** o conceito de Rust ou ARM64 que aparece aqui
- [ ] escrever o teste que falha (nome e valores)
- [ ] `cargo test <nome>`; esperado: falha porque <motivo>
- [ ] implementar `<assinatura>`
- [ ] `cargo test <nome>`; esperado: passa
- [ ] commit `<escopo>: <mensagem>`
```

Ao definir as interfaces, siga a tabela "Padrões de projeto em Rust" da skill `kairo-build`, e anote na tarefa o padrão que ela usar.

Uma tarefa é a menor unidade com teste próprio. Nada de "tratar casos de borda". A última tarefa é sempre: os três checks do AGENTS.md §4, documentação e PR.

Despache o `kairo-plan-checker` com os caminhos da spec e do plano. Responda o que já está decidido, resolva o que não muda o que será construído e pergunte ao Luis o resto, numa mensagem só.

Mostre as tarefas, uma linha cada, e pergunte: "Aprova o plano?" Espere. Com o sim: `Status: aprovado por Luis em <data>`, commit `<slug>: plano`, e siga para `kairo-build`. Se o plano mudar no meio, volte a `rascunho` e peça aprovação das tarefas mudadas.
