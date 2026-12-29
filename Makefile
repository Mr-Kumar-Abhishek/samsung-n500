ELF := target/release/n500-os
BIN := target/release/n500-os.bin
MAX_FLASH := 1048576

.PHONY: test build size clean

test:
	cargo test --lib --workspace

build:
	cargo build --release -p n500-os

size: build
	objcopy -O binary $(ELF) $(BIN)
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	test "$$SZ" -le "$(MAX_FLASH)"

clean:
	cargo clean
