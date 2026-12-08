# CASTLE

CASTLE is a board-governed consequence and strategic-command system. `Cargo.toml` describes the crate as a
"Continuously self-adversarial cloud system generated from ggen-marketplace semantic authority"
(`[package] description`, version `26.10.8+dfcm.1`, license AGPL-3.0). A board defines the corporation's
objectives, prohibited outcomes, delegated authority, nondelegable decisions, capital-at-risk bounds,
escalation/withdrawal conditions, and evidence requirements; CASTLE lets the organization explore and replan
broadly while keeping consequential commitment behind a separate admitted boundary.

The core invariant, stated across the core modules, is `CONSTRUCT != DO`: the literal string appears in 4 of the
111 `src/**/*.rs` files at HEAD (`src/castle.rs`, `src/strategic_command.rs`, `src/payments/execute.rs`,
`src/bin/castle/verbs/handlers.rs`; `git grep -l 'CONSTRUCT != DO' HEAD -- src`), and `CLAUDE.md` line 13 calls it
the core invariant "everywhere in this codebase". Planning and construction functions produce inert candidates.
Only `execute_powl_with_gym_act` can actuate, and it requires a `ConstructAdmission` that only
`admit_construct_for_do` can manufacture (Rust module privacy, not a runtime check). There is no raw-input,
human, planner, model, replay, or unsigned-config fallback edge into `DO`.

The implementation remains continuously self-adversarial for owned or explicitly authorized infrastructure: it
derives vulnerability conditions backward from prohibited goals, CONSTRUCTs dependency compromise worlds, fans
planning problems across a planner ensemble, compiles witnesses into POWL-style partial orders, executes
admitted tests through a bounded GymAct interface, records OCEL v2 evidence, and binds artifacts to
cryptographic receipts. The board-facing product contract is documented in `docs/WBPR_CASTLE_BOARD_V26_9_28.md`.

## Repository layout

The tree is one root Rust crate plus a few adjacent surfaces:

- `src/lib.rs` - the `castle` library. Core runtime is in `src/castle.rs`; every other module is listed there.
- `src/bin/castle/` - the `castle` CLI binary (`main.rs`, `verbs/routes.rs`, and `verbs/*_routes.rs` /
  `verbs/*_handlers.rs` pairs).
- `src/payments/`, `src/sa2a_security/`, `src/sa2a/`, `src/reference_stack/`, `src/publish/`, `src/deletion/`,
  `src/security_universe/`, `src/v26_8_18/`, `src/v26_9_28/` - product slices layered on the kernel.
- `src/*.ts` and `test/*.test.ts` - the TypeScript predecessor surface, still exported through `src/index.ts`
  and exercised by `npm test` (`package.json` script `test`).
- `crates/castle-ggen-rdf/` - a standalone crate (own `Cargo.lock`) that projects castle strata events
  through ggen-engine; see `crates/castle-ggen-rdf/README.md` (it requires a nightly toolchain).
- `paas/` - `castle_paas`, an Elixir/Ash control plane around the Rust kernel (`paas/README.md`).
- `dd-ui/` - the Deterministic Dynamic UI observation profile (`dd-ui/README.md`).
- `docs/` - board contract, payments kernel, security universe, semantic-Jira graphs, RFCs and generated reference.
- `configs/` - deployment manifests and the public `CONSTRUCT.json`; `schemas/` and `fixtures/` sit beside it.

## Board strategic command

`src/strategic_command.rs` implements the non-actuating strategic layer introduced in v26.9.28 and carried
through the current `26.10.8+dfcm.1` release. The HEAD `README.md` and the module doc (`src/strategic_command.rs`
lines 3-4) attribute its Berthier campaign-compiler semantics to `chatman-ecosystem` PR #285; the PR itself was
not probed here, and the module doc states that runtime authority still comes only from CASTLE's admitted
consequence path.

The board path is:

    BoardConstitution
      -> StrategyDoctrine
      -> sealed StrategyPartition[]
      -> CampaignCandidate[]
      -> fail-closed campaign courts
      -> explicit board SELECT
      -> StrategicMandatePacket(actuation=NONE, authority_ceiling=CONSTRUCT)
      -> BRCE
      -> existing CASTLE DO boundary

