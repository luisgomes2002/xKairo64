# Plano: memória, funções e desvios

Status: aprovado por Luis em 2026-12-15
Spec: docs/specs/2026-12-15-memoria-e-desvios.md
Branch: feature/memoria-e-desvios

**Objetivo:** rodar três programas em C compilados com `clang` para ARM64. **Arquitetura:** o `enum Instruction` cresce por famílias, com o decodificador e o interpretador divididos em módulos por família. A memória passa a ter duas regiões (programa, só leitura; pilha) e o interpretador passa a recebê-la.

## Restrições

- `crates/xkairo64` continua sem dependências; sem `unsafe`; sem `panic!`, `unwrap` ou `expect` fora de testes.
- `LOAD_ADDRESS = 0x10000`, `STACK_TOP = 0x8000_0000`, `STACK_SIZE = 1 MiB`, `INSTRUCTION_LIMIT = 1_000_000`.
- Mensagens do programa em inglês; comentários e documentos em português.
- Toda palavra de teste é gerada pelo `aarch64-linux-gnu-as` em container e anotada no teste com o assembly. Nunca calculada de cabeça. Palavra reservada, que o montador não gera, sai de uma montada ligando o bit reservado, com comentário dizendo qual.
- O `Display` de cada instrução é o assembly em maiúsculas, como escrito nas tabelas de teste; deslocamentos relativos ao `PC` com sinal (`B.EQ +8`). Apelidos (`CMP`, `MUL`, `LSL`, `CSET`) aparecem pela instrução de base (`SUBS XZR, …`, `MADD …, XZR`, `UBFM …`, `CSINC …`).
- Imediatos em decimal (`MOVK X0, #48879, LSL #16`), menos os de máscara lógica, em hexadecimal (`AND X0, X1, #0xff`).
- A forma estendida mostra sempre a extensão, e o deslocamento só se não for zero (`ADD SP, SP, X1, UXTX`).
- `TBZ`/`TBNZ` usam `W` para bit abaixo de 32 e `X` daí em diante. `ADR`/`ADRP`: `ADR X0, +16`.
- Memória: `LDR X0, [X1]` (deslocamento zero omitido), `LDUR X0, [X1, #-8]`, `STR X0, [SP, #-16]!`, `LDR X0, [X1], #8`, `LDR X0, [X1, X2, LSL #3]`, `STR W0, [X1, W2, SXTW #2]`, `LDRSB W0, [X1]`, `LDP X29, X30, [SP], #32`.
- Codificação reservada ou de resultado imprevisível é instrução desconhecida.
- Cada família nova sai da lista de rejeitadas do teste atual `rejects_reserved_and_unknown`.

## Pontos de atenção

1. O registrador 31 muda com a forma: destino é `SP` em `ADD`/`SUB` imediato e estendido e em `AND`/`ORR`/`EOR` com imediato; é `XZR` em `ADDS`, `SUBS`, `ANDS` e nas formas com registrador deslocado. Como fonte (`rn`): `SP` em `ADD`/`SUB` imediato e estendido, inclusive com flags; `XZR` na lógica e nas formas deslocadas. `rm = 31` é sempre `XZR`. Testado nas Tarefas 2 e 3.
2. `C` e `V` em `W` e em `X`, na soma e na subtração. Testado na Tarefa 2.
3. Endereço do programa emulado perto de `u64::MAX`, ou acesso que cruza o fim de uma região: erro, nunca pânico. Testado na Tarefa 6.
4. A base só é atualizada se o acesso deu certo. Testado na Tarefa 6.
5. Imediatos de máscara (`AND X0, X1, #0xff`) e campos de bits (`SBFM`, `UBFM`) nos extremos. Testado na Tarefa 3.

### Tarefa 1: dividir o decodificador e o interpretador

**Arquivos:** criar `src/decode/{mod.rs,data.rs,branch.rs,display.rs}`, `src/interp/{mod.rs,alu.rs}`; apagar `src/decode.rs`, `src/interp.rs`
**Interfaces:** produz

