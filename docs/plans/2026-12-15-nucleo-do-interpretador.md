# Plano: núcleo do interpretador e primeira janela

Status: aprovado por Luis em 2026-12-15
Spec: docs/specs/2026-12-15-nucleo-do-interpretador.md
Branch: feature/nucleo-do-interpretador

**Objetivo:** executar `MOVZ`, `ADD`, `SUB`, `B` e `RET` no terminal e numa janela GPUI. **Arquitetura:** workspace com a biblioteca e o executável de terminal em `crates/xkairo64` e a janela em `crates/xkairo64-gui`. O decodificador devolve um `enum`, o interpretador o consome, e a `Machine` controla passo, execução e reinício para o terminal e a janela.

## Restrições

- Edição 2024, `resolver = "3"`, `Cargo.lock` commitado.
- `crates/xkairo64` sem dependências. `crates/xkairo64-gui` usa só `xkairo64`, `gpui = "0.3"` e `gpui_platform = "0.3"` (features `font-kit`, `wayland`, `x11`).
- Arquivos do sistema só em `crates/xkairo64/src/host/`. Sem `unsafe`, sem `panic!`, `unwrap` ou `expect` fora de testes.
- `LOAD_ADDRESS = 0x10000`, `RETURN_ADDRESS = 0xFFFF_FFFF_FFFF_FFF0`, `INSTRUCTION_LIMIT = 1_000_000`, `MAX_PROGRAM_SIZE = 16 * 1024 * 1024`.
- Nomes no código em inglês; comentários, mensagens e textos da janela em português.
- Nada da Apple no repositório.
- O disco continua no `C:`. Se sobrar menos de 10 GB, usar `CARGO_TARGET_DIR` no `E:`.

## Pontos de atenção

1. Registrador 31: `SP` na forma imediata, zero nas demais. Testado na Tarefa 3.
2. Operação em `W`: usa os 32 bits de baixo (inclusive em `LSR` e `ASR`) e zera os de cima. Testado na Tarefa 3.
3. Laço sem fim (`B` para si mesmo): para no limite, sem travar a janela. Testado na Tarefa 4.
4. Programa de 16 MiB na janela: a lista só monta as linhas visíveis (`uniform_list`). Conferido na Tarefa 6.
5. A GPUI não compilar no Windows ou a API diferir da esperada: descoberto na Tarefa 1, antes do resto.

### Tarefa 1: workspace e janela vazia

**Arquivos:** criar `Cargo.toml`, `crates/xkairo64/{Cargo.toml,src/lib.rs}`, `crates/xkairo64-gui/{Cargo.toml,src/main.rs}`
**Interfaces:** produz os dois pacotes. A janela usa `gpui_platform::application().run(...)` e `cx.open_window(...)`.
**Aprende:** workspace do Cargo; `Render` e elementos `div` na GPUI.

- [ ] criar o workspace e uma janela de título `xKairo64` que mostra o texto `xKairo64`; fechar a janela encerra o processo
- [ ] `cargo build --workspace`; esperado: compila
- [ ] `cargo run -p xkairo64-gui`; esperado: a janela abre, e o processo termina ao fechá-la
- [ ] commit `nucleo-do-interpretador: workspace e janela vazia`

### Tarefa 2: decodificador e texto das instruções

**Arquivos:** criar `crates/xkairo64/src/decode.rs`; mudar `src/lib.rs` (`pub mod decode`); testar no próprio arquivo
**Interfaces:** produz

```rust
pub enum Width { W, X }
pub enum ShiftKind { Lsl, Lsr, Asr }
pub enum AluOp { Add, Sub }
pub enum Instruction {
    Movz { width: Width, rd: u8, imm16: u16, shift: u8 },
    AddSubImm { op: AluOp, width: Width, rd: u8, rn: u8, imm12: u16, shift12: bool },
    AddSubReg { op: AluOp, width: Width, rd: u8, rn: u8, rm: u8, shift: ShiftKind, amount: u8 },
    B { offset: i64 },
    Ret { rn: u8 },
}
pub fn decode(word: u32) -> Option<Instruction>;
impl std::fmt::Display for Instruction;
```

**Aprende:** `enum` com dados, máscaras de bits, o formato do A64 (manual da ARM, DDI 0487, C6).

- [ ] teste `decodes_known_words`, com o texto do `Display` de cada uma:

