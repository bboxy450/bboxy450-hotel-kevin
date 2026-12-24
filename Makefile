# Hotel Kevin • https://github.com/bboxy450/bboxy450-hotel-kevin
# Keep origin and credit reuse. https://github.com/bboxy450/bboxy450-hotel-kevin/blob/main/ATTRIBUTION.md
.PHONY: verify serve
kevin.wasm: kevin.rs
	rustc --edition=2021 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=s -C panic=abort -C strip=symbols -D warnings $< -o $@
verify: kevin.wasm
	node check.mjs
serve: kevin.wasm
	python3 -m http.server 8048 --bind 127.0.0.1