```rust
pub enum AluOp { Add, Sub }
pub enum ShiftKind { Lsl, Lsr, Asr, Ror }
pub enum Extend { Uxtb, Uxth, Uxtw, Uxtx, Sxtb, Sxth, Sxtw, Sxtx }
pub enum Operand { Imm(u64), Shifted { rm: u8, shift: ShiftKind, amount: u8 }, Extended { rm: u8, extend: Extend, amount: u8 } }
pub enum MoveKind { Movz, Movn, Movk }
// em Instruction, no lugar de Movz, AddSubImm e AddSubReg:
MoveWide { kind: MoveKind, width: Width, rd: u8, imm16: u16, shift: u8 }
AddSub { op: AluOp, set_flags: bool, width: Width, rd: u8, rn: u8, operand: Operand }
```

`Operand::Imm` guarda o valor já deslocado; em `AddSub`, o `Display` mostra `#1, LSL #12` quando o valor não cabe em 12 bits.
**Aprende:** módulos em pastas; refatorar apoiado nos testes.

- [ ] mover o código sem mudar o comportamento; os testes de `decode` e `interp` acompanham
- [ ] `cargo test`; esperado: os mesmos 36 passam, com os mesmos textos de `Display`
- [ ] commit `memoria-e-desvios: decodificador e interpretador em módulos`

### Tarefa 2: flags e desvios condicionais

**Arquivos:** mudar `cpu.rs`, `decode/{data.rs,branch.rs,display.rs}`, `interp/{mod.rs,alu.rs}`
**Interfaces:** produz

```rust
pub struct Flags { pub n: bool, pub z: bool, pub c: bool, pub v: bool } // campo `flags` em Cpu
pub enum Cond { Eq, Ne, Cs, Cc, Mi, Pl, Vs, Vc, Hi, Ls, Ge, Lt, Gt, Le, Al, Nv }
pub enum SelectKind { Csel, Csinc, Csinv, Csneg }
BCond { cond: Cond, offset: i64 }
Cbz { nonzero: bool, width: Width, rt: u8, offset: i64 }
Tbz { nonzero: bool, rt: u8, bit: u8, offset: i64 }
CondSelect { kind: SelectKind, width: Width, rd: u8, rn: u8, rm: u8, cond: Cond }
```

`Al` e `Nv` são sempre verdadeiras. A forma estendida com deslocamento acima de 4 é reservada.
**Aprende:** flags `NZCV`; soma com vai-um em `u128`; condições.

- [ ] testes de decodificação: `adds x0, x1, x2`, `subs w3, w4, #5`, `subs xzr, x1, x2`, `add x8, x8, w9, sxtw`, `add sp, sp, x1`, `sub x0, sp, w1, uxtb #2`, `b.eq .+8`, `b.le .-8`, `cbz x0, .+16`, `cbnz w1, .-4`, `tbz x0, #33, .+8`, `tbnz w2, #0, .+8`, `csel x0, x1, x2, lt`, `csinc w0, wzr, wzr, ne`, `csinv x0, x1, x2, ge`, `csneg x0, x1, x2, mi`
- [ ] testes de flags, cada um conferindo `(n, z, c, v)`:
  - `subs` de `5 - 5`: `(0,1,1,0)`
  - `subs` de `0 - 1` em `X`: `(1,0,0,0)`
  - `adds` de `u64::MAX + 1`: `(0,1,1,0)`
  - `adds` de `i64::MAX + 1`: `(1,0,0,1)`
  - `subs` de `0x8000_0000 - 1` em `W`: `(0,0,1,1)`
  - `adds` de `0xFFFF_FFFF + 1` em `W`: `(0,1,1,0)`, com o topo de `X` zerado
  - `add` sem `s` não muda flag nenhuma
  - `adds xzr, …` descarta o resultado e não toca o `SP`