The strategy operator catalog carries provenance from the prior 33SW, Napoleon/Berthier, DfCM, and Fuller work.
Operators are candidate state transformations only; they grant no authority. Global premise drift triggers
strategic recompilation, local premise drift invalidates only dependent strategy partitions, and runtime
divergence follows the smallest lawful recovery ladder: policy branch -> suffix reuse -> tail repair -> bounded
replan -> hierarchy recompile -> strategic recompile.

There is deliberately no optimizer-to-DO edge. A machine may construct, falsify, compare, and replan campaigns.
Material campaign selection is represented as a separate board act, and even that selection emits only an inert
mandate for the existing consequence boundary. `src/strategic_board.rs` layers the board operating loop on top
(competitive counterstrategy courts, portfolio analysis, materiality-triggered re-entry, board package); it
cannot manufacture DO authority or select a material campaign.

## CASTLE semantic Jira crown

The governing semantic-Jira graph for the 26.10.8+dfcm.1 product/fleet composition is
`docs/sjira/v26.9.28/goal.ttl`; exact repository subjects and irreducible
capability ownership are pinned in `docs/sjira/v26.9.28/repos.ttl`.

The graph is intentionally authority-free:

```text
sJira             = goals / work / obligations
CASTLE            = consequential admissibility
XaaS              = runtime existence and composition
GraphLaw          = semantic-law derivation
Affidavit         = cryptographic standing
BRCE              = sole protected CONSTRUCT -> DO boundary
```

`goal.ttl` contains no authored WorkOrders and no authored Receipts. WorkOrders
are compiler projections; standing is observed from executed courts and
exact-subject receipts. The root stop query remains false from the goal graph
alone. Repository-local anti-vacuity tests in `tests/sjira_castle.rs` enforce
the 14-gate crown, XaaS runtime ownership, CASTLE consequence ownership, unique
irreducible capability ownership, and the absence of a sJira DO ceiling.

See `docs/sjira/v26.9.28/README.md` for the court order and successor policy.

## Canonical flow

```text
ADVERSARIAL GOAL
      |
      v
DfCM inverse construction
      |
      v
minimal vulnerability conditions
      |
      +--> dependency CONSTRUCT / hypothetical capability graph
      |
      v
AutoFDE-Lab planner ensemble interface
      |
      v
POWL causal workflow
      |
      v
configs/CONSTRUCT public construction graph
      |
      v
BLAKE3 parent receipts: O* + config + ontology + process
      |
      v
signed CONSTRUCT receipt + authority + subject + bounds + replay identity
      |
      v
fail-closed CONSTRUCT admission
      |
      v
GymAct transition permits
      |
      v
OCEL v2 observed evidence
      |
      v
child DO receipt
      |
      v
precompiled replay / invariant synthesis
```

## Source authority

The generated semantic inventory in `src/generated.rs` and the Fortune-5 readiness profile in
`src/fortune5_generated.rs` are projected from the ggen-marketplace `castle-pack`. The consumer `ggen.toml`
points at `../ggen-ecosystem/vendor/ggen-marketplace/packs/castle-pack/ontology.ttl` and its imports, and
declares one `[[generation.rules]]` entry per generated output (`src/generated.rs`, `src/fortune5_generated.rs`,
`src/security_sources_generated.rs`, `src/security_tools_generated.rs`, `src/security_core_generated.rs`,
`docs/GENERATED_ARCHITECTURE.md`, `docs/FORTUNE5_REQUIREMENTS.md`). Those files carry a
"GENERATED ... Do not hand-edit" header; change them through the pack, not in this repository
(`PROVENANCE.md`). Everything else under `src/` is hand-written runtime logic.

`CONSTRUCT` and planner results are candidates only. They have no consequential actuation authority. GymAct is
restricted to an explicit test envelope over owned or authorized systems. Consequential defensive `DO` remains
behind the BRCE receipt-bound boundary.

## DfCM CONSTRUCT origin law

`configs/CONSTRUCT.json` is intentionally public and reversible. Secrecy is not the security boundary. CASTLE
obtains standing from cryptographic origin plus exact semantic binding.

`manufacture_construct_capability()` binds the admitted `O*`, configuration graph, ontology, exact POWL
process, subject, authority, transition set, step bound, expiry, and deterministic replay identity. Each source
receives a BLAKE3-256 receipt; the CONSTRUCT receipt names those four artifact digests as its parent chain.
Receipt signatures cover the artifact identity, epistemic class, subject, parent digests, and origin key.

