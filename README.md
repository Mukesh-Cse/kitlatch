# KitLatch

**Six correct parts. Two wrong pockets.** KitLatch checks the labels in an assembly tray against a position-specific recipe. It catches a pair of exchanged bearings that a parts count would miss.

**Current release · Phase 1 of 7**

A local Rust library and axum HTTP service evaluate three sets of readings. A match is evidence for an operator. This release cannot confirm a kit, control a machine or change inventory.

[Run locally](#run-locally) · [API](docs/api.md) · [Architecture](docs/architecture.md) · [Print the bench kit](docs/print/bench.pdf) · [Roadmap](docs/roadmap.md)

![Proposed desktop screen. A2 shows the shielded bearing and B2 the sealed bearing. Both are marked as mismatches.](docs/design/swapped.svg)

*Design study for a future egui client. Label readings come from the [actual swapped response](docs/responses/swapped.json). Station controls and timestamps are illustrative.*

## The failure in one minute

The pump kit at this bench has a sealed **6202-2RS** in A2 and a shielded **6202-ZZ** in B2. Workers pick by position. Swap those two bags and both the item count and the list of SKUs still agree with the order.

| Pocket | Expected | Observed in all three frames | Result |
|---|---|---|---|
| A2 | 6202-2RS | 6202-ZZ | Mismatch |
| B2 | 6202-ZZ | 6202-2RS | Mismatch |
| Four other pockets | Their own codes | Their own codes | Match |

KitLatch reports a **hold** with a possible A2/B2 swap. A missing or unstable reading also holds the tray. A two-out-of-three vote cannot clear a pocket. The software checks labels only. Correct labels can still be attached to incorrect parts.

## Run locally

Install [stable Rust with Cargo](https://www.rust-lang.org/tools/install) and a platform linker. Use a shell in the repository root. The code targets Rust 2024 edition. Use the committed lockfile. No database, broker, API key, Python environment or physical device is required for the Rust service.

```sh
cargo test --locked
cargo run --locked
```

The service binds to `127.0.0.1:3100`. In a second terminal in the same folder, run the following.

```sh
curl -i http://127.0.0.1:3100/healthz
curl -sS -H 'Content-Type: application/json' \
  --data-binary @fixtures/swapped.json \
  http://127.0.0.1:3100/v1/assessments
```

Expect HTTP 204 for health and HTTP 200 for a valid assessment. The second response includes the following summary, followed by all six slots in the [full response](docs/responses/swapped.json).

```json
{
  "outcome": "hold",
  "counts": { "matched": 4, "mismatched": 2, "uncertain": 0 },
  "possible_swap": ["A2", "B2"]
}
```

Try replacing the filename with `corrected.json`, `unreadable.json`, `unstable.json` or `invalid-duplicate.json`. Inspect the readings in the responses. Use Ctrl+C to stop the server. If port 3100 is occupied, set `KITLATCH_PORT` in the process environment and change the curl URL. See [.env.example](.env.example). No dotenv file is automatically loaded.

This is an unauthenticated, stateless preview for local experiments with synthetic data. Never expose it publicly or use it for production decisions. The supplied recipe and observations are both caller controlled.

## How to verify it

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
python3 scripts/check_http.py
```

The last command uses only the Python standard library. It launches the actual release binary, checks liveness and five fixture responses, then shuts down. Run it from a normal Cargo target directory. An optional [OpenCV asset test](docs/print/README.md) checks that the printable mat and cards decode correctly from a PDF.

One integration test makes every permutation of the six distinct labels and submits all 720 layouts through the router. Exactly one matches. The 719 other arrangements hold. Only the 15 possible single-pair exchanges receive a swap hint. This is exhaustive for that synthetic layout, and says nothing about a live camera's accuracy.

For a repeatable, single-client experiment, run `python3 scripts/check_http.py --timings` after the release build. See the [local timing method and three recorded runs](docs/quality.md#a-local-timing-baseline).

## Scope and next milestone

| Built and tested locally | Later work |
|---|---|
| Typed six-pocket Rust policy, three-read evidence, strict request validation | PostgreSQL/sqlx recipes, kit state, transactions and receipts |
| Loopback axum service, OpenAPI 3.1, examples and regression tests | MQTT delivery, Python camera integration and measured optical performance |
| Printable registration mat and QR cards, digital decoding check | Native egui station, authenticated operator workflow, optional constrained voice help |

**Next change** · Publish an immutable six-pocket recipe through sqlx. Test a five-slot failure, a successful six-slot round trip and a forbidden edit before adding any write route. [Follow Phase 2](docs/roadmap.md#first-small-change-after-phase-1).

## Repository guide

```text
kitlatch/
├── .github/workflows/ci.yml   Rust and live HTTP checks
├── .env.example               Local port only
├── Cargo.toml, Cargo.lock     One Rust package and pinned resolution
├── src/
│   ├── domain.rs              Slot, SKU, comparison and unit tests
│   ├── http.rs                Routes, status mapping and body limit
│   ├── http/input.rs          Strict named-object decoding
│   ├── lib.rs                 Library entry point
│   └── main.rs                Loopback listener and shutdown
├── tests/assessment_api.rs    In-process HTTP and permutation tests
├── fixtures/                  Hand-inspectable synthetic requests
├── scripts/                   Process checks and optional print verification
└── docs/
    ├── design/, diagrams/     Proposed UI, system and data diagrams
    ├── print/                 Printable bench and optical specification
    ├── responses/             Captured JSON from the compiled service
    └── openapi.yaml           Implemented API contract
```

Add the sqlx adapter and migrations when Phase 2 starts, the broker adapter in Phase 3 and the Python station in Phase 4. Introduce a Rust workspace only when a second binary needs shared code. No placeholder services are required.

## Design notes

- [Business case, seven features and assumptions](docs/product.md)
- [System architecture, state model and database relationships](docs/architecture.md)
- [Implemented HTTP API](docs/api.md) and [machine-readable OpenAPI](docs/openapi.yaml)
- [Proposed persistent HTTP and MQTT contracts](docs/protocol.md)
- [Desktop interaction, accessibility and screenshot checklist](docs/desktop.md)
- [Camera and voice boundaries](docs/vision-voice.md)
- [Tests, failure scenarios and evaluation design](docs/quality.md)
- [Local operation and planned staging deployment](docs/operations.md)
- [Seven implementation phases with acceptance criteria](docs/roadmap.md)

## Provenance

The Phase 1 starter and design materials were created with AI assistance. The synthetic fixture and test results are reproducible locally. Any future hardware, usability or deployment claim should carry its own evidence.