- [ ] execução com o registrador 31: `add sp, sp, x1` altera o `SP`; `subs xzr, sp, #16` lê o `SP`
- [ ] rejeição: estendido com deslocamento 5; `B.cond` com o bit 4 ligado
- [ ] teste `conditions`: as 16 condições contra as 16 combinações de flags
- [ ] testes de desvio e de escolha, tomado e não tomado de cada um; `cbz w0` olha só os 32 bits de baixo; `csneg` de 0 dá 0
- [ ] `cargo test`; esperado: falha porque `Flags` e as variantes não existem
- [ ] implementar; `cargo test`; esperado: passa
- [ ] commit `memoria-e-desvios: flags e desvios condicionais`

### Tarefa 3: lógica, constantes e campos de bits

**Arquivos:** mudar `decode/{data.rs,display.rs}`, `interp/alu.rs`; criar `decode/bitmask.rs`
**Interfaces:** produz

```rust
pub enum LogicOp { And, Orr, Eor, Ands }
Logical { op: LogicOp, width: Width, rd: u8, rn: u8, operand: Operand }
Bitfield { signed: bool, width: Width, rd: u8, rn: u8, immr: u8, imms: u8 }
Adr { page: bool, rd: u8, offset: i64 }
Nop
pub fn decode_bit_mask(n: bool, immr: u8, imms: u8, width: Width) -> Option<u64>;
```

Formas com registrador e `N = 1` (`BIC`, `ORN`, `EON`, `BICS`) ficam desconhecidas, como na spec. `ADRP` calcula `(PC & !0xFFF) + offset`. `BFM` fica desconhecida.
**Aprende:** máscaras de bits; extensão de sinal.

- [ ] testes de decodificação: `and x0, x1, #0xff`, `orr w0, wzr, #0x55555555`, `eor x0, x1, #0x8000000000000001`, `ands xzr, x1, #1`, `and sp, x1, #0xfffffffffffffff0`, `orr x0, xzr, x1`, `eor w0, w1, w2, ror #7`, `movk x0, #0xbeef, lsl #16`, `movn w0, #0`, `sbfm x0, x1, #0, #31`, `ubfm x0, x1, #60, #59`, `ubfm w0, w1, #3, #31`, `adr x0, .+16`, `adr x0, .-4`, `adrp x0, .`, `nop`
- [ ] testes de execução:
  - `movk` troca só os 16 bits escolhidos; `movn w0, #0` dá `0xFFFF_FFFF`
  - `sbfm x0, x1, #0, #31` (`SXTW`) com `0x8000_0000` dá `0xFFFF_FFFF_8000_0000`
  - `ubfm x0, x1, #60, #59` (`LSL #4`) com `1` dá `16`
  - `ubfm w0, w1, #3, #31` (`LSR #3`) com `0xFFFF_FFFF_0000_0080` dá `0x10`
  - `sbfm w0, w1, #4, #31` (`ASR #4`) com `0x8000_0000` dá `0xF800_0000`
  - `ands` muda `N` e `Z` e zera `C` e `V`; `and` não muda flags
  - `orr x0, xzr, x1` copia; `adr` e `adrp` a partir de `PC = 0x10FF8`
- [ ] execução com o registrador 31: `and sp, x1, #0xfffffffffffffff0` altera o `SP`; `orr x0, xzr, x1` não o lê
- [ ] rejeição: `SBFM`/`UBFM` com `N != sf` ou, em `W`, `immr` ou `imms` acima de 31; `MOVK`/`MOVN` em `W` com `LSL #32`; lógica `W` deslocada em 32
- [ ] teste `bit_masks`: os imediatos acima voltam iguais; `None` para `N = 1` em `W` e para o campo todo de uns
- [ ] `cargo test`; esperado: falha porque as variantes não existem
- [ ] implementar; `cargo test`; esperado: passa
- [ ] commit `memoria-e-desvios: lógica, constantes e campos de bits`

### Tarefa 4: multiplicação e divisão

