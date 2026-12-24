# Hotel Kevin verification

Run `make verify` with Rust (wasm32-unknown-unknown target), Make and Node.
The browser needs WebGL2. Run `make serve` and open http://127.0.0.1:8048/.

| Trip.tla | kevin.rs | Executable witness |
|---|---|---|
| Init | Game::new | check.mjs checks the first idle period and both room choices |
| Flash | Game::tick samples shade with expose and advances score | model.rs explores 344 branches through both rooms, four flashes, both early and final placements and both later gull directions |
| Safe | Game::tick keeps a negative shot terminal | model.rs tries to refund a lost shot and requires rejection |
| Replay | Game::tick clears the trip and alternates room | check.mjs drives the actual cartridge through both endings |

The small amber lens in gull uses the earlier sample as a counterexample. The main shutter samples at exposure. Swapping parasols between samples can produce different prints. check.mjs compares all 72 combinations of prior score, gull and both shade positions (including absent). Using the stale sample instead must disagree on 32.

Time advances in 50 ms steps in the native witness. Progress assumes frames keep arriving and the player starts. Each active trip ends within four exposures. No replay is automatic. The abstract model collapses placement into a protected or exposed flash, with no real images or network delivery. These checks exclude rendering, player comprehension, input latency and arbitrary frame schedules.

For the independent TLA+ reference check, put the [v1.7.4 tools jar](https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar) in target/tla2tools.jar and run `make test-tlc` with Java. The target checks the pinned digest and requires the refund variant to violate Safe. Java has no runtime role.
