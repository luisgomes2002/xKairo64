# Plano: carregador de Mach-O, `write` e `exit`

Status: aprovado por Luis em 2026-12-16
Spec: docs/specs/2026-12-16-macho-e-chamadas.md
Branch: feature/memoria-e-desvios

**Objetivo:** rodar dois executáveis iOS ARM64 nossos, no terminal e na janela. **Arquitetura:** primeiro o código atual é dividido por área; depois o carregador (`loader/`) passa a produzir uma `Image` (segmentos, entrada, pilha) que a memória e a `Machine` consomem. O interpretador só avisa que houve um `SVC`; quem atende é o módulo `syscall/`.

## Módulos no fim

```
crates/xkairo64/src/
  cpu.rs  error.rs  lib.rs  main.rs  report.rs
  decode/    mod.rs types.rs cond.rs data.rs branch.rs memory.rs system.rs bitmask.rs
             display/{mod,data,memory,branch}.rs   tests/{mod,data,branch,memory,system}.rs
  interp/    mod.rs alu.rs memory.rs   tests/{mod,alu,branch,memory,system}.rs
  memory/    mod.rs region.rs tests.rs
  loader/    mod.rs image.rs raw.rs
             macho/{mod,reader,header,commands,segments,fixups,error}.rs   macho/tests/
  syscall/   mod.rs write.rs output.rs tests.rs
  machine/   mod.rs listing.rs tests.rs
  host/      mod.rs file.rs console.rs
crates/xkairo64-gui/src/
  main.rs    debugger/{mod,toolbar,program,registers,output,theme}.rs
```

## Restrições

- `crates/xkairo64` continua sem dependências; sem `unsafe`; sem `panic!`, `unwrap` ou `expect` fora de testes. Só o que está em `host/` fala com o sistema.
- Imagem Mach-O entre `IMAGE_BASE = 0x1_0000_0000` e `IMAGE_END = 0x1_1000_0000`. Pilhas de 1 MiB: Mach-O termina em `0x1_7000_0000`, `.bin` em `0x8000_0000`. `.bin` carrega em `0x10000`.
- Arquivo até 16 MiB; `OUTPUT_LIMIT = 1024 * 1024`; `INSTRUCTION_LIMIT = 1_000_000`. Múltiplo de 4 só é exigido do `.bin`.
- Mensagens do programa em inglês; comentários e documentos em português. Nada da Apple no repositório.
- Palavras de teste saem do `aarch64-linux-gnu-as` em container, com o assembly anotado. Imediatos em decimal no `Display` (`SVC #128`).

## Pontos de atenção

1. Campo do cabeçalho apontando para fora, soma que estoura `u64`, `cmdsize` zero: erro, nunca pânico nem laço. Testado nas Tarefas 5 e 6.
2. Cadeia de *fixups* que sai da página ou do segmento, ou com *bind*: erro. Testado na Tarefa 6.
3. `write` com `len` enorme: o limite é conferido antes de alocar; buffer inválido dá `EFAULT` sem escrever nada. Testado na Tarefa 4.
4. Segmentos sobrepostos ou fora da faixa: recusados antes de alocar memória. Testado na Tarefa 5.
5. **Reset** devolve os dados globais ao valor inicial e apaga a saída. Testado nas Tarefas 4 e 7.

### Tarefa 1: dividir o que existe por área

**Arquivos:** mudar `decode/`, `interp/`, `machine.rs` → `machine/`, `memory.rs` → `memory/`, `xkairo64-gui/src/debugger.rs` → `debugger/`, conforme o mapa acima (só o que já existe hoje)
**Interfaces:** os caminhos públicos não mudam (`xkairo64::machine::Machine`, `xkairo64::decode::Instruction` etc.), via `pub use`
**Aprende:** módulos, visibilidade (`pub(super)`, `pub(crate)`) e reexportação.

