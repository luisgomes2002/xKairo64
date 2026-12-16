# Carregador de Mach-O, `write` e `exit` (etapa 2b)

Status: aprovada por Luis em 2026-12-16
Branch: feature/memoria-e-desvios

## Por quê

Um app de iPhone é um arquivo Mach-O que pede ao sistema tudo o que não sabe fazer sozinho. Carregar esse formato e atender as duas primeiras chamadas de sistema fecha a etapa 2.

## O que funciona no fim

Dois programas em C, compilados como executáveis iOS ARM64 com o `clang` e o `ld64.lld` do Debian, sem SDK da Apple:

| Programa | O que exercita | Saída | Código de saída |
| --- | --- | --- | --- |
| `hello.c` | `write` e retorno do `main` | `hello, iOS` | 0 |
| `globals.c` | variáveis globais que mudam, globais zeradas, tabela de ponteiros para textos, `write` com erro, `exit` | três linhas, uma delas na saída de erro | 7 |

```bash
cargo run -p xkairo64 -- tests/programs/hello.macho
cargo run -p xkairo64-gui -- tests/programs/globals.macho
```

No terminal aparece só o que o programa escreveu, e o emulador sai com o código do programa. Na janela, um painel novo mostra a saída e a linha de estado diz `finished (exit code 7)`.

Os `.bin` sem cabeçalho continuam funcionando como hoje, inclusive a lista de registradores no fim.

## Fora do escopo

Bibliotecas dinâmicas (inclusive a `libSystem`), Objective-C, arquivos universais (*fat*), `arm64e`, apps cifrados da App Store, assinatura de código, pacotes `.app` e `.ipa`, `read` e outras chamadas de sistema, argumentos do programa, threads, ponto flutuante e JIT.

## Comportamento

### Formato

O arquivo que começa com o número mágico do Mach-O de 64 bits (`0xFEEDFACF`) passa pelo carregador novo; os demais seguem como programa sem cabeçalho.

| Item | O que é aceito |
| --- | --- |
| Cabeçalho | ARM64 (não `arm64e`), tipo executável (`MH_EXECUTE`) |
| `LC_SEGMENT_64` | carregado no endereço que o arquivo pede, com a permissão dele; o que passa do tamanho no arquivo começa zerado |
| `__PAGEZERO` | nada é mapeado; acessar é erro |
| `LC_MAIN` | dá o ponto de entrada |
| `LC_DYLD_CHAINED_FIXUPS` | os ponteiros internos (*rebase*) são corrigidos, nos formatos `DYLD_CHAINED_PTR_64` e `_64_OFFSET`; ligação com biblioteca (*bind*) é erro |
| `LC_LOAD_DYLINKER`, símbolos, UUID, versão e outros comandos informativos | ignorados |

Os segmentos precisam ficar entre `0x1_0000_0000` e `0x1_1000_0000` (256 MiB) e não podem se sobrepor. O limite de 16 MiB por arquivo continua.

### Início e fim

- A pilha do Mach-O tem 1 MiB e termina em `0x1_7000_0000`. A dos `.bin` não muda.
- `X0` a `X3` (argumentos do `main`) começam em zero.
- O programa termina quando o `main` retorna ou quando chama `exit`. O código de saída são os 8 bits de baixo de `W0`.

### Chamadas de sistema

`SVC #0x80`, com o número em `X16` e os argumentos a partir de `X0`. Como no iOS, o sucesso desliga a flag `C`; o erro liga `C` e põe o número do erro em `X0`.

| Número | Chamada | Comportamento |
| --- | --- | --- |
| 1 | `exit(code)` | termina o programa |
| 4 | `write(fd, buffer, len)` | `fd` 1 é a saída, 2 é a saída de erro; devolve `len`. Outro `fd`: erro 9 (`EBADF`). Buffer fora da memória: erro 14 (`EFAULT`), sem escrever nada |

Os `.bin` também podem usar as duas chamadas. A saída de um programa tem no máximo 1 MiB no total.

### Instruções novas

`SVC`, `LDR` e `LDRSW` de literal, e o que mais o `clang` gerar para os dois programas (o plano lista).

### Erros

Sem `panic!`. O arquivo é tratado como hostil: todo deslocamento e tamanho do cabeçalho é conferido antes do uso.

| Caso | Mensagem informa | Quando |
| --- | --- | --- |
| Mach-O truncado ou com campos que apontam para fora | o caminho e o que está errado | ao carregar |
| Outra arquitetura, `arm64e`, universal ou tipo que não é executável | o que veio e o que é aceito | ao carregar |
| Pede biblioteca dinâmica, usa *bind* ou está cifrado | que ainda não há suporte | ao carregar |
| Sem `LC_MAIN`, entrada fora do código, segmentos fora da faixa ou sobrepostos | o motivo | ao carregar |
| Outro comando que o formato marca como obrigatório (`LC_REQ_DYLD`) | o número do comando | ao carregar |
| Chamada de sistema desconhecida | o número e o `PC` | ao executar |
| `SVC` com outro imediato | instrução desconhecida | ao executar |
| Saída acima de 1 MiB | o limite e o `PC` | ao executar |
| Escrita em segmento só de leitura, ou `PC` fora de um segmento executável | o endereço e o `PC` | ao executar |

Erros do emulador saem com código 1, como hoje, sempre com a mensagem na saída de erro.

## Testes

- Carregador: arquivos montados no próprio teste, um para cada linha da tabela de erros, e um teste que troca bytes ao acaso para garantir que nada entra em pânico.
- Chamadas de sistema e instruções novas: testes de decodificação e execução.
- Os dois programas rodam pelo executável, conferindo a saída e o código. O esperado é confirmado compilando o mesmo C para Linux no container.
- A janela é conferida rodando o programa.

## O que se aprende

No iOS: o formato Mach-O, segmentos e permissões, como um ponteiro é corrigido ao carregar e como um programa pede algo ao sistema. Em Rust: ler um formato binário com segurança usando fatias, `checked_add` e um tipo de erro próprio.

## Decisões

### Do Luis

- No fim, o resultado aparece no terminal e na janela.
- A 2b entra na mesma branch e no mesmo PR da 2a (#3).
- Cada área do projeto fica no seu módulo, sem misturar nem acumular (regra nova no `AGENTS.md`). O carregador e as chamadas de sistema nascem separados, e o plano separa o que hoje estiver junto no caminho deles.

### Do agente

- O carregador é escrito por nós, sem dependência nova.
- Os programas de teste são executáveis iOS de verdade, mas sem `libSystem`: chamam o sistema direto com `SVC`.
- O programa carrega no endereço preferido do arquivo, sem sorteio (ASLR).
- Os limites de 256 MiB de imagem, 1 MiB de saída e 1.000.000 de instruções.
- Os `.macho` gerados ficam em `tests/programs/`, pelo mesmo `build.sh`.

## Perguntas em aberto

Nenhuma.