**Arquivos:** mudar `decode/{data.rs,display.rs}`, `interp/alu.rs`
**Interfaces:** produz

```rust
MulAdd { op: AluOp, width: Width, rd: u8, rn: u8, rm: u8, ra: u8 }  // MADD = Add, MSUB = Sub
MulHigh { signed: bool, rd: u8, rn: u8, rm: u8 }
Div { signed: bool, width: Width, rd: u8, rn: u8, rm: u8 }
```

**Aprende:** aritmética em `i128`; os casos especiais da divisão no ARM64.

- [ ] testes de decodificação: `madd`, `msub`, `smulh`, `umulh`, `sdiv`, `udiv`
- [ ] testes de execução: `madd x0, x1, x2, x3` = `x3 + x1*x2`; `msub w0, w1, w2, w3` = `w3 - w1*w2` com estouro; `smulh` de `-1 * 1` dá `u64::MAX`; `umulh` de `u64::MAX * 2` dá `1`; `udiv` e `sdiv` por zero dão `0`; `sdiv` de `i64::MIN / -1` dá `i64::MIN`, e o mesmo em `W`; `sdiv` de `-7 / 2` dá `-3`
- [ ] `cargo test`; esperado: falha porque as variantes não existem
- [ ] implementar; `cargo test`; esperado: passa
- [ ] commit `memoria-e-desvios: multiplicação e divisão`

### Tarefa 5: chamada de função

**Arquivos:** mudar `decode/{branch.rs,display.rs}`, `interp/mod.rs`
**Interfaces:** produz `Bl { offset: i64 }`, `Br { rn: u8 }`, `Blr { rn: u8 }`

Só um `RET` para `RETURN_ADDRESS` encerra o programa; `BR` para lá é `PC` fora do programa. `BLR X30` lê o destino antes de escrever o retorno.
**Aprende:** a convenção de chamada: `X30`, argumentos em `X0` a `X7`.

- [ ] testes de decodificação: `bl .+8`, `bl .-4`, `br x5`, `blr x30`
- [ ] testes de execução: `bl .+8` em `PC = 0x10000` deixa `X30 = 0x10004` e `PC = 0x10008`; `blr x30` salta para o valor antigo; `br x5` não mexe no `X30`; um programa `bl` / `add` / `ret` numa sub-rotina volta e termina
- [ ] `cargo test`; esperado: falha porque as variantes não existem
- [ ] implementar; `cargo test`; esperado: passa
- [ ] commit `memoria-e-desvios: chamada de função`

### Tarefa 6: memória, pilha, load e store

**Arquivos:** mudar `memory.rs`, `error.rs`, `machine.rs`, `interp/mod.rs`, `decode/display.rs`; criar `decode/memory.rs`, `interp/memory.rs`
**Interfaces:** produz

```rust
pub const STACK_TOP: u64 = 0x8000_0000;
pub const STACK_SIZE: usize = 1024 * 1024;
pub enum AccessFault { Unmapped, ReadOnly }
impl Memory {
    pub fn read(&self, address: u64, out: &mut [u8]) -> Result<(), AccessFault>;
    pub fn write(&mut self, address: u64, data: &[u8]) -> Result<(), AccessFault>;
    pub fn reset_stack(&mut self);
}
pub enum Address { Offset(i64), Unscaled(i64), PreIndex(i64), PostIndex(i64), Register { rm: u8, extend: Extend, amount: u8 } }
pub enum Access { Load, LoadSigned(Width), Store }
LoadStore { access: Access, size: u8, rt: u8, rn: u8, address: Address }   // size: 1, 2, 4, 8
Pair { access: Access, size: u8, rt: u8, rt2: u8, rn: u8, address: Address } // size: 4, 8
pub fn execute(cpu: &mut Cpu, memory: &mut Memory, instruction: Instruction) -> Result<Outcome, EmuError>;
// EmuError ganha:
MemoryAccess { address: u64, size: u8, pc: u64 }
ReadOnlyWrite { address: u64, pc: u64 }
MisalignedSp { sp: u64, pc: u64 }
```

