---
name: kairo-fix
description: Use when something in xKairo64 is broken or behaves wrong (failing test, wrong register or flag value, crash, panic, unknown instruction, different result between interpreter and JIT), before proposing or making any fix.
argument-hint: "[o que quebrou]"
---

# xKairo64: corrigir um bug

Bug: $ARGUMENTS

**Sem correção sem causa raiz, e sem causa raiz sem evidência.**

1. Se corrigir exige uma capacidade nova (instrução ou syscall ainda não especificada), é `kairo-spec`. Senão, crie `fix/<slug>`.
2. Reproduza: o programa ou os bytes, o resultado esperado e o obtido.
3. Junte evidência:
   - em qual instrução diverge (rastreie PC e registradores, instrução por instrução);
   - compare com a referência (`qemu-aarch64` no Docker) e com o manual da ARM;
   - suspeitos comuns: registrador 31 como `SP` em vez de `XZR` (ou o contrário), escrita em `W` sem zerar a metade alta, flag `C` invertida na subtração, imediato sem extensão de sinal, deslocamento de salto sem multiplicar por 4, leitura em big-endian.
4. Uma hipótese por vez: "X é a causa porque <evidência>". Teste com a menor checagem possível.
5. Escreva o teste que falha por causa do bug e veja falhar. Corrija na origem. Veja passar e rode `cargo test`.
6. Deixe uma barreira: o teste fica e, se o erro pode se repetir em outra instrução, faça a forma certa ser a fácil (um tipo, uma função única para ler o registrador).
7. Explique ao Luis a causa: é um bom momento de aprendizado.

Teste que falha e passa sozinho também é bug: ache a causa (`kairo-e2e`), não rode de novo até ficar verde.

Três tentativas sem resolver: pare e conte o que aprendeu.

Commit `Fix <o quê>` e siga para `kairo-review`.
