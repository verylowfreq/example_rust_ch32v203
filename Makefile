TARGET_BIN = firmware.bin
TARGET_ELF = firmware.elf

SRCS = src/main.rs

PROJECT_NAME = example_rust_ch32v203

TRIPLET = riscv32imac-unknown-none-elf

ARTIFACT_ELF = target/$(TRIPLET)/debug/$(PROJECT_NAME)

.PHONY: all
all: $(TARGET_BIN)

$(TARGET_BIN): $(TARGET_ELF)
	cargo objcopy -- -O binary $@
	cargo objdump -- -d > firmware.elf.dump

$(TARGET_ELF): $(ARTIFACT_ELF)
	cargo objcopy -- -O elf32-littleriscv $@

$(ARTIFACT_ELF): $(SRCS)
	cargo build


.PHONY: clean
clean:
	cargo clean
	$(RM) $(TARGET_BIN) $(TARGET_ELF)