- `Offset` é o deslocamento sem sinal de `LDR`/`STR`; `Unscaled` é o de `LDUR`/`STUR`.
- `ReadOnly`: escrita inteiramente dentro do programa. Qualquer outro acesso fora das regiões é `Unmapped`.
- `rt = 31` é `XZR`; `rn = 31` é `SP`, que precisa ser múltiplo de 16.
- A base só é atualizada depois de o acesso dar certo. O par é um acesso só, de `2 * size` bytes: ou tudo, ou nada.
- Desconhecidas: `LDP` com `rt == rt2`; pré ou pós-incremento com `rn` igual a `rt` ou `rt2` e `rn != 31`.
- `Machine::new` e `reset` põem `SP = STACK_TOP`; `reset` zera a pilha. `Cpu::new` continua com `SP = 0`. O teste do terminal passa a esperar `SP  = 0x0000000080000000`.

Mensagens: `invalid memory access: 8 bytes at 0x… (PC 0x…)`, `write to read-only program memory at 0x… (PC 0x…)`, `SP not aligned to 16 bytes: 0x… (PC 0x…)`.
**Aprende:** modos de endereço; fatias e empréstimo mutável.

- [ ] testes de decodificação: `ldr x0, [x1]`, `ldr w0, [x1, #4]`, `str x0, [sp, #8]`, `ldrb w0, [x1, #1]`, `ldrh w0, [x1, #2]`, `ldrsb x0, [x1]`, `ldrsb w0, [x1]`, `ldrsh x0, [x1]`, `ldrsw x0, [x1, #4]`, `strh w0, [x1]`, `ldur x0, [x1, #-8]`, `stur w0, [x1, #3]`, `ldr x0, [x1], #8`, `str x0, [sp, #-16]!`, `ldr x0, [x1, x2]`, `ldr x0, [x1, x2, lsl #3]`, `str w0, [x1, w2, sxtw #2]`, `ldp x29, x30, [sp], #32`, `stp x29, x30, [sp, #-32]!`, `ldp w0, w1, [x2, #8]`, `ldpsw x0, x1, [x2]`
- [ ] teste de rejeição: `0xA9400000` (`LDP` com os dois destinos iguais), `0xF8408400` (`LDR X0, [X0], #8`), load/store por registrador com o bit 1 de `option` zerado, `PRFM` e as combinações reservadas de `size`/`opc`
- [ ] testes de memória: ida e volta de 1, 2, 4 e 8 bytes, inclusive não alinhado; `Unmapped` em `0`, `u64::MAX - 3`, `STACK_TOP - 4` com 8 bytes e `STACK_TOP - STACK_SIZE - 1`; `ReadOnly` em `0x10000`
- [ ] testes de máquina: sinal estendido em cada `ldrs`; os quatro modos de endereço; `stp`/`ldp` de um quadro; erro não atualiza a base; par que cruza o topo da pilha não grava nada; `SP` desalinhado; escrita no programa; leitura de constante no programa; `reset` zera a pilha; mensagens
- [ ] teste `random_words_never_panic`: 2 milhões de palavras de um gerador `xorshift` de semente fixa passam por `decode`, `Display` e um passo da `Machine`
- [ ] `cargo test`; esperado: falha porque `Memory::read` e as variantes não existem
- [ ] implementar; `cargo test`; esperado: passa
- [ ] commit `memoria-e-desvios: memória, pilha, load e store`

### Tarefa 7: os três programas

**Arquivos:** criar `tests/programs/{sum.c,fib.c,text.c,link.ld}` e os binários; mudar `tests/programs/build.sh`, `tests/cli.rs`
**Interfaces:** usa o executável de terminal
**Aprende:** como o compilador usa a pilha e os registradores.

Os fontes são estes; o `volatile` e o `noinline` impedem o compilador de calcular o resultado sozinho:

