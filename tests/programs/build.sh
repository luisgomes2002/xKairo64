#!/bin/sh
# Gera os .bin a partir dos .s num container descartável. Rode de qualquer pasta.
set -eu
dir=$(cd "$(dirname "$0")" && pwd)
# No Git Bash, o Docker precisa do caminho no formato do Windows.
if command -v cygpath >/dev/null; then dir=$(cygpath -w "$dir"); fi
MSYS_NO_PATHCONV=1 docker run --rm -v "$dir:/w" debian:stable-slim sh -euc '
  apt-get update -qq >/dev/null
  apt-get install -y -qq binutils-aarch64-linux-gnu >/dev/null
  for source in /w/*.s; do
    aarch64-linux-gnu-as "$source" -o /tmp/program.o
    aarch64-linux-gnu-objcopy -O binary -j .text /tmp/program.o "${source%.s}.bin"
  done
'
