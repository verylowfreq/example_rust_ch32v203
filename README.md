# Example embedded Rust project for RISC-V MCU WCH CH32V203

This is an embedded Rust project including linker script, startup code, MCU's clock initialization, GPIO operation, UART communication for CH32V203.

リンカースクリプト、スタートアップコード、クロックの初期設定、GPIO操作、シリアル通信を含んだ、小さな組み込みRustサンプルプロジェクトです。

## Prerequisites

`rustup target add riscv32imac-unknown-none-elf`

`cargo install cargo-binutils`

`rustup component add llvm-tools-preview`

## Build

`make` and flash `firmware.bin`
