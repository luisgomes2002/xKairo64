# xKairo64

An iOS emulator under construction, written in Rust, for Windows. Today it runs small command-line programs compiled from C for iOS arm64, with no dynamic libraries: loops, function calls, the stack, integer math, writing text and exiting. **It does not run apps yet.**

## Versions

| Version | What it brought |
| --- | --- |
| 0.1.0 | a few arm64 instructions interpreted, in the terminal and in a debugger window |
| 0.2.0 | C programs, memory and stack, system calls `write` and `exit`, static Mach-O executables |

`1.0.0` will mean iPhone apps running properly. `cargo run -p xkairo64 -- --version` prints the current version.

## Running

Debugger window, showing the program, its output (standard error in another colour), the registers, the flags, the top of the stack and the Step, Run and Reset buttons. It opens `.bin` and Mach-O files:

```bash
cargo run -p xkairo64-gui -- tests/programs/fib.bin
```

Terminal, printing the registers at the end:

```bash
cargo run -p xkairo64 -- tests/programs/fib.bin
```

A `.bin` file holds only the code and its constants, with no header. Execution starts at its first byte and ends when the program returns; the result is in `X0`.

A Mach-O file is an iOS arm64 executable with no dynamic libraries. It prints only what the program writes, and the emulator exits with the program's exit code:

```bash
cargo run -p xkairo64 -- tests/programs/hello.macho
```

## Test programs

| Program | What it does | `X0` at the end |
| --- | --- | --- |
| `soma.bin` | adds 2 and 3 | 5 |
| `write.bin` | writes `hello from ARM` and calls `exit` | 0 |
| `sum.bin` | sums an array on the stack | 55 |
| `fib.bin` | recursive `fib(15)` | 610 |
| `text.bin` | copies and reverses a string | 419 |

| iOS executable | What it does | Exit code |
| --- | --- | --- |
| `hello.macho` | writes `hello, iOS` and returns from `main` | 0 |
| `globals.macho` | global variables, pointer tables, `write` errors and `exit` | 7 |

The `-O0` files are the same C sources built without optimization.

## What is supported

- Integer arithmetic, logic, shifts, bit fields, multiplication and division.
- Flags, conditional branches and conditional select.
- Function calls and returns.
- Loads and stores of 1, 2, 4 and 8 bytes, including register pairs and PC-relative (literal) loads.
- `BRK`, which stops the program. `SVC #0x80`, the iOS system call.
- The system calls `write` (to standard output and standard error, up to 1 MiB in total) and `exit`, whose code becomes the emulator's exit code.

Not supported yet: floating point and SIMD, atomics, other system calls, and Mach-O beyond static arm64 executables with chained fixups (rebase only). An unsupported instruction stops the program with its address and bytes.

## Memory

A loader turns the file into a list of segments, each with its own permissions; every access is checked against them. For a program with no header:

| Region | Addresses | Access |
| --- | --- | --- |
| Program | from `0x10000` | read only |
| Stack, 1 MiB | `0x7FF00000` to `0x80000000` | read and write |

A Mach-O file asks for its own segments, which must fit between `0x100000000` and `0x110000000`. Nothing is mapped for `__PAGEZERO`, `__DATA_CONST` ends up read only, and the 1 MiB stack ends at `0x170000000`.

## Code layout

| Module in `crates/xkairo64/src` | What it holds |
| --- | --- |
| `decode/` | 32 bits to an `Instruction`, and its assembly text |
| `interp/` | runs an `Instruction` on the CPU |
| `memory/` | mapped regions and permissions |
| `loader/` | file bytes to a loadable image |
| `syscall/` | the system calls a program can make |
| `machine/` | fetch, decode, execute loop and program listing |
| `host/` | what talks to the operating system |

The debugger window is a separate package, `crates/xkairo64-gui`.

## Requirements on Windows

- [rustup](https://rustup.rs). The Rust version is set in `rust-toolchain.toml` and is installed on first use.
- Visual Studio Build Tools with the C++ compiler and the Windows SDK.

## Tests

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The test programs are committed already built. To rebuild them from the `.s` and `.c` files, with Docker:

```bash
sh tests/programs/build.sh
```

The iOS programs are built with Debian's `clang` and `ld64.lld`, without any Apple SDK.