`admit_construct_for_do()` (`src/castle.rs`, line 1664 at HEAD) then fails closed unless every source receipt
and the CONSTRUCT receipt verify under an admitted trust root (`UNVERIFIED_CONSTRUCT_PARENT`,
`UNVERIFIED_CONSTRUCT_RECEIPT`), the authority is admitted (`CONSTRUCT_AUTHORITY_NOT_ADMITTED`), subject identity
matches (`CONSTRUCT_SUBJECT_MISMATCH`), the process digest is exact (`PROCESS_DIGEST_MISMATCH`), the allowed
transitions, step bound and expiry are unchanged (`CONSTRUCT_BOUND_MISMATCH`), and the capability is fresh
(`CONSTRUCT_EXPIRED`). Successful admission returns an opaque `ConstructAdmission` whose module-private brand
field means it can only be constructed by `admit_construct_for_do` - no external code can fabricate one.

`execute_powl_with_gym_act()` is the exclusive exported DO path. It requires a genuine `ConstructAdmission`,
recomputes the process digest and bounds immediately before execution, passes a transition-specific permit to
GymAct, stamps every OCEL event with the construct/process/config/O*/ontology/replay digests and authority, and
returns a child receipt whose parent is the admitted CONSTRUCT digest.

The resulting property is not secrecy of the open-source implementation. A fork can execute modified code, but
it cannot manufacture CASTLE standing under the deployment trust roots without an admitted CONSTRUCT origin:

```text
Understand CASTLE != authority to actuate CASTLE
SELECT != DO
CONSTRUCT != DO
DO => verified signed CONSTRUCT => receipted observed consequence
```

## Two independent receipt systems

`CLAUDE.md` records that the crate carries two non-interoperable receipt chains; do not mix their types:

- `src/castle.rs` - the CONSTRUCT chain (`Receipt`, BLAKE3 via the `Blake3Provider` trait, pluggable
  `ReceiptSigner`/`ReceiptVerifier`). Used for DfCM -> CONSTRUCT -> GymAct -> OCEL.
- `src/board.rs` - the `ReceiptV2` chain (BLAKE3 + Ed25519 via `ed25519-dalek`, `TrustStore` with key epochs and
  revocation). Used for Fortune-5 evidence admission and board-package qualification.

## EMPIRE reconstitution intake

`admit_empire_reconstitution_for_construct()` is the fail-closed seam from the
ggen-legacy OSTAR case study into CASTLE. The current authority-vacuum
observation (`NO_AUTHORITY`) is refused before any GymAct or cluster boundary.
Only a later explicit contract that binds the observation receipt, remains
within named observable surfaces, closes all six candidate capabilities, and
exercises all five final dispositions can produce the opaque
`EmpireReconstitutionAdmission`.

That admission is still `CONSTRUCT`-only: `EmpireReconstitutionAdmission::may_actuate()`
is `const false`, the intake refuses any envelope whose core carries
`actuation_authority` with `RECONSTITUTION_NOT_CONSTRUCT_ONLY`, and its
`to_o_star_value()` projection emits `actuation_authority: false` into the
existing BLAKE3/Ed25519 construct rail (`src/reconstitution.rs`). CASTLE's
signed origin, trust-root, subject, process, transition, expiry, and replay
checks remain mandatory before the existing exclusive `DO` path can return a
`ConstructAdmission`.

## Product capability intake

`castle::capability_intake` (commit `5c73d66`, merged as PR #25 `7c08090`,
2026-09-29) is a runtime-readable, side-effect-free donor registry terminating
at the CASTLE product crown. The projection is pinned to
`ggen-ecosystem@50fdfa2`, names `CONSEQUENTIAL_ADMISSIBILITY` as the irreducible
product capability, and carries the authority ceiling `CONSTRUCT` -
`do_authority()` returns `false` for every donor, so no projection entry grants
protected `DO` authority. The runtime core stays external at
`seanchatmangpt/xaas`.

## Fortune-5 readiness admission

CASTLE treats enterprise readiness as a deterministic evidence gate rather than a checklist assertion.
`FORTUNE5_REQUIREMENTS` in `src/fortune5_generated.rs` holds 40 controls
(`git show HEAD:src/fortune5_generated.rs | grep -c 'control_id: "F5-'`), across:

- authority separation and zero unreceipted actuation;
- cross-tenant isolation and privileged identity policy;
- software supply-chain, SBOM, provenance, and content addressing;
- replay version/invariant compatibility;
- OCEL and cryptographic receipt coverage;
- disaster recovery, failure injection, region failover, rollback, and failure-domain coverage;
- availability, p99 control-plane latency, quota headroom, and qualified scale;
- encryption, backup encryption, residency, and deny-by-default policy;
- deterministic replay, typed refusal, evidence retention, clock integrity, and immutable change evidence;
- air-gapped CONSTRUCT with zero network and secret dependencies;
- prohibited-goal and losing-region regression coverage;
- explicit owned-or-authorized GymAct execution scope.

`qualify_fortune5()` consumes receipted metric observations. Missing evidence is `UNKNOWN`; invalid or
threshold-failing evidence is `REFUSED`; only complete passing evidence is `ALIVE`. The profile is an internal
executable readiness gate, not a claim of external certification.

Replay is also fail-closed: `admit_replay()` requires an exact structural signature plus matching ontology
version, provider-semantics version, invariant-set digest, and satisfied invariants. A previously successful
replay class does not retain standing across semantic drift.

The 80/20 adversarial strategy is represented by `minimum_impact_coverage()`, which selects the smallest
deterministic prefix of observed consequence classes needed to reach a requested impact-coverage threshold.
Pareto skew is measured from evidence rather than assumed.

## Current executable slice

The Rust runtime (`src/lib.rs` and the modules it declares) implements:

- backward goal-to-vulnerability derivation with minimal-condition reduction (`src/castle.rs`);
- dependency impact closure and counterfactual compromise CONSTRUCT;
- planner interface and deterministic ensemble fanout/selection;
- causal partial-order compilation from transition witnesses;
- precompiled structural vulnerability matching;
- public reversible `configs/CONSTRUCT` policy with cryptographically fenced authority;
- BLAKE3 parent receipts for O*, config, ontology, and process;
- signed subject/authority/bounds/replay-bound CONSTRUCT capability manufacture;
- fail-closed trusted-origin admission with no unreceipted DO fallback;
- transition-specific GymAct permits and exact process/bounds revalidation at actuation;
- OCEL v2-shaped object/event evidence carrying construct provenance (`src/receipt_ocel.rs`);
- receipted DO output chained to the admitted CONSTRUCT digest;
- zero-day capability observations as dependency-graph mutations;
- 40-control Fortune-5 readiness qualification from receipted observations;
- replay invalidation on structural, ontology, provider-semantics, or invariant drift;
- empirical Pareto consequence-coverage selection;
- receipted evidence admission with BLAKE3 payload/DAG verification against a trust root;
- dual independent-assurance Fortune-5 board qualification across enterprise and CASTLE domains;
- fail-closed failure-semantics gating for degraded/local-capability actuation modes;
- materiality, ICFR-scope, and segregation-of-duty governance checks;
- receipted board package assembly with evidence digest and control-count binding.

Beyond the kernel, the tree carries these product slices:

- `src/payments/` - the SA2A payments kernel and `castle payments` CLI (release line
  `castle::payments::VERSION` = `26.9.29`): internal-ledger and ISO 20022 rail paths, claims state machine,
  screening, durable nonce and BRCE journaling. Documentation: `docs/payments/PAYMENTS.md`.
- `src/sa2a_security/` and `src/sa2a/` - SA2A prepared effects, threshold certificates, key registry with
  epochs/revocation, Ed25519 / ML-DSA / SLH-DSA signatures; verification confers no actuation authority.
- `src/security_universe/` - federated cybersecurity universe catalog, tools, admission and tests
  (`docs/SECURITY_UNIVERSE.md`, `docs/SECURITY_UNIVERSE_GENERATED.md`).
- `src/reference_stack/` - RFC reference-stack consumer projection (FIBO payments alignment, Beam4PM feedback).
- `src/publish/` - deterministic public mint for LinkedIn carousel/post/newsletter behind an anonymize court
  and brand floors (`src/publish/README.md`).
- `src/deletion/` - first-party 45-day data-deletion receipt tracker (CASTLE-SPEC-26.11.20).
- `src/negative_evidence.rs` - absence-of-evidence ledger; `src/trust_chain.rs` - castle to affidavit chain bridge.
- `src/operation_envelope.rs` - product-intent envelope; runtime composition belongs to XaaS.
- `src/v26_8_18/` - airgap, BRCE, chaos, crypto, DfCM, evidence, protocol, replication, runtime and topology
  modules; `RELEASE_VERSION` lives in `src/v26_8_18/mod.rs`.