| Palavra | Texto |
| --- | --- |
| `0xD2800040` | `MOVZ X0, #2` |
| `0xD2800061` | `MOVZ X1, #3` |
| `0x52800020` | `MOVZ W0, #1` |
| `0xD2A00020` | `MOVZ X0, #1, LSL #16` |
| `0x8B010000` | `ADD X0, X0, X1` |
| `0xCB020020` | `SUB X0, X1, X2` |
| `0x4B431041` | `SUB W1, W2, W3, LSR #4` |
| `0x91000420` | `ADD X0, X1, #1` |
| `0x91400420` | `ADD X0, X1, #1, LSL #12` |
| `0xD10043FF` | `SUB SP, SP, #16` |
| `0x14000002` | `B +8` |
| `0x17FFFFFF` | `B -4` |
| `0xD65F03C0` | `RET` |
| `0xD65F00A0` | `RET X5` |

- [ ] teste `rejects_reserved_and_unknown`: `None` para `0x00000000`, `0x52C00000` (`MOVZ W` com deslocamento 32), `0x8BC00000` (deslocamento tipo 3), `0x0B008000` (`W` deslocado em 32) e `0xAB010000` (`ADDS`)
- [ ] no `Display`, só `LSL #0` é omitido (`LSR #0` e `ASR #0` aparecem); teste `decodes_edge_forms`: `0xD2C00020` `MOVZ X0, #1, LSL #32`, `0xD2E00020` `MOVZ X0, #1, LSL #48`, `0x113FFC3F` `ADD WSP, W1, #4095`, `0x8B02FC20` `ADD X0, X1, X2, LSL #63`, `0x0B027C20` `ADD W0, W1, W2, LSL #31`, `0x8B420020` `ADD X0, X1, X2, LSR #0`, `0x16000000` `B -134217728`, `0xD65F03E0` `RET XZR`
- [ ] no teste de rejeição, também: `0x94000000` (`BL`), `0x8B210000` (`ADD` estendido), `0xF1000000` (`SUBS`), `0xF2800000` (`MOVK`), `0x92800000` (`MOVN`), `0xD61F0000` (`BR`)
- [ ] `cargo test -p xkairo64 decode`; esperado: falha porque `decode` não existe
- [ ] implementar
- [ ] `cargo test -p xkairo64 decode`; esperado: passa
- [ ] commit `nucleo-do-interpretador: decodificador`

### Tarefa 3: registradores e interpretador

**Arquivos:** criar `crates/xkairo64/src/cpu.rs`, `crates/xkairo64/src/interp.rs`; mudar `src/lib.rs`; testar nos próprios arquivos
**Interfaces:** usa `Instruction`, `Width`; produz

```rust
pub struct Cpu { /* x: [u64; 31] */ pub sp: u64, pub pc: u64 }
impl Cpu {
    pub fn new(pc: u64) -> Self;                 // tudo zero, X30 = RETURN_ADDRESS
    pub fn x(&self, index: u8) -> u64;           // 31 lê zero
    pub fn set_x(&mut self, index: u8, width: Width, value: u64); // 31 descarta; W zera o topo
    pub fn x_or_sp(&self, index: u8) -> u64;
    pub fn set_x_or_sp(&mut self, index: u8, width: Width, value: u64);
}
pub enum Outcome { Continue, Return }
pub fn execute(cpu: &mut Cpu, instruction: Instruction) -> Outcome; // também atualiza o PC
```

`RETURN_ADDRESS` é declarado em `cpu.rs`. `Outcome::Return` só quando um `RET` salta para ele; a aritmética é `wrapping`.

**Aprende:** `struct`, `impl`, `match`, aritmética sem estouro.

- [ ] testes:
  - `movz_replaces_register`: `X0 = u64::MAX`, `MOVZ X0, #1, LSL #16` dá `0x10000`
  - `add_w_zeroes_upper`: `X1 = 0xFFFF_FFFF`, `X2 = 1`, `ADD W0, W1, W2` dá `0`
  - `sub_wraps`: `0 - 1` em `X` dá `u64::MAX`
  - `asr_w_keeps_sign`: `W2 = 0x8000_0000`, `ADD W0, WZR, W2, ASR #4` dá `0x0000_0000_F800_0000`
  - `lsr_w_ignores_upper`: `X2 = 0xFFFF_FFFF_0000_0010`, `ADD W0, WZR, W2, LSR #4` dá `1`
  - `register_31_is_sp_or_zero`: `SUB SP, SP, #16` com `SP = 0` dá `SP = 0xFFFF_FFFF_FFFF_FFF0`; `ADD X0, XZR, XZR` com `SP = 7` dá `0`
  - `branch_and_ret`: `B -4` em `PC = 0x10004` dá `0x10000`; `RET` para `RETURN_ADDRESS` devolve `Return`; `RET X5` com `X5 = 0x10008` devolve `Continue` com `PC = 0x10008`
