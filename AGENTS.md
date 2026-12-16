# xKairo64

Emulador de ARM64 (AArch64) escrito em Rust. **Objetivo principal: um emulador de iOS para o Luis testar aplicações, começando por iPhone e rodando no Windows (x86-64).** Aprender continua fazendo parte. Linux vem depois.

## 1. Etapas do projeto

Cada etapa funciona sozinha. Só começa a próxima quando a atual está pronta.

| Etapa | Pronta quando |
| --- | --- |
| 1 | Interpreta `MOVZ`, `ADD`, `SUB`, `B` e `RET`, no terminal e numa janela de depuração (GPUI) |
| 2 | Roda um programa Mach-O de terminal escrito por nós |
| 3 | Traduz para x86-64 com `cranelift` e dá o mesmo resultado do interpretador |
| 4 | Atende as bibliotecas básicas do iOS e o runtime de Objective-C, escritos por nós |
| 5 | Mostra a tela do iPhone e responde a toque |
| 6 | Roda um app do Luis |

O interpretador continua existindo depois do JIT: é a referência para conferir o tradutor.

## 2. Ensinar enquanto constrói

- Antes de escrever código com um conceito novo (de Rust ou de ARM64), explique em poucas linhas, em português, e diga onde conferir (manual da ARM, The Rust Book).
- Faça passos pequenos, que dê para ler de uma vez.
- Se o Luis quiser escrever um trecho, escreva o teste, deixe o trecho para ele e revise depois.
- Prefira código claro a código esperto. Otimização só com medição.
- Dependência nova só com a aprovação do Luis, dizendo o que ela faz e o que ele deixaria de aprender ao usá-la.

## 3. Código

- Nomes no código em inglês; comentários e documentos em português. Comentário explica o porquê. Mensagens do programa (janela e terminal) de preferência em inglês; português também pode. O `README.md` é somente em inglês.
- Cada área fica no seu módulo (pasta quando tem mais de uma parte). Uma área nova ganha um módulo novo, e um arquivo que passa a juntar responsabilidades é dividido antes de crescer.
- O núcleo (`decode`, `interp`, `memory`, `machine`) não depende de `host` nem da janela. Os nomes seguem o manual da ARM e o formato Mach-O.
- O que depende do sistema (memória executável, arquivos, console, janela) fica em `src/host/`. O resto não sabe se está no Windows ou no Linux. A interface em GPUI é um pacote separado (`crates/xkairo64-gui`); o emulador não depende dela.
- Decodificar e executar são separados: o decodificador devolve um `enum` de instrução; o interpretador e o JIT consomem o mesmo `enum`.
- Instrução desconhecida vira erro com o endereço e os 4 bytes em hexadecimal. Nunca `panic!` e nunca ignorar em silêncio.
- **O programa emulado não é confiável.** Todo acesso à memória dele é conferido contra os limites; nenhum ponteiro ou caminho dele vai direto para o Windows; só as chamadas de sistema implementadas existem.
- `unsafe` só onde não há alternativa, pequeno, com um comentário `// SAFETY:` dizendo o que garante a segurança.
- Nada da Apple no repositório (binários, bibliotecas, firmware, SDK). Programas de teste são escritos por nós.
- Antes de copiar código de outro emulador, conferir a licença e perguntar.

## 4. Testes e checks

Todos rodam no PC do Luis. Antes de entregar, rode e informe quantos passaram e quantos falharam:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- Docker serve para gerar programas ARM64 de teste e para comparar com uma referência (`qemu-aarch64`). Use containers descartáveis.
- Suíte que não puder rodar: diga qual e por quê.

## 5. Git

- Versão `x.y.z` no `Cargo.toml` da raiz. Sobe por conjunto de mudanças, não a cada PR: uma etapa entregue sobe o `y`, um pacote de correções sobe o `z`. A `1.0.0` é quando o iPhone funcionar perfeitamente, e quem decide é o Luis. A tabela do `README.md` diz o que cada versão trouxe.
- Branches `feature/<slug>`, `fix/<slug>` ou `chore/<slug>`, a partir de `main`. Nunca commitar direto em `main`, nunca force-push.
- Commit e push só quando o Luis pedir ou quando uma etapa do fluxo mandar commitar na própria branch. Push só a pedido. **Quem faz o merge é o Luis.**

## 6. Fluxo de trabalho

As skills do projeto substituem as skills genéricas de plugins (brainstorming, planos, debugging, code review). Comece a etapa certa sozinho.

| Etapa | Skill | Saída | Para antes de seguir? |
| --- | --- | --- | --- |
| Status | `kairo-status` | o que já está em andamento | não |
| Spec | `kairo-spec` | `docs/specs/YYYY-MM-DD-<slug>.md` | sim, o Luis aprova |
| Plano | `kairo-plan` | `docs/plans/YYYY-MM-DD-<slug>.md` | sim, o Luis aprova |
| Build | `kairo-build` | commits na branch, teste falhando primeiro | não |
| Review | `kairo-review` | achados corrigidos ou registrados | não |
| PR | `kairo-pr` | PR ou branch pronta para merge | sim, o Luis faz o merge |

Bug: `kairo-fix`, sem spec nem plano. Instruções ARM64: carregue `kairo-isa`. Testes que rodam o executável e medições de desempenho: `kairo-e2e`.

Agentes em `.claude/agents/`: `kairo-plan-checker`, `kairo-implementer`, `kairo-reviewer`, `kairo-security-reviewer`, `kairo-test-runner`. Os revisores só leem.
