.PHONY: build
build: clean nodejs deno bun

.PHONY: clean
clean:
	rm -rf _gild

.PHONY: nodejs
nodejs:
	@echo benchmark/repeated_work on JavaScript with Node
	cargo run --quiet -- test --target javascript --runtime nodejs

.PHONY: deno
deno:
	@echo benchmark/repeated_work on JavaScript with Deno
	cargo run --quiet -- test --target javascript --runtime deno

.PHONY: bun
bun:
	@echo benchmark/repeated_work on JavaScript with Bun
	cargo run --quiet -- test --target javascript --runtime bun