- [ ] `cargo test -p xkairo64`; esperado: falha porque `Cpu` e `execute` não existem
- [ ] implementar
- [ ] `cargo test -p xkairo64`; esperado: passa
- [ ] commit `nucleo-do-interpretador: registradores e interpretador`

### Tarefa 4: memória e máquina

**Arquivos:** criar `crates/xkairo64/src/{memory.rs,machine.rs,error.rs}`; mudar `src/lib.rs`; testar em `machine.rs`
**Interfaces:** usa `decode`, `Cpu`, `execute`; produz

```rust
pub enum EmuError {
    UnknownInstruction { address: u64, bytes: [u8; 4] },
    PcOutOfBounds { address: u64 },
    MisalignedPc { address: u64 },
    InstructionLimit { limit: u64, pc: u64 },
}
impl Memory { pub fn new(base: u64, bytes: Vec<u8>) -> Self; pub fn fetch(&self, address: u64) -> Result<[u8; 4], EmuError>; }
pub enum Status { Ready, Finished, Failed(EmuError) }
pub struct ListingLine { pub address: u64, pub bytes: [u8; 4], pub text: String } // "???" se desconhecida
impl Machine {
    pub fn new(program: Vec<u8>) -> Self;
    pub fn step(&mut self) -> &Status;  // não faz nada fora de Ready
    pub fn run(&mut self) -> &Status;
    pub fn reset(&mut self);
    pub fn cpu(&self) -> &Cpu;
    pub fn status(&self) -> &Status;
    pub fn instruction_count(&self) -> usize;
    pub fn line(&self, index: usize) -> Option<ListingLine>;
}
```

`instruction_count` é o número de instruções do programa (`len / 4`). `fetch` confere primeiro o alinhamento, depois os limites, com `checked_sub` e `checked_add`. O erro de limite aparece ao tentar a instrução de número 1.000.001.

Mensagens (`Display` de `EmuError`, endereços com 16 dígitos):
`instrução desconhecida em 0x…: bytes 00 00 00 00`, `PC fora do programa: 0x…`, `PC desalinhado: 0x…`, `limite de 1000000 instruções atingido em 0x…`.

**Aprende:** `Result`, `?`, empréstimo (`&self` e `&mut self`).

- [ ] testes:
  - `runs_sum`: as quatro palavras de `soma.bin` terminam em `Finished` com `X0 = 5`
  - `step_advances_one`: depois de um `step`, `X0 = 2`, `PC = 0x10004`, `Ready`
  - `reset_restores`: depois de `run` e `reset`, `X0 = 0`, `PC = 0x10000`, `Ready`
  - `unknown_instruction`: programa `00 00 00 00` dá `UnknownInstruction` em `0x10000`
  - `falls_off_end`: só `MOVZ X0, #2` dá `PcOutOfBounds` em `0x10004`
  - `misaligned_ret`: `MOVZ X5, #1` e `RET X5` dão `MisalignedPc` em `1`
  - `infinite_loop_stops`: `0x14000000` dá `InstructionLimit` em `0x10000`
  - `ret_below_base`: `0xD65F00A0` (`RET X5`, com `X5 = 0`) dá `PcOutOfBounds` em `0`
  - `ret_near_top`: `0xD2800081`, `0xCB0103E5`, `0xD65F00A0` dão `PcOutOfBounds` em `0xFFFF_FFFF_FFFF_FFFC`
  - `limit_is_exact`: com `0x14000000`, depois de 1.000.000 de `step` ainda está `Ready`; o seguinte falha; `reset` volta a `Ready` e o próximo `step` continua `Ready`
  - `step_after_end_is_noop`
  - `listing_shows_unknown`: texto `???`; índice fora do programa dá `None`
- [ ] `cargo test -p xkairo64 machine`; esperado: falha porque `Machine` não existe
- [ ] implementar
- [ ] `cargo test -p xkairo64`; esperado: passa
- [ ] commit `nucleo-do-interpretador: memória e máquina`

### Tarefa 5: arquivo, terminal e programa de teste

**Arquivos:** criar `crates/xkairo64/src/host/{mod.rs,file.rs}`, `crates/xkairo64/src/main.rs`, `tests/programs/{soma.s,soma.bin,build.sh}`; mudar `src/lib.rs` (`pub mod host`); testar em `file.rs` e `crates/xkairo64/tests/cli.rs`
**Interfaces:** usa `Machine`; produz