- [ ] `cargo test`; anotar a contagem (73 no PR #3)
- [ ] mover sem mudar comportamento
- [ ] `cargo test` e `cargo clippy --all-targets -- -D warnings`; esperado: a mesma contagem, sem avisos
- [ ] commit `macho-e-chamadas: código dividido por área`

### Tarefa 2: memória por regiões e `Image`

**Arquivos:** criar `memory/region.rs`, `loader/{mod,image,raw}.rs`; mudar `lib.rs`, `memory/mod.rs`, `machine/`, `interp/tests/`, `host/file.rs`, `main.rs`, `xkairo64-gui/src/{main.rs,debugger/mod.rs,debugger/program.rs}`
**Interfaces:** produz

```rust
pub enum ImageKind { Raw, MachO }
pub struct Segment { pub address: u64, pub size: u64, pub data: Vec<u8>, pub write: bool, pub execute: bool }
pub struct Image { pub kind: ImageKind, pub segments: Vec<Segment>, pub entry: u64, pub stack_top: u64, pub code: Range<u64> }
Memory::new(image: &Image) -> Memory          // o que passa de data.len() até size é zero
Machine::new(image: Image) -> Machine         // Reset refaz a memória a partir da Image
Machine::code_start(&self) -> u64
Machine::kind(&self) -> ImageKind
loader::load(bytes: Vec<u8>) -> Result<Image, FormatError>
loader::load_file(path: &Path) -> Result<Image, LoadError>
host::file::read_program(path: &Path) -> Result<Vec<u8>, FileError>   // Read, Empty, TooLarge
```

`BadSize` passa de `host/file.rs` para `FormatError`. Magics que `loader::load` nunca trata como `.bin`, porque dão erro próprio: `FEEDFACE` (32 bits), os dois invertidos e os universais `CA FE BA BE`/`BF`.
**Aprende:** dono dos dados (`Vec` que muda de mãos), `Range`, busca em lista de regiões.

- [ ] testes em `memory/tests.rs`: `zero_fill` (segmento com `data = [1, 2]`, `size = 8` lê `1 2 0 0 0 0 0 0`); `write_respects_permission` (só leitura dá `ReadOnly`); `fetch_needs_execute` (segmento de dados e pilha dão `PcOutOfBounds`); `access_across_segments_fails`; em `machine/tests.rs`, `reset_restores_data` (grava num segmento gravável, **Reset**, o valor inicial volta)
- [ ] `cargo test memory`; esperado: não compila, `Image` não existe
- [ ] implementar; `cargo test`; esperado: passa, inclusive os testes de `.bin` sem mudar a saída
- [ ] commit `macho-e-chamadas: memória por regiões`

### Tarefa 3: `SVC`, `BRK` e `LDR` de literal

**Arquivos:** criar `decode/system.rs`, `decode/tests/system.rs`, `interp/tests/system.rs`; mudar `decode/`, `interp/`, `machine/`, `error.rs`
**Interfaces:** produz

```rust
Instruction::Svc                                  // só o imediato 0x80; outro é desconhecido
Instruction::Brk { imm: u16 }
Instruction::LoadLiteral { access: Access, size: u8, rt: u8, offset: i64 }
Outcome::Syscall
EmuError::Breakpoint { pc: u64 }
EmuError::UnknownSyscall { number: u64, pc: u64 }
```

Até a Tarefa 4, a `Machine` responde a todo `SVC` com `UnknownSyscall` (número em `X16`).

**Aprende:** exceções em A64; endereço relativo ao `PC`.

- [ ] testes de decodificação: `svc #0x80` (`0xD4001001`), `brk #1` (`0xD4200020`), `ldr x1, .+0x3fe8` (`0x5801FF41`), `ldr w0, .-4`, `ldrsw x2, .+8`; rejeitados: `svc #0` e `PRFM` de literal
- [ ] testes de execução: literal de 4 bytes com o bit 31 ligado, em `LDR W` (topo zero) e `LDRSW` (topo com o sinal); literal fora da memória dá `MemoryAccess`; `BRK` dá `Breakpoint`; `SVC` devolve `Outcome::Syscall` com o `PC` adiante
- [ ] `cargo test`; esperado: não compila, faltam as variantes
- [ ] implementar; `cargo test`; esperado: passa
- [ ] commit `macho-e-chamadas: svc, brk e ldr de literal`

### Tarefa 4: chamadas de sistema

**Arquivos:** criar `syscall/{mod,write,output,tests}.rs`; mudar `lib.rs`, `machine/`, `error.rs`, `main.rs`, `xkairo64-gui/src/debugger/toolbar.rs`
**Interfaces:** usa `Outcome::Syscall`; produz

```rust
pub enum Stream { Out, Err }
pub struct Chunk { pub stream: Stream, pub bytes: Vec<u8> }   // vizinhos do mesmo fluxo se juntam
pub struct Output;  Output::chunks(&self) -> &[Chunk];  pub const OUTPUT_LIMIT: usize
pub enum Effect { Continue, Exit(u8) }
syscall::dispatch(cpu: &mut Cpu, memory: &Memory, output: &mut Output, pc: u64) -> Result<Effect, EmuError>
Status::Finished { code: u8 }        // no lugar de Status::Finished
Machine::output(&self) -> &Output
EmuError::OutputLimit { limit: usize, pc: u64 }
```

Ordem do `write`: `fd` (senão `EBADF = 9`), `len` 0 devolve 0, limite, leitura do buffer (senão `EFAULT = 14`). Sucesso: `C = false`, `X0 = len`. Erro: `C = true`, `X0 = errno`. As outras flags não mudam. Retorno do `main`: `code` é `W0 & 0xFF` em Mach-O; `RET` final em `.bin` dá 0. `exit(n)` dá `n` nos dois; o `.bin` continua listando os registradores ao terminar, e o processo sai com `code`.
**Aprende:** a ABI de chamadas do Darwin; `match` sobre número não confiável.

- [ ] testes: `write_copies_bytes` (`fd` 1 e 2, na ordem); `bad_fd` (99 → `C`, `X0 = 9`); `bad_buffer` (endereço 8 → `X0 = 14`, saída vazia); `huge_len` (`u64::MAX` → `OutputLimit`); `output_limit` (1 MiB passa, 1 byte a mais falha); `exit_keeps_low_byte` (`0x107` → 7); `unknown_syscall` (999, com o `PC` do `SVC`); `reset_clears_output`
- [ ] `cargo test syscall`; esperado: não compila
- [ ] implementar; `cargo test`; esperado: passa
- [ ] commit `macho-e-chamadas: write e exit`

### Tarefa 5: ler o Mach-O (cabeçalho e segmentos)

**Arquivos:** criar `loader/macho/{mod,reader,header,commands,segments,error}.rs` e `macho/tests/{mod,builder}.rs`; mudar `loader/mod.rs`
**Interfaces:** produz `macho::parse(bytes: &[u8]) -> Result<Image, MachoError>`; `loader::load` o escolhe pelo magic. `reader.rs` é o único lugar que indexa o arquivo: `u32_at`, `u64_at`, `slice`, todos devolvendo `Result`.

Valores: magic `0xFEEDFACF`; `cputype 0x0100000C`; `cpusubtype & 0x00FF_FFFF` 0 ou 1 (2 é `arm64e`); `filetype 2`. Universal (`CA FE BA BE` / `BF`) e Mach-O de 32 bits têm erro próprio.

| Comando | Tratamento |
| --- | --- |
| `0x19` segmento | carrega; `initprot` 1/2/4 = ler/escrever/executar; `initprot 0` não mapeia |
| `0x80000028` `LC_MAIN` | entrada = base da imagem + `entryoff`. A base é o endereço do segmento com `fileoff 0` **e** `filesize > 0` (o `__PAGEZERO` também tem `fileoff 0`) |
| `0x80000034` *chained fixups* | guardado para a Tarefa 6 |
| `0xC`, `0x20`, `0x80000018`, `0x8000001F`, `0x80000023` | erro: biblioteca dinâmica |
| `0x2C` cifra | erro se `cryptid != 0` |
| `0x22`, `0x80000022` | erro: formato antigo de *fixups* |
| `0x80000033`, `0x8000001C` e os sem o bit `LC_REQ_DYLD` | ignorados |
| outro com o bit `0x80000000` | erro com o número |

Segmento: `filesize <= vmsize`, trecho do arquivo dentro do arquivo, endereços na faixa sem estouro, sem sobreposição. `cmdsize` de pelo menos 8, múltiplo de 8, dentro de `sizeofcmds`. Segmento com `initprot 0` (o `__PAGEZERO`) fica fora da checagem de faixa. `code` é a seção `__text`; sem ela, o segmento da entrada. `nsects * 80 + 72` precisa caber em `cmdsize`, e `__text` precisa estar dentro do segmento.
**Aprende:** ler binário com `checked_add` e fatias; tipo de erro próprio; `?` e `From`.

- [ ] `builder.rs` monta um Mach-O mínimo válido (`__PAGEZERO`, `__TEXT` com `RET`, `LC_MAIN`)
- [ ] testes: o válido carrega com entrada e `code` certos; um teste por linha de erro da tabela da spec e dos valores acima, mais `nsects` grande demais e `__text` fora do segmento
- [ ] `cargo test macho`; esperado: falha porque `parse` não existe
- [ ] implementar; `cargo test`; esperado: passa
- [ ] commit `macho-e-chamadas: leitura do Mach-O`

### Tarefa 6: corrigir os ponteiros (*chained fixups*)

**Arquivos:** criar `loader/macho/fixups.rs`, `macho/tests/fixups.rs`; mudar `macho/{mod,segments}.rs`
**Interfaces:** produz `fixups::apply(segments: &mut [Segment], commands: &[u64], data: &[u8], image_base: u64) -> Result<(), MachoError>`. `data` é o trecho `dataoff`/`datasize` do comando; `commands` traz o endereço de cada `LC_SEGMENT_64` na ordem do arquivo, inclusive o `__PAGEZERO`

Formato: cabeçalho (`starts_offset` no byte 4); em `starts_offset`, `seg_count` e um deslocamento por segmento, contado a partir de `starts_offset` (0 = nada); por segmento `page_size` (u16 no 4), `pointer_format` (u16 no 6), `segment_offset` (u64 no 8), `page_count` (u16 no 20) e `page_start[]` no 22 (`0xFFFF` = nada; bit `0x8000` = erro). O ponteiro fica em `base + segment_offset + página * page_size + page_start`, e o segmento é achado por esse endereço. `seg_count` não passa de `commands.len()`, e `segment_offset` precisa ser `commands[i] - base` (assim nenhuma cadeia é corrigida duas vezes). Ponteiro de 8 bytes: `target` bits 0–35, `high8` 36–43, `next` 51–62 (passos de 4 bytes; 0 encerra), `bind` 63. Formato 2: `target` é endereço; formato 6: é somado à base da imagem. Valor final `target | high8 << 56`. Segmento com a flag `SG_READ_ONLY (0x10)` fica só leitura depois da correção.
**Aprende:** lista encadeada dentro dos dados; campos de bits.

- [ ] testes: dois ponteiros na mesma cadeia nos formatos 2 e 6; `high8`; `bind` dá erro; `next` que sai da página ou do segmento dá erro; outro formato dá erro; `seg_count` grande demais e `segment_offset` de outro segmento dão erro; `__DATA_CONST` termina só leitura
- [ ] `random_bytes_never_panic`: 20.000 variações do arquivo válido, trocando bytes com um gerador de semente fixa; `parse` sempre retorna
- [ ] `cargo test macho`; esperado: falha; implementar; passa
- [ ] commit `macho-e-chamadas: correção dos ponteiros`

### Tarefa 7: programas de teste e terminal

**Arquivos:** criar `tests/programs/ios/{ios.h,hello.c,globals.c}`, `tests/programs/{hello,globals}{,-O0}.macho`, `host/console.rs`, `report.rs`; mudar `build.sh`, `.gitattributes` (`*.macho binary`), `main.rs`, `tests/cli.rs`
**Interfaces:** usa `Machine::output`, `Status::Finished`; produz `console::write_output(output: &Output) -> io::Result<()>`, `console::write_text(text: &str) -> io::Result<()>`, `report::registers(cpu: &Cpu) -> String` (só formata; quem escreve é o `host/`)
**Aprende:** como o compilador e o *linker* montam um executável iOS.

Compilação: `clang --target=arm64-apple-ios17.0 -ffreestanding -fno-builtin -mgeneral-regs-only -fno-stack-protector` e `ld64.lld -arch arm64 -platform_version ios 17.0 17.0 -e _main`; `-O1` no `<nome>.macho` e `-O0` no `<nome>-O0.macho`. O LLD 19 já gera *chained fixups* nesse alvo (conferido com `llvm-objdump`).

Quando o emulador falha depois de o programa ter escrito, o terminal mostra primeiro a saída acumulada, depois o erro na saída de erro, e sai 1.

Para o valor de referência, `ios.h` tem um ramo `#ifdef __linux__` com `write` e `_exit` da libc (devolvendo `-errno`), e os `.c` são compilados com `gcc -O1`.

`globals.c`: `passed` global começa em 4; soma 1 se um vetor global zerado começa em zero, 1 se `write(99, …)` dá `-9`, 1 se `write(1, (void *)8, 4)` dá `-14`; chama `exit(passed)`. Imprime `constant table\n` (tabela constante) e `writable table\n` (tabela gravável) na saída, e `to stderr\n` (ponteiro global não `static`) na saída de erro.

- [ ] compilar os mesmos `.c` para Linux no container; esperado: `hello, iOS` com código 0; as três linhas com código 7
- [ ] testes em `cli.rs`: os quatro `.macho` conferem saída, saída de erro e código, sem lista de registradores; um `.macho` truncado sai 1 com o caminho na mensagem
- [ ] `cargo test --test cli`; esperado: falha; implementar; passa. Instrução desconhecida aqui é lacuna: acrescentar com teste e anotar
- [ ] commit `macho-e-chamadas: programas iOS no terminal`

### Tarefa 8: saída na janela

**Arquivos:** criar `debugger/output.rs`; mudar `debugger/{mod,toolbar,program}.rs`, `xkairo64-gui/src/main.rs`
**Interfaces:** usa `Machine::{output, code_start, status}`
**Aprende:** compor painéis na GPUI.

- [ ] painel **Output** abaixo do programa, com as últimas 200 linhas; saída de erro em outra cor
- [ ] linha de estado `finished (exit code N)` em Mach-O; `.bin` segue `finished`
- [ ] a lista começa em `code_start` e rola até o `PC` ao abrir e no **Reset**
- [ ] `cargo run -p xkairo64-gui -- tests/programs/globals.macho`: **Run** mostra as três linhas e o código 7; **Reset** limpa e **Run** repete igual. Capturar a tela
- [ ] commit `macho-e-chamadas: saída na janela`

### Tarefa 9: checks, documentação e PR

**Arquivos:** mudar `README.md`
**Interfaces:** nenhuma
**Aprende:** o que a revisão procura.

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; esperado: passam, com a contagem informada
- [ ] `README.md` (somente em inglês): Mach-O, chamadas, regiões, programas e módulos
- [ ] commit `macho-e-chamadas: documentação`
- [ ] `kairo-review` (inclui segurança); push e atualizar título e texto do PR #3 (`kairo-pr`)