## Build, test, and CLI

Requirements from `Cargo.toml`: `rust-version = "1.85"`, edition 2021. The crate depends on `blake3`,
`ed25519-dalek`, `ml-dsa`, `slh-dsa`, `sha2`, `serde`/`serde_json`, `async-trait`, `tokio`, `clap-noun-verb`
(pinned `=26.7.4`), `linkme`, and `toml`. A `[dev-dependencies]` path entry points at `../chicago-tdd-tools`,
so that sibling checkout must exist for the Rust test suite. `[lints]` are warn-only (`clippy::all`/`pedantic`/
`nursery`, `unsafe_code = "warn"`).

Commands, from `Cargo.toml`, `package.json` scripts, and `paas/mix.exs` aliases:

| Command | What it does |
|---|---|
| `cargo build --bin castle` | Compile the library and the `castle` CLI |
| `cargo test` | Run the Rust suite (lib proptests plus `tests/*.rs`) |
| `cargo test <name>` | Run one test by substring, e.g. `cargo test dfcm_derives` |
| `cargo clippy` | Advisory lints only; never fails the build |
| `npm test` | Node >= 22: `node --experimental-strip-types --test test/*.test.ts` |
| `mix setup` | In `paas/`: fetch deps |
| `mix verify` | In `paas/`: format check, compile with warnings as errors, test |

`tests/payments_iso20022_official.rs` needs the version-pinned ISO 20022 XSDs, which are not committed;
fetch them per `fixtures/payments/iso20022/xsd/PINS.json` and point `CASTLE_ISO20022_XSD_DIR` at the directory
(`docs/payments/PAYMENTS.md`). A few `tests/castle.rs` cases are `#[ignore]`-gated on a local Docker daemon,
a `kind` cluster, or the `gymact` CLI. `ops/BLOCKED.md` records host-only blockers and their operator fixes;
its subject line names `HEAD dbb8a96`, earlier than the current HEAD, so re-check before relying on its counts.

CI (`.github/workflows/ci.yml`) builds all targets, tests, and runs clippy in advisory mode over the root crate
(the workflow uses `--workspace`, but `Cargo.toml` declares no `[workspace]` and `crates/castle-ggen-rdf` keeps
its own `Cargo.lock`, so only the root crate is exercised). `Dockerfile` is a multi-stage build of the CLI on
`rust:1.97-slim-bookworm` with a non-root runtime user; `load-castle-image.sh` builds `castle:local` and loads
it into a `kind` node.

### `castle` CLI

A `castle` binary exposes the library over a noun-verb CLI, built on the ecosystem's own
`clap-noun-verb` / `clap-noun-verb-macros` / `linkme` crates. `src/bin/castle/main.rs` hands off to
`clap_noun_verb::run()`. Routes in `src/bin/castle/verbs/routes.rs` and `src/bin/castle/verbs/*_routes.rs` are
thin `#[verb("verb", "noun")]` wrappers (for example `#[verb("verify", "dfcm")]` at `routes.rs:92`); all
behavior lives in the sibling `*_handlers.rs` files, which call straight into the `castle` library. On failure
the CLI prints a JSON envelope on stdout (`src/bin/castle/main.rs`): exit 2 for a typed `REFUSED:`/`BLOCKED:`
result, 3 for non-settled standing, 1 for anything else.

Nouns registered at HEAD (`git grep -n '#\[verb(' HEAD -- src/bin/castle/verbs`: 41 registrations - 23 in
`routes.rs`, 9 in `payments_routes.rs`, 4 in `castle_261120_routes.rs`, 3 in `evidence_routes.rs`, 2 in
`deletion_routes.rs`):

| Noun | Verbs |
|---|---|
| `fortune5` | `requirements`, `qualify` |
| `replay` | `admit` |
| `impact` | `coverage` |
| `inventory` | `components`, `goals` |
| `deployment` | `qualify`, `adapters`, `bind-policy` |
| `release` | `info` |
| `protocol` | `mcp`, `a2a`, `dispatch` |
| `construct` | `manufacture` |
| `do` | `execute` |
| `crypto` | `capabilities` |
| `chaos` | `qualify` |
| `live-check` | `plan`, `run`, `qualify` |
| `replication` | `admit` |
| `dfcm` | `verify`, `qualify` |
| `payments` | `prepare`, `execute`, `reconcile`, `recover`, `explain`, `rail-submit`, `finalize`, `replay`, `receipt` |
| `evidence` | `verify`, `negation-ingest`, `negation-status` |
| `deletion` | `info`, `open` |
| `publish` | `run`, `carousel`, `post`, `newsletter` |