```rust
pub enum LoadError {
    Read { path: PathBuf, reason: String },
    Empty { path: PathBuf },
    TooLarge { path: PathBuf },
    BadSize { path: PathBuf, size: usize },
}
pub fn load_program(path: &Path) -> Result<Vec<u8>, LoadError>;
```

`load_program` lê no máximo `MAX_PROGRAM_SIZE + 1` bytes, sem confiar no tamanho informado pelo sistema.
Mensagens: `não foi possível ler <caminho>: <motivo>`, `<caminho>: arquivo vazio`, `<caminho>: maior que 16777216 bytes`, `<caminho>: <n> bytes, não é múltiplo de 4`, `uso: xkairo64 <arquivo>`.
Saída: `X0  = 0x0000000000000005` (nome alinhado em 3 colunas), `X0` a `X30`, `SP`, `PC`; só em caso de sucesso. Códigos: 0, 1 e 2, como na spec.

**Aprende:** módulos, leitura de arquivo, `ExitCode`, testes de integração.

- [ ] testes em `file.rs`: vazio, 3 bytes, exatamente `MAX_PROGRAM_SIZE` (aceito), `MAX_PROGRAM_SIZE + 4` bytes, caminho inexistente, arquivo válido
- [ ] testes em `cli.rs`: `soma.bin` sai 0 com 33 linhas e `X0  = 0x0000000000000005`; sem argumento e com dois saem 2; arquivo com `00 00 00 00` sai 1, com o endereço na saída de erro e nada na saída padrão; caminho inexistente e arquivo de 3 bytes saem 1, com o caminho na saída de erro. Cada execução do binário tem limite de 10 s
- [ ] `cargo test -p xkairo64`; esperado: falha porque `load_program` e o executável não existem
- [ ] implementar; escrever `soma.s`, `soma.bin` e `build.sh`, que gera o binário em container
- [ ] rodar `build.sh` (container Docker descartável com `aarch64-linux-gnu-as` e `objcopy -O binary`); esperado: `soma.bin` idêntico
- [ ] `cargo test -p xkairo64`; esperado: passa
- [ ] commit `nucleo-do-interpretador: terminal e programa soma`

### Tarefa 6: janela de depuração

**Arquivos:** mudar `crates/xkairo64-gui/src/main.rs`; criar `crates/xkairo64-gui/src/debugger.rs`
**Interfaces:** usa `Machine`, `Status`, `ListingLine`, `load_program`; produz `struct Debugger` (a `Machine` e o `UniformListScrollHandle`) com `Render`
**Aprende:** estado de uma view, eventos de clique, `cx.notify()`, listas virtuais.

A lógica já está testada nas Tarefas 4 e 5; aqui a prova é rodar o programa.

- [ ] argumentos e erros de carga como no terminal (saída de erro, código 2 ou 1, sem abrir janela); o uso é `uso: xkairo64-gui <arquivo>`
- [ ] lista do programa com `uniform_list`, linha do `PC` destacada e rolada para a tela; registradores; botões **Passo**, **Executar**, **Reiniciar**; linha de estado `pronto`, `terminado` ou a mensagem do erro
- [ ] `cargo run -p xkairo64-gui -- tests/programs/soma.bin`; esperado: 3 cliques em **Passo** mostram `X0 = 5`; o 4º mostra `terminado`; **Reiniciar** volta a zero; **Executar** chega a `terminado`
- [ ] com um arquivo `00 00 00 00`, **Passo** mostra `instrução desconhecida` na linha de estado; depois só **Reiniciar** age
- [ ] sem argumento sai 2 e com caminho inexistente sai 1, sem abrir janela
- [ ] repetir com um arquivo de 16 MiB gerado fora do repositório; esperado: a janela abre e rola sem travar
- [ ] capturar a tela da janela e passar ao Luis o roteiro acima para conferir
- [ ] commit `nucleo-do-interpretador: janela de depuração`

### Tarefa 7: checks, documentação e PR

**Arquivos:** criar `README.md`
**Interfaces:** nenhuma
**Aprende:** o que cada check confere.

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; esperado: os três passam, com a contagem de testes informada
- [ ] `README.md`: o que é o projeto, os dois comandos de execução e os pré-requisitos no Windows (MSVC Build Tools e Windows SDK)
- [ ] commit `nucleo-do-interpretador: documentação`
- [ ] `kairo-review` e depois `kairo-pr`
