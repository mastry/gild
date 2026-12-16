.PHONY: clean
clean:
	rm -rf _gild

.PHONY: test
test:
	cargo run --quiet -- build
	bunx tsc ./main.ts --strict --noEmit --skipLibCheck false --lib es2020,dom
	bunx tsc ./typescript_is_overload.ts --strict --noEmit --skipLibCheck false --lib es2020,dom