Examples (the binary is at `./target/debug/castle` after a debug build). In order: list the 40
generated Fortune-5 controls; qualify a subject from a receipted evidence JSON file; check replay admission
for a manifest/subject signature; select the minimal Pareto-coverage prefix of adversarial impact classes;
inspect the marketplace-generated component/goal inventory; inspect release identity.

```bash
castle --help
castle fortune5 requirements
castle fortune5 qualify --subject <subject> --evidence-path evidence.json \
  --now-epoch-ms <epoch-ms> --max-evidence-age-ms <ms>
castle replay admit --replay-class-id <id> --structural-signature <64-hex> \
  --ontology-version <v> --provider-semantics-version <v> \
  --invariant-set-digest <64-hex> --process-digest <64-hex> [--invariants-hold]
castle impact coverage --classes-path classes.json --target-coverage-bps 8000
castle inventory components
castle inventory goals
castle release info
```

The CLI tests pass `--format json` to the subcommands they exercise (`git grep -n -- '--format' HEAD -- tests`;
`tests/cli_fortune5.rs`, `tests/cli_payments.rs`, `tests/cli_v26_8_18.rs` and others). The flag is defined by
the pinned `clap-noun-verb` crate, not by anything under `src/bin/` (no `--format` literal there at HEAD); the
26.7.4 source is not in this checkout, so the full list of format values is not re-derived here.
`tests/cli_fortune5.rs` and `tests/cli_replay_impact_inventory.rs` exercise the real compiled binary as a
subprocess - no mocking of the CLI layer.

## Documentation pointers

- `CLAUDE.md` - architecture notes: generated vs. runtime code, the two receipt chains, pipeline order,
  epistemic-class discipline.
- `AGENTS.md` - agent operating contract (preserve, fence, calculus; evidence vocabulary; publish rules).
- `VISION.md` - what is implemented today versus the 2030 target; its "today" snapshot is dated 2026-08-15.
- `CHANGELOG.md` - Keep-a-Changelog with CalVer tags (`YY.MM.DD+dfcm.N`).
- `docs/WBPR_CASTLE_BOARD_V26_9_28.md` - board-facing product contract.
- `docs/payments/PAYMENTS.md` and `docs/payments/RELEASE_v26.9.29.md` - payments lifecycle, claim state
  machine, invariants, ISO 20022 projection and pinned-XSD conformance testing.
- `docs/FORTUNE5_REQUIREMENTS.md`, `docs/GENERATED_ARCHITECTURE.md` - human-readable projections of the pack.
- `docs/SECURITY_UNIVERSE.md`, `docs/SECURITY_UNIVERSE_GENERATED.md`, `docs/GGEN_RDF_CONTROL_PLANE.md`,
  `docs/OSTAR_DFCM_FENCE.md`, `docs/sa2a/` - security universe, RDF control plane, OSTAR fence, SA2A trust.
- `docs/sjira/v26.9.28/` - governing semantic-Jira graph, repository registry, and court queries.
- `docs/reference/generated/` - code-surface reference (per-module item tables, how-to and explanation
  skeletons from `doc-hdit scaffold`); `docs/reference/generated/README.md` carries the regen command.
- `docs/REVIEW_2026-09-28.md` - the 2026-09-28 Los Angeles task-window review ledger.

A2A v1.0 agent card: `.well-known/agent-card.json` - descriptive capability
discovery; grants no authority. Generated, not hand-authored: regenerate with
`python3 scripts/gen_agent_card.py` (reads `#[verb]` registrations from `src/bin/castle/verbs/routes.rs`
only, plus the package version from `Cargo.toml`; the other `*_routes.rs` files are not scanned).
Repeated runs are byte-identical: two in-memory runs of the HEAD script over the HEAD `routes.rs` and
`Cargo.toml` blobs produced the same 3,550-byte text, equal to the committed `.well-known/agent-card.json`.

## Ecosystem interoperability

The current release deployment manifest is `configs/fortune5-v26.10.8+dfcm.1.json`
(release `26.10.8+dfcm.1`, matching `RELEASE_VERSION` in `src/v26_8_18/mod.rs`).
The September 28 Los Angeles task-window review remains bound in the archived
manifest `configs/ecosystem-v26.9.28.json` with the complete 66-PR task-window
ledger in `docs/REVIEW_2026-09-28.md`. The selected semantic source is the immutable `ggen-marketplace@v26.9.29`
CASTLE pack; exact release/merge SHAs are part of the manifest rather than inferred from version labels.

