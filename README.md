# xKairo64

An iOS emulator under construction, written in Rust, for Windows. Today it runs ARM64 code produced by a C compiler, as long as it needs no operating system: loops, function calls, the stack and integer math. **It does not run apps yet.**

## Running

Debugger window, showing the program, the registers, the flags, the top of the stack and the Step, Run and Reset buttons:

```bash
cargo run -p xkairo64-gui -- tests/programs/fib.bin
```

Terminal, printing the registers at the end:

```bash
cargo run -p xkairo64 -- tests/programs/fib.bin
```

The input file holds only the code and its constants, with no header. Execution starts at its first byte and ends when the program returns; the result is in `X0`.

## Test programs

| Program | What it does | `X0` at the end |
| --- | --- | --- |
| `soma.bin` | adds 2 and 3 | 5 |
| `sum.bin` | sums an array on the stack | 55 |
| `fib.bin` | recursive `fib(15)` | 610 |
| `text.bin` | copies and reverses a string | 419 |

The `-O0` files are the same C sources built without optimization.

## What is supported

- Integer arithmetic, logic, shifts, bit fields, multiplication and division.
- Flags, conditional branches and conditional select.
- Function calls and returns.
- Loads and stores of 1, 2, 4 and 8 bytes, including register pairs.

Not supported yet: floating point and SIMD, atomics, system calls, writable global variables and Mach-O files. An unsupported instruction stops the program with its address and bytes.

## Memory

| Region | Addresses | Access |
| --- | --- | --- |
| Program | from `0x10000` | read only |
| Stack, 1 MiB | `0x7FF00000` to `0x80000000` | read and write |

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
