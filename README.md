# KitLatch · Right parts, wrong pockets

**KitLatch tells operators which pockets of an assembly tray to recheck before handoff.**

Swap the sealed bearing in A2 with the shielded one in B2. Every part number and quantity still checks out. An assembler following the work instructions now picks the wrong bearing.

**Local Rust API · v0.1.0** · [See the replay](docs/diagrams/replay.png) · [Run locally](#run-locally) · [Print the tray](docs/print/bench.pdf)

![The swapped tray has 6202-ZZ in A2 and 6202-2RS in B2. Restoring those two labels produces six matches.](docs/diagrams/swap.svg)

*Two API results from synthetic label readings · [Swapped](docs/responses/swapped.json) → [Corrected](docs/responses/corrected.json)*

## Six labels. 720 layouts. One match.

**All 720 layouts passed the parts list. KitLatch flagged 719 for review.**

When workers pick by position, **the pocket is part of the instruction**. Our [replay](scripts/replay.py) checks part numbers and quantities for every arrangement of [six distinct labels](fixtures/corrected.json), then sends each layout to the Rust API with three identical sets of readings.

| Layouts | List | KitLatch |
|---|---|---|
| 1 correct | Pass | All six pockets match |
| 15 pair swaps | All pass | 15 holds, all pairs identified |
| 704 with 3–6 misplaced | All pass | 704 holds, no swap hints |

These results cover one synthetic recipe. Camera accuracy and factory error rates are unmeasured.

<details>
<summary><strong>See the terminal replay, tests and timings</strong></summary>

![Terminal output from the local replay. All 720 layouts pass the list check, one matches by position, 719 hold and 15 get a swap hint. All 18 omissions and 90 conflicting readings also hold.](docs/diagrams/replay.png)

Each row groups layouts by the number of misplaced labels. Moving one label in a permutation necessarily displaces another.

| Check | Result |
|---|---|
| [Rust policy](src/domain.rs) and [router](tests/assessment_api.rs) | 2 unit tests and 14 router tests passed. They cover 27 combinations of expected, different and absent readings for one pocket, all 720 layouts, repeated part numbers and invalid inputs. |
| [Release binary](scripts/check_http.py) | Health returned 204. All five HTTP responses matched the [saved examples](docs/api.md#complete-worked-examples), including the rejected duplicate. |
| [Three recorded runs](docs/quality.md#a-local-timing-baseline) | 4,000 sequential requests per run. Median 0.254–0.404 ms, p95 0.788–2.501 ms. One warm loopback connection per run, excluding capture, storage, TLS and concurrent users. |
| [Printable kit](docs/print/README.md#verify-the-asset-locally) | OpenCV verified four registration marks and six QR codes on PDF renders at 96, 150 and 300 dpi. Physical capture still needs testing. |

</details>

## Follow the two bearings

1. **Find the pair.** In the [swapped tray](fixtures/swapped.json), A2 reads `6202-ZZ` three times but expects `6202-2RS`. B2 shows the reverse. KitLatch suggests the pair only when every other pocket matches.
2. **Check both bags.** Restoring the [correct layout](fixtures/corrected.json) changes `hold` to `matched`. A person still needs to check the contents. The wrong part can carry the right label.
3. **Remove one reading.** KitLatch reports [`unreadable`](docs/responses/unreadable.json). If all three are present but one differs, it reports [`unstable`](docs/responses/unstable.json). Neither proves a part is missing.

**The cost of caution.** We changed one reading on a correct tray in 108 ways (18 omissions, 90 substitutions). KitLatch held **all 108**. A majority vote would pass every case because the other two readings still agreed.

**[Try it on paper](docs/print/README.md).** Swap the two middle cards. Ask someone to count the parts, then pick the sealed bearing from A2.

## How it works

The API takes a JSON recipe mapping each pocket to a part number, plus three sets of label readings (frames).

```mermaid
flowchart LR
    A["Recipe + 3 frames"] --> B["axum + Serde<br/>Validate input"]
    B -->|Valid| C["Rust policy<br/>Compare by pocket"]
    B -->|Invalid| E["HTTP error"]
    C -->|Six matches| M["matched"]
    C -->|Any exception| H["hold + reasons"]
    style M fill:#DCF2E9,stroke:#006C5D,color:#064C42,stroke-width:2px
    style H fill:#FFEBDA,stroke:#A4390B,color:#842B08,stroke-width:2px
```

[Tokio and axum](src/main.rs) serve local HTTP. [Serde](src/http/input.rs) enforces named fields. The [Rust policy](src/domain.rs) compares by pocket ID regardless of list order. It reports an observed code only when all three readings agree, and returns the evidence for every pocket.

<details>
<summary><strong>Why a hold returns 200 and a duplicate returns 422</strong></summary>

A hold is a successful inspection with evidence to review. A [repeated pocket](docs/responses/invalid-duplicate.json) makes the input ambiguous, so KitLatch rejects the request before one value can silently replace another.

During development, a valid JSON request with a fourth frame [incorrectly returned 400](docs/api.md#failure-analysis-from-development). Checking syntax before the schema now distinguishes malformed JSON (400) from an invalid shape (422). That costs a second pass over at most 16 KiB.

[HTTP routes](src/http.rs) · [API and errors](docs/api.md) · [OpenAPI 3.1](docs/openapi.yaml)

</details>

<details>
<summary><strong>Repository guide</strong></summary>

| Where | What to inspect |
|---|---|
| [Cargo.toml](Cargo.toml) · [Cargo.lock](Cargo.lock) | One Rust 2024 package with locked dependencies |
| [Library](src/lib.rs) · [Policy](src/domain.rs) | Pure comparison, evidence, uncertainty and swap detection |
| [Listener](src/main.rs) · [Routes](src/http.rs) · [Decoder](src/http/input.rs) | IPv4 loopback, shutdown, body limit and strict request validation |
| [Tests](tests/assessment_api.rs) · [Scripts](scripts/) | In-process checks, live replay, timings and digital print verification |
| [Requests](fixtures/) · [Responses](docs/responses/) | Synthetic inputs paired with output from the compiled service |

Phase 1 uses one binary. The [roadmap](docs/roadmap.md) adds storage, messaging and the camera separately. A Cargo workspace becomes useful when a second Rust binary needs shared code.

</details>

## Run locally

Use [stable Rust with Cargo](https://rustup.rs/) and a platform linker. No camera, database or API key is required.

```sh
git clone https://github.com/Mukesh-Cse/kitlatch.git
cd kitlatch
cargo run --release --locked
```

In a second terminal at the repository root, replay **all 828 requests** with the Python 3 standard library.

```sh
python3 scripts/replay.py
```

<details>
<summary><strong>Send one tray with curl and inspect the JSON</strong></summary>

```sh
curl -i http://127.0.0.1:3100/healthz
curl -sS -H 'Content-Type: application/json' \
  --data-binary @fixtures/swapped.json \
  http://127.0.0.1:3100/v1/assessments
```

Expect 204 for health and 200 for the assessment. The [full response](docs/responses/swapped.json) adds six pockets of evidence to this excerpt.

```json
{
  "outcome": "hold",
  "counts": {
    "matched": 4,
    "mismatched": 2,
    "uncertain": 0
  },
  "possible_swap": ["A2", "B2"]
}
```

Replace `swapped.json` with `corrected.json`, `unreadable.json`, `unstable.json` or `invalid-duplicate.json`. [Compare the five results](docs/api.md#complete-worked-examples).

</details>

<details>
<summary><strong>Change the port or reproduce CI</strong></summary>

Export [`KITLATCH_PORT`](.env.example) in both terminals and update the curl URL if 3100 is busy. The process does not load `.env` files.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
python3 scripts/check_http.py
python3 scripts/check_http.py --timings
```

[GitHub Actions](https://github.com/Mukesh-Cse/kitlatch/actions/workflows/ci.yml) runs the first five [checks](.github/workflows/ci.yml). Both Python commands start a separate release process from Cargo's default target directory and shut it down. The timing run is optional.

</details>

Stop with Ctrl+C. **Keep the prototype local.** The stateless API trusts caller-supplied data. It has no authentication, sign-off or inventory writes. Use synthetic data only.

## Would it save time on a shift?

Catching a swap before assembly could prevent rework. Extra holds could erase that benefit. A [planned trial](docs/quality.md#vision-experiment) will compare a parts list, one frame and three frames on **120 attempts across four sessions**. Track false matches, unnecessary holds, correction time, p95 capture latency and failed captures.

**Next build.** [Pin recipe revisions](docs/roadmap.md#first-small-change-after-phase-1) in PostgreSQL with sqlx. Tie MQTT captures to station and scan IDs so an old match cannot clear a new hold. Add a camera and [egui review screen](docs/desktop.md). [Test 1, 5 and 20 stations](docs/quality.md#performance-and-release-gates) before expanding.

[Product brief](docs/product.md) · [System and data model](docs/architecture.md) · [Station protocol](docs/protocol.md) · [Camera and optional voice](docs/vision-voice.md) · [Operations](docs/operations.md) · [Roadmap](docs/roadmap.md)

Project by [Mukesh](https://github.com/Mukesh-Cse). The Phase 1 starter and design materials were created with AI assistance.
