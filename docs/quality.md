# Quality and evaluation

## Repeatable checks today

Run from the repository root with a stable Rust toolchain, rustfmt, Clippy and Python 3 for the optional external process check.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
python3 scripts/check_http.py
```

[CI](../.github/workflows/ci.yml) runs those steps on pushes and pull requests. The smoke check starts a release binary using a temporary local port, checks health, sends the five fixtures and compares their full JSON responses with the saved examples. It stops the process afterwards. The [separate print test](print/README.md) is optional and needs OpenCV and Poppler.

| Evidence | What it establishes | What it cannot establish |
|---|---|---|
| Two domain tests | The 27 combinations of matching, other and absent reads at a slot follow the policy. SKU length and character rules are explicit. | Independence or accuracy of camera reads |
| Fourteen router tests | Status codes, strict object shape, duplicate keys and slots, request bounds, evidence order, repeated SKUs, swap handling and absence of a confirmation operation | Authentication, persistence or crash recovery |
| All 720 permutations of a six-distinct-SKU recipe, within one router test | One arrangement matches. The other 719 hold, including 15 exact pair exchanges. These outcomes follow from the known inputs. | A general warehouse error rate. Identical SKUs and inaccurate detections change the problem. |
| Five real HTTP examples | The actual compiled process, network boundary and documentation agree | Behavior of a public or production service |
| Digital print check | Four marker positions and six QR values decode at three raster resolutions | Live machine vision performance |

Useful review commands include `cargo test --locked all_720`, `cargo test --locked reject_unsupported` and `cargo test --locked two_matching_frames`. For a bug report preserve the smallest synthetic input, exact command, code revision, observed output and expected behavior. Add a failing test, explain the root cause, make the smallest fix and rerun the whole suite. [An example](api.md#failure-analysis-from-development) documents the four-frame issue.

## A local timing baseline

After a release build, run `python3 scripts/check_http.py --timings`. This starts a new loopback process, checks the five examples, opens one persistent HTTP/1.1 connection and cycles through the four valid fixtures equally. It checks every response and aborts on a mismatch. After 100 warm-up requests, it measures 4,000 sequential requests, timing from client send to receipt of the complete body. JSON comparisons and fixture reads happen outside the measured interval. Percentiles use the nearest rank.

| Local run | Requests measured | p50 | p95 |
|---|---:|---:|---:|
| 1 | 4,000 | 0.254 ms | 0.788 ms |
| 2 | 4,000 | 0.304 ms | 1.634 ms |
| 3 | 4,000 | 0.404 ms | 2.501 ms |

Measured on Linux x86-64 in a shared Cloud workspace with three visible virtual CPUs and a two-CPU quota. The host reported an AMD EPYC 7763. The service used Rust 1.101.0, a release build of the Phase 1 engine and a current-thread Tokio runtime. The client used Python 3.12.14. All 12,000 measured responses matched the saved examples.

The variation between runs is worth preserving. The measurements include client overhead, operating system scheduling and local HTTP. They exclude TLS, competing clients, persistence, the broker, the camera and rendering. Treat this as a reproducible baseline, never as a throughput or factory latency guarantee. An isolated comparison would be required to attribute a change to an optimization.

## Ethical portfolio evidence

Use an authorship note for assisted work. Distinguish borrowed ideas, starter code, original implementation and results you can reproduce. Do not equate an enabled workflow with a passing hosted build. Never imply that a static mockup is an application screenshot or that a replay is a live camera.

## Future acceptance matrix

Implement each row alongside the code it exercises. Use real PostgreSQL and a real isolated MQTT broker in integration tests. Test doubles are appropriate for pure time/command paths when clearly scoped. Do not use in-memory substitutes to prove locks, durable recovery or broker permissions.

| Failure exercise | Required invariant and evidence |
|---|---|
| Publish an incomplete recipe, repeat the same slot, then attempt editing a published one | No incomplete publication or mutation. Pin a kit and verify it still reports the old revision. |
| Two operators open one station or confirm simultaneously | Exactly one active kit per station and at most one receipt per kit. Collect both responses and actual row counts. |
| Hold the kit lock until just after expiry | The waiting transaction observes current database time after the lock. A previously valid match is refused. Also test equality at the boundary. |
| Start a rescan while the old dialog is open | If the rescan commits first, the old confirmation fails. If confirmation commits first, the terminal kit rejects the rescan. |
| Crash after command commit and before broker publish | The due scan survives. The lease expires and the same ID is dispatched. |
| Crash after consuming a result, both before and after commit | Redelivery creates exactly one stored result. No second accepted-result event or duplicate receipt. |
| Replay an earlier match after a newer hold | The latest attempt stays held. A different station cannot submit evidence for a valid ID. |
| Repeat an ID with changed readings | Preserve the first result. Record the conflict and block an open current kit until a fresh scan. |
| Disconnect during sign-off | Re-read authoritative state or retry the same key. No queued offline confirmation. |
| Deny station membership, expire a token, publish to a different camera topic | Deny access, do not disclose the other kit and verify no write. Redact credentials from all reports. |
| Cover a marker, put two tags in a pocket, move a label between frames | Fail registration or hold the ambiguous slot. Never guess which of two labels is correct. |
| Disable speech, pass a forbidden tool request, or return an old scan's answer | Inspection remains usable. No change to a kit and no stale advice. |
| Increase text size, remove the mouse, resize during a scan | Stable focus and orientation, readable values and a reachable primary action. |
| Restore a backup into isolated staging and restart | Reconcile receipts, memberships and recipe pins. Expire old pending attempts before reconnecting devices. |

## Vision experiment

**Question.** Does requiring three unanimous observations reduce false matches enough to justify the extra holds and delay?

1. Fix a development set and a held-out set by capture session, with different physical layouts, lighting and operators where feasible. Store the ground-truth pocket codes independently of the QR decoder. Annotate valid and misplaced trays separately from visibility. Keep all frames from one placement in the same partition.
2. As a tractable first pilot, target 120 held-out attempts over four sessions. Each includes 10 correct, 10 wrong including swaps and single substitutions, 5 correct but obscured, and 5 wrong but obscured. Keep registration failures in the counts. Record operator correction time separately. The sample size is a plan.
3. For each attempt compare a label multiset baseline, first-frame position checking and three-frame unanimity on the same captured burst. A missing read must not be silently excluded. Report paired disagreements by case. Freeze everything before scoring the holdout.
4. Calculate false-match rate as wrong trays assessed matched divided by **all physically wrong trays**. Calculate unnecessary-hold rate as correct trays that block progress, including timeouts and registration failures, divided by **all physically correct trays**. Also report uncertain-pocket rate, capture failure rate and human receipt errors separately. A hold can be an appropriate consequence of uncertainty.
5. Present raw fractions, session breakdown and uncertainty. With zero false matches in 60 independent wrong attempts the one-sided 95% upper bound is about 4.9%, computed as `1 - 0.05^(1/60)`. This is a hypothetical illustration, not observed performance. Correlated sessions weaken the independence assumption. Three frames with the same incorrectly printed tag can unanimously agree on a wrong answer.
6. Compare whole-frame decoding with rectification plus region decoding on the same machine and saved captures. Record p50/p95 including preprocessing, valid-read yield, bytes sent and peak memory. A smaller crop is useful only if it preserves errors within the agreed limits.

## Performance and release gates

Measure release binaries using recorded workloads. Start with one station, then 5 and 20 independent station IDs requesting a capture every five seconds. Run a short warm-up, then a 10-minute measured window. Record version, hardware, pool size, database size, concurrency, failures and raw samples. Use one clock for end-to-end timings. Include timeouts as separate failures. Do not hide them by reporting latency only for completed work.

Initial targets for a local bench are capture-to-visible-result p95 under two seconds, application label payloads under 16 KiB, and no duplicate confirmation under a repeatable concurrent race. These are proposed goals. If latency is high, separate camera decode, broker round trip, DB pool wait and GUI refresh before changing the architecture. Retain the simpler decoder if the crop optimization has no measured advantage.

For a repeatable test report include run ID, build, policy and decoder revisions, hardware, fixture provenance, split, denominators, counts, p50, p95, timeouts, identified failure cases and a shipping decision. Any false match, cross-station data leak or confirmation invariant failure requires investigation before a supervised trial.