`sum.c`:

```c
__attribute__((noinline)) static long sum(const int *v, int n) {
    long total = 0;
    for (int i = 0; i < n; i++) total += v[i];
    return total;
}
__attribute__((section(".text.start"))) long start(void) {
    volatile int v[10];
    for (int i = 0; i < 10; i++) v[i] = i + 1;
    return sum((const int *)v, 10);
}
```

`fib.c`:

```c
__attribute__((noinline)) static long fib(int n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
__attribute__((section(".text.start"))) long start(void) { return fib(15); }
```

`text.c`:

```c
__attribute__((noinline)) static int length(const volatile char *s) {
    int n = 0;
    while (s[n]) n++;
    return n;
}
__attribute__((noinline)) static void reverse(volatile char *s, int n) {
    for (int i = 0, j = n - 1; i < j; i++, j--) { char t = s[i]; s[i] = s[j]; s[j] = t; }
}
__attribute__((section(".text.start"))) long start(void) {
    volatile char s[16];
    const volatile char *hello = "xKairo64";
    int i = 0;
    do { s[i] = hello[i]; } while (hello[i++]);
    int n = length(s);
    reverse(s, n);
    long h = 0;
    for (i = 0; i < n; i++) h = h * 31 + (unsigned char)s[i];
    return h % 1000 + (h / 7 > 3 ? 1 : 0);
}
```

- [ ] criar os três fontes e o `link.ld`, que põe `.text.start`, `.text*` e `.rodata*` numa seção `.text` a partir de `0x10000` e termina com `. = ALIGN(4);`
- [ ] se o link pedir `memcpy` ou `memset`, compilar com `-fno-builtin` e anotar
- [ ] `build.sh` gera `<nome>.bin` (`-O1`) e `<nome>-O0.bin` com `clang --target=aarch64-none-elf -ffreestanding -mgeneral-regs-only -fno-stack-protector`, `ld.lld` e `llvm-objcopy`
- [ ] conferir o valor de referência: compilar cada fonte nativamente no container com um invólucro `main` que imprime `start()`; esperado: 55, 610 e 419
- [ ] testes em `cli.rs`: os seis binários saem 0 com `X0` igual a `0x37`, `0x262` e `0x1a3`
- [ ] `cargo test`; esperado: passa. Instrução desconhecida aqui é lacuna da spec: acrescentar a instrução, com teste, e anotar no registro
- [ ] commit `memoria-e-desvios: programas em C`

### Tarefa 8: flags e pilha na janela

**Arquivos:** mudar `crates/xkairo64-gui/src/{debugger.rs,main.rs}`, `machine.rs`
**Interfaces:** produz `Machine::stack_words(&self) -> [(u64, Option<u64>); 8]` (endereço e valor a partir do `SP`; `None` se fora da pilha)
**Aprende:** compor elementos na GPUI.

- [ ] teste de `stack_words`: depois de `str x0, [sp, #-16]!`, a primeira palavra é `X0`; no topo, todas `None`
- [ ] `cargo test stack_words`; esperado: falha; implementar; passa
- [ ] linha `N Z C V` e painel de pilha abaixo dos registradores; janela de 900 x 780
- [ ] `cargo run -p xkairo64-gui -- tests/programs/fib.bin`: **Run** chega a `finished` com `X0 = 0x262`; **Step** mostra a pilha crescendo. Capturar a tela
- [ ] commit `memoria-e-desvios: flags e pilha na janela`

### Tarefa 9: checks, documentação e PR

**Arquivos:** mudar `README.md`
**Interfaces:** nenhuma
**Aprende:** o que a revisão procura.

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; esperado: passam, com a contagem informada
- [ ] `README.md` (somente em inglês): instruções suportadas, regiões de memória e os três programas
- [ ] commit `memoria-e-desvios: documentação`
- [ ] `kairo-review`; `kairo-pr` só com o pedido do Luis
