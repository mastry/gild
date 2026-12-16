.PHONY: build
build: clean nodejs deno bun

.PHONY: clean
clean:
	rm -rf build

.PHONY: nodejs
nodejs:
	@echo test/subdir_ffi on JavaScript with Node
	cargo run --quiet -- test --target javascript --runtime nodejs

.PHONY: deno
deno:
	@echo test/subdir_ffi on JavaScript with Deno
	cargo run --quiet -- test --target javascript --runtime deno

.PHONY: bun
bun:
	@echo test/subdir_ffi on JavaScript with Bun
	cargo run --quiet -- test --target javascript --runtime bun
