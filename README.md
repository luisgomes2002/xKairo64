# xKairo64

Emulador de iOS em construção, escrito em Rust, para Windows. Hoje ele executa as instruções ARM64 `MOVZ`, `ADD`, `SUB`, `B` e `RET`, no terminal ou numa janela de depuração. **Ainda não roda apps.**

## Como rodar

Janela de depuração, com o programa, os registradores e os botões Passo, Executar e Reiniciar:

```bash
cargo run -p xkairo64-gui -- tests/programs/soma.bin
```

Terminal, com os registradores ao final:

```bash
cargo run -p xkairo64 -- tests/programs/soma.bin
```

O arquivo de entrada tem só instruções de 32 bits em little-endian, sem cabeçalho.

## Requisitos no Windows

- [rustup](https://rustup.rs). A versão do Rust está em `rust-toolchain.toml` e é instalada no primeiro uso.
- Visual Studio Build Tools com o compilador C++ e o Windows SDK.

## Testes

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Os programas de teste já vão compilados. Para gerá-los de novo a partir dos `.s`, com Docker:

```bash
sh tests/programs/build.sh
```
