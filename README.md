# xKairo64

An iOS emulator under construction, written in Rust, for Windows. Today it runs the ARM64 instructions `MOVZ`, `ADD`, `SUB`, `B` and `RET`, in the terminal or in a debugger window. **It does not run apps yet.**

## Running

Debugger window, showing the program, the registers and the Step, Run and Reset buttons:

```bash
cargo run -p xkairo64-gui -- tests/programs/soma.bin
```

Terminal, printing the registers at the end:

```bash
cargo run -p xkairo64 -- tests/programs/soma.bin
```

The input file holds only 32-bit little-endian instructions, with no header.

## Requirements on Windows

- [rustup](https://rustup.rs). The Rust version is set in `rust-toolchain.toml` and is installed on first use.
- Visual Studio Build Tools with the C++ compiler and the Windows SDK.

## Tests

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The test programs are committed already built. To rebuild them from the `.s` files, with Docker:

```bash
sh tests/programs/build.sh
```
