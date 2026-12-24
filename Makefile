# Hotel Kevin • https://github.com/bboxy450/bboxy450-hotel-kevin
# Keep origin and credit reuse. https://github.com/bboxy450/bboxy450-hotel-kevin/blob/main/ATTRIBUTION.md
.PHONY: verify serve
kevin.wasm: kevin.rs
	rustc --edition=2021 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=s -C panic=abort -C strip=symbols -D warnings $< -o $@
verify: kevin.wasm test-formal
	node check.mjs
serve: kevin.wasm
	python3 -m http.server 8048 --bind 127.0.0.1

.PHONY: test-formal test-tlc
test-formal:
	mkdir -p target
	rustc --edition=2021 -D warnings model.rs -o target/model
	target/model

# Reference check with the pinned TLA+ tools jar in target (see verification.md).
test-tlc: test-formal
	echo '936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88  target/tla2tools.jar' | shasum -a 256 -c -
	cp Trip.tla Trip.cfg target/
	cd target && java -cp tla2tools.jar tlc2.TLC -workers 1 Trip
	cd target && sed 's/Refund = FALSE/Refund = TRUE/' Trip.cfg > Refund.cfg
	cd target && { java -cp tla2tools.jar tlc2.TLC -workers 1 -config Refund.cfg Trip > refund.log 2>&1; test $$? -eq 12; }
	grep 'Invariant Safe is violated' target/refund.log
