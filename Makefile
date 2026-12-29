ELF := target/release/n500-os
BIN := target/release/n500-os.bin
MAX_FLASH := 1048576

.PHONY: all elf bin size test demo clean

all: size

elf:
	cargo build --release -p n500-os

bin: elf
	objcopy -O binary $(ELF) $(BIN)

size: bin
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	if [ "$$SZ" -gt "$(MAX_FLASH)" ]; then \
		echo "ERROR: Firmware exceeds 1 MB Samsung N500 internal flash!"; \
		exit 1; \
	fi

test:
	cargo test --workspace

demo:
	cargo run -p n500-sim -- --demo

clean:
	cargo clean
