#!/bin/sh
# Gera os .bin a partir dos .s e .c num container descartável. Rode de qualquer pasta.
set -eu
dir=$(cd "$(dirname "$0")" && pwd)
# No Git Bash, o Docker precisa do caminho no formato do Windows.
if command -v cygpath >/dev/null; then dir=$(cygpath -w "$dir"); fi
MSYS_NO_PATHCONV=1 docker run --rm -v "$dir:/w" debian:stable-slim sh -euc '
  apt-get update -qq >/dev/null
  apt-get install -y -qq binutils-aarch64-linux-gnu clang lld llvm >/dev/null
  cd /tmp
  for source in /w/*.s; do
    aarch64-linux-gnu-as "$source" -o program.o
    aarch64-linux-gnu-objcopy -O binary -j .text program.o "${source%.s}.bin"
  done
  for source in /w/*.c; do
    # <nome>.bin é a versão otimizada; <nome>-O0.bin, a sem otimização.
    for level in O1 O0; do
      name=${source%.c}
      if [ "$level" = O0 ]; then name=$name-O0; fi
      clang --target=aarch64-none-elf -$level -ffreestanding -mgeneral-regs-only \
        -fno-stack-protector -c "$source" -o program.o
      ld.lld -T /w/link.ld -e start program.o -o program.elf
      llvm-objcopy -O binary program.elf "$name.bin"
    done
  done
'
