#!/bin/sh
# Gera os .bin e os .macho a partir dos .s e .c num container descartável. Rode de qualquer pasta.
set -eu
dir=$(cd "$(dirname "$0")" && pwd)
# No Git Bash, o Docker precisa do caminho no formato do Windows.
if command -v cygpath >/dev/null; then dir=$(cygpath -w "$dir"); fi
MSYS_NO_PATHCONV=1 docker run --rm -v "$dir:/w" debian:stable-slim sh -euc '
  apt-get update -qq >/dev/null
  apt-get install -y -qq binutils-aarch64-linux-gnu clang lld llvm >/dev/null
  cd /tmp
  # O Debian instala o ld64.lld só na pasta do LLVM.
  PATH=$PATH:$(echo /usr/lib/llvm-*/bin)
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
  # Executáveis iOS de verdade, sem SDK: <nome>.macho otimizado e <nome>-O0.macho sem.
  for source in /w/ios/*.c; do
    for level in O1 O0; do
      name=/w/$(basename "${source%.c}")
      if [ "$level" = O0 ]; then name=$name-O0; fi
      clang --target=arm64-apple-ios17.0 -$level -ffreestanding -fno-builtin \
        -mgeneral-regs-only -fno-stack-protector -c "$source" -o program.o
      ld64.lld -arch arm64 -platform_version ios 17.0 17.0 -e _main program.o -o "$name.macho"
    done
  done
'
