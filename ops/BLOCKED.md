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
