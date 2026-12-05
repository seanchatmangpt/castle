# BLOCKED (`/Users/sac/castle`)

- **Standing:** `BLOCKED`
- **Subject:** `HEAD dbb8a96`
- **Baseline (V04):**
  - `cargo test --offline --locked --lib --bins`: `241/241` pass (exit `0`)
  - `cargo test --offline --locked --all-targets --no-fail-fast`: `706 passed; 4 failed; 5 ignored` across 78 targets (`77/78` pass)

Human/host/external-only edges. Each item is recorded once.

## B-ISO20022-XSD: Official ISO 20022 XSD schemas missing on host (`4 failed` in `payments_iso20022_official`)

- **Observed error:** `tests/payments_iso20022_official.rs:33` (`xsd()`) panics with `OFFICIAL XSD MISSING` because neither `/Users/sac/castle/target/iso20022-xsd` nor `$CASTLE_ISO20022_XSD_DIR` contains the pinned schema files (`pain.001.001.09.xsd`, `pacs.008.001.08.xsd`). XSD bytes are not committed (`fixtures/payments/iso20022/xsd/PINS.json`: no redistribution licence text accompanies them; `iso20022.org` returned HTTP 403 to `curl`).
- **Affected tests (`4 failed`):**
  - `committed_goldens_validate_against_official_xsd`
  - `derived_long_obligation_id_messages_validate_against_official_xsd`
  - `generated_messages_validate_against_official_xsd`
  - `mutated_documents_fail_xmllint`
- **Pins (`fixtures/payments/iso20022/xsd/PINS.json`):**
  - `pain.001.001.09.xsd` (`sha256: 05440a7e84f695e7dbc6677082f43623cd7393881b76a5e8d648ae21d7d728e3`)
  - `pacs.008.001.08.xsd` (`sha256: cf048155f70cacd03f1f1dfadf66cba8752be93c249c267351782fd6adb023f7`)
- **Operator fix & verification command:** Fetch both XSDs from the URLs in `fixtures/payments/iso20022/xsd/PINS.json` (verify `shasum -a 256` matches the pins), place them in `/Users/sac/castle/target/iso20022-xsd` or set `CASTLE_ISO20022_XSD_DIR`, then run:
  ```sh
  CASTLE_ISO20022_XSD_DIR=/path/to/iso20022-xsd cargo test --manifest-path /Users/sac/castle/Cargo.toml --offline --locked --test payments_iso20022_official
  ```
- **Rollback:** None (external XSD directory / environment variable only).

## B-DOCKER-KIND: Host Docker daemon, `kind-platform-eng-colima` context, and `gymact` CLI unreachable (`3 ignored` in `tests/castle.rs`)

- **Observed markers (`#[ignore]`-gated):**
  - `tests/castle.rs:441-445` (`kind_cluster_gymact_observes_real_nodes_and_yields_a_receipted_ocel_log`): `BLOCKED:KIND_CONTEXT_UNREACHABLE` — requires `kubectl --context kind-platform-eng-colima get nodes -o name` to succeed.
  - `tests/castle.rs:525-529` (`process_gym_act_adapter_runs_a_real_powl_sequence_against_the_live_kubernetes_reconciliation_provider_and_yields_a_receipted_ocel_log`): `BLOCKED:GYMACT_OR_KIND_UNREACHABLE` — requires reachable `kind-platform-eng-colima` context and runnable `$GYMACT_BIN` (default `~/gymact/.venv/bin/gymact version`).
  - `tests/castle.rs:611-615` (`container_gym_act_adapter_runs_a_real_powl_sequence_against_the_local_docker_daemon_and_yields_a_receipted_ocel_log`): `BLOCKED:DOCKER_DAEMON_UNREACHABLE` — requires reachable local Docker daemon (`$DOCKER_BIN info`, default `docker`).
- **Operator verification command:** Once Docker/Colima, `kind-platform-eng-colima`, and `gymact` are running on the host:
  ```sh
  cargo test --manifest-path /Users/sac/castle/Cargo.toml --offline --locked --test castle -- --ignored --nocapture
  ```
- **Rollback:** None (host runtime services only; ignored tests perform read-only observations).

## B-CARGO-OFFLINE-CACHE: Host `~/.cargo/registry/cache` missing `56/271` lockfile crates (`exit 101` on `--offline --locked`)

- **Observed error:** As of `HEAD d28df84` (post-`ce1bcc1` / `M Cargo.lock`), `cargo check --manifest-path /Users/sac/castle/Cargo.toml --offline --locked --lib --bins` and `cargo test --offline --locked --all-targets --no-fail-fast` fail immediately with `exit 101` (`error: failed to download atty v0.2.14` — `56` of `271` packages in `Cargo.lock` are absent from `~/.cargo/registry/cache/index.crates.io-1949cf8c6b5b557f`, including `atty-0.2.14`, `blake3-1.8.6`, `clap-4.6.6`, `clap-noun-verb-26.7.4`, `sha2-0.11.0`, `zeroize-1.9.0`, `syn-3.0.3`, `toml-1.1.6+spec-1.1.0`), and `crates/castle-ggen-rdf/Cargo.toml` fails `--offline --locked` with `error: failed to download Inflector v0.11.4`.
- **Operator fix & verification command:** Populate the Cargo offline cache / vendor directory with online access (and resolve `M Cargo.lock`), then verify:
  ```sh
  cargo fetch --manifest-path /Users/sac/castle/Cargo.toml --locked
  cargo fetch --manifest-path /Users/sac/castle/crates/castle-ggen-rdf/Cargo.toml --locked
  CARGO_TARGET_DIR=/private/tmp/castle-check cargo test --manifest-path /Users/sac/castle/Cargo.toml --offline --locked --lib --bins
  ```
- **Rollback:** None (host Cargo registry cache only).