`src/v26_9_28` adds admission courts for the capabilities that became available across the fleet during the
review window:

- exact-SHA, exact-subject, resource-bounded external evidence;
- multi-runtime portable-WASM agreement;
- independent plan verification so a planner cannot grade itself;
- FOND/TLA+ differential agreement with counterexample refusal;
- edge-local provider recovery that excludes failed edges without converting recovery into authority.

These integrations are upstream evidence and compute surfaces only. GraphLaw, Affidavit, wasm4pm, DSPy-WASM,
AutoFDE-Lab, AshA2A, AshPPlan, Ferroplan, Beam4PM, AshR2RML, XaaS, ggen, and ggen-marketplace do not receive
ambient CASTLE actuation authority. `CONSTRUCT != DO` remains unchanged: consequential execution still requires
CASTLE's opaque `ConstructAdmission` (sealed in-crate; **not** on the AshA2A.CommandBus / gymact `BRCEBroker`
product wire) -> in-crate `GymActAdapter` DO -> OCEL/receipt. Cross-repo `ConstructAdmission` to BRCE is
DOC-ONLY / aspirational.

The strongest same-day runtime composition is `AshPPlan -> AshA2A -> GymAct/Beam4PM/XaaS`: planner ownership
stays separate, AshA2A owns portable recovery/consequence semantics, and consumers preserve rather than
re-derive the decision. CASTLE admits that chain only as bounded evidence/compute semantics.

The marketplace pack also carries the generator rules for `src/security_sources_generated.rs`,
`src/security_tools_generated.rs`, and `src/security_core_generated.rs`. At HEAD those three outputs are
materialized in-tree and listed in `ggen.toml`; like the other generated files they are pack-owned and carry
a "Do not hand-edit" header.

## Repository status

| Item | Value | How it was derived |
|---|---|---|
| As-of commit | `78b3e26` (`78b3e26130da974d7b6c3b5ed536702da89bbaf7`) | `git -C /Users/sac/castle rev-parse HEAD` |
| Branch | `main` | `git -C /Users/sac/castle branch --show-current` |
| Primary language | Rust | `git ls-tree -r --name-only HEAD \| rg '\.rs$' \| xargs -I{} git show HEAD:{} \| wc -l` = 47,366; next is TypeScript, `.ts` = 4,367 by the same command |
| Active source lines | 47,366 `.rs` lines across 195 tracked `.rs` files (79 of them `tests/*.rs`); 389 tracked files in total; `src/` alone 31,572 and `tests/` alone 14,995 `.rs` lines | same command; `git ls-tree -r --name-only HEAD \| rg '\.rs$' \| wc -l` = 195; `rg '^tests/.*\.rs$' \| wc -l` = 79; `git ls-tree -r --name-only HEAD \| wc -l` = 389; same line command with `^src/.*\.rs$` and `^tests/.*\.rs$` |
| Other source lines | Elixir `.ex` 985, `.exs` 335; Python 298; Turtle 1,111; shell 128 | same line command per extension (`\.ex$`, `\.exs$`, `\.py$`, `\.ttl$`, `\.sh$`) |
| Test files | 79 Rust integration tests, 6 Node tests | `git ls-tree -r --name-only HEAD \| rg '^tests/.*\.rs$' \| wc -l`; `rg '^test/.*\.test\.ts$' \| wc -l` |
| Last commit | 2026-12-05T21:53:26-08:00 | `git -C /Users/sac/castle log -1 --format=%cI` |
| README last changed | 2026-11-21 (`a652666`) | `git -C /Users/sac/castle log -1 --format='%cI %h' -- README.md` |
| Status | active | last commit is 3 days before the 2026-12-08 sweep date; five commits on 2026-12-05 alone (`git log -5 --format=%cI`) |

Status evidence: the most recent commits are 2026-12-05 (`78b3e26` "chore: preserve in-flight work (sweep
2026-12-05)", preceded the same day by `331a652`, `45ef3d3`, `3446073`, `d28df84`), well inside the 30-day
window. The README itself predates those commits by two weeks, which is why the sections above re-derive their
facts from the tree rather than from the prior text.
