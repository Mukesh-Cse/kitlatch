# System design

**Status** | Target architecture. Phase 1 runs the Rust policy and a local axum adapter. No other service is needed to exercise it.

## Boundaries

![Target system. The native station uses the Rust service over HTTPS. Only that service writes PostgreSQL. MQTT links a vision worker. The optional voice path has read scope only.](diagrams/system.svg)

A single Rust service keeps the assessment, current attempt and confirmation under one policy. A small Python process owns the camera and its native dependencies. A separate native egui process renders the operator view. Each can fail without granting another process authority to confirm a kit.

| Boundary | Ownership and reason | Keep out |
|---|---|---|
| Rust domain | Validated six-pocket input, deterministic assessment, evidence and swap detection. A pure function can be tested without a process, clock or database. | Axum extractors, sqlx, MQTT packets, file I/O and model output. |
| Rust application | Authorize commands, obtain database time, load pinned recipe, handle deadlines, call the domain and commit audit records. | GUI state, audio, image decoding and arbitrary model-generated actions. |
| Adapters | axum and Serde for HTTP, sqlx for PostgreSQL, a Tokio task using rumqttc for MQTT. The scheduler uses durable scan rows. | Business rules in handlers and a second job database. |
| Operator station | egui with eframe on a desktop. A worker owns HTTP. Bounded channels carry typed view updates tagged with kit ID and version. | Direct DB/broker access, optimistic green states and blocking work in the draw loop. |
| Vision station | Python, OpenCV, an MQTT client and a fixed camera. The device sees only its task and visible labels. | Recipe, user credentials, authority to pronounce a match or writes to business data. |
| Optional voice | Local speech recognition and a tool-selecting LLM on the station. A read-only adapter fetches the latest authorized evidence. | SQL, arbitrary URLs, confirmation, changing a kit or treating generated text as evidence. |

**Why a modular service.** One confirmed kit is one database transaction. Splitting receipt, recipe and evidence into independently deployed services would introduce partial failure without helping a single bench. Start with one Cargo package. Extract a shared wire crate only when the second Rust binary exists.

## The domain contract

Slot order is A1, A2, A3, B1, B2, B3, regardless of input order. The pinned recipe gives exactly one SKU per slot. Each of three frames supplies at most one readable code per slot. The camera omits an ambiguous slot. An invalid payload cannot replace valid evidence.

1. If any reading is missing, classify that slot as `unreadable`. This takes precedence over disagreement.
2. With three readings, any disagreement means `unstable`. Never majority-vote an uncertain slot into a match.
3. Otherwise compare the single stable value with the expected SKU. The status is `match` or `mismatch`.
4. Only six matches yield `matched`. All other valid sets yield `hold`. Report a possible swap only for two exact inverse mismatches and four matches. Identical SKUs in multiple pockets are allowed.
5. The policy has no `confirmed` result. In Phase 1 both recipe and evidence come from the caller for exploration. In the persistent flow the caller cannot supply a recipe or a verdict to a confirmation endpoint.

## One attempt, from click to receipt

1. An operator opens a kit for an assigned station and a published recipe revision. PostgreSQL enforces one open kit per station. The client keeps its ETag.
2. A rescan takes the kit row lock and checks the ETag. In one transaction it supersedes any pending attempt, inserts a new pending scan with a random server ID, sets it as latest, increments the kit version and appends an audit entry. The old match immediately loses eligibility. A pending row is the durable instruction to capture.
3. A short query leases a due scan. Release the database lock before sending its ID, station and deadline to MQTT. Use QoS 1 without retention. A successful broker acknowledgement alone does not finish a scan. Retry the same ID until a result commits or the deadline passes.
4. The Python worker checks its station, captures three frames, decodes visible labels and sends a versioned observation. It knows neither the expected list nor the desired answer. Repeated commands reuse the original bytes for that ID.
5. The subscriber checks topic, envelope, size, expected station and identity. Take the kit lock before the scan lock. Check the first committed result before classifying a retry. Accept a new result only for the latest pending, unexpired attempt. A later conflicting packet invalidates a current open attempt without replacing its result. Derive the assessment using the stored recipe, insert the result, update state and version, and append an audit entry together. Acknowledge the delivery after commit. [Delivery rules](protocol.md) cover conflicts and poison messages.
6. The client polls conditionally while waiting and discards older versions. A hold shows the evidence and rescan action. A match invites the operator to compare the physical tray. A cached view can never authorize confirmation.
7. Confirmation must pass authorization, the current version, latest ID, result, freshness and kit state checks in the same transaction. Insert one receipt, close the kit and record the actor. Return the committed receipt. A lost response can be replayed using the same idempotency key.

### States and timing

| Presentation state | Authoritative condition | Next action |
|---|---|---|
| Awaiting scan | Open kit with no attempt | Request capture or cancel |
| Scanning | Latest scan pending and database time is before its deadline | Wait, supersede with a rescan, or cancel |
| Held | Latest accepted result is a hold | Inspect evidence, correct and rescan |
| Match for review | Latest accepted result is matched and database time is before its confirmation limit | Physically inspect, then confirm or rescan |
| Expired or failed | No timely result, conflicting packet for the current scan, device error or a match past its limit | Rescan. Keep old evidence visibly historical. |
| Confirmed or cancelled | Terminal kit state | View history only |

A disconnected client overlays **Offline** and disables writes. Unknown network status after a write is resolved by reading the current kit or replaying its original command key. Never queue offline confirmations. Eligibility expires at the exact boundary, even if a cleanup job has not run. Use PostgreSQL `clock_timestamp()` **after** acquiring locks. Transaction start time may predate a long lock wait.

## Data ownership

![Entity relationships for the target design. A station has role assignments and kits. A kit pins a recipe, has scans and at most one receipt.](diagrams/data.svg)

PostgreSQL owns durable state. Use sqlx migrations, parameterized queries, UTC `timestamptz` and an application role without DDL. Identifiers are UUIDs unless named otherwise. Use a single configured identity issuer. Store its opaque subject, not a person's contact details.

| Table | Keys, high-value columns and integrity rules |
|---|---|
| `station` | `id` PK, unique `code`, enabled flag. One authenticated capture device per station. |
| `station_role` | PK `(station_id, subject)`, station FK, role restricted to operator or reviewer. Recheck on each operation. |
| `recipe` | `id` PK, unique `(code, revision)`, `published_at`. Only publish after validating the six slots in a single transaction. Disallow edits to published rows and their children. |
| `recipe_slot` | PK `(recipe_id, slot)`, recipe FK, checked slot and SKU, display name. Different slots may share a SKU. |
| `kit` | `id` PK, FKs to station and published recipe, unique external reference, state, positive `version`, nullable `latest_scan_id`, timestamps. Unique partial index on station where state is open. Composite FK `(id, latest_scan_id)` to `scan(kit_id,id)` prevents a foreign latest scan. |
| `scan` | `id` PK, `kit_id` FK, unique `(kit_id,id)`, request actor, state, `issued_at`, `deadline_at`, `confirm_until`, `next_attempt_at`, lease and attempt count. At most one pending scan per kit via a partial unique index. |
| `scan_result` | `scan_id` PK and FK via `(kit_id,scan_id)` to scan, unique `(kit_id,scan_id)`, bounded normalized readings JSONB, decoder and policy revisions, outcome, assessment JSONB, receive time. One immutable result per accepted scan. |
| `confirmation` | `kit_id` PK, unique scan ID, composite FK `(kit_id,scan_id)` to scan_result, actor and database time. Insert only through the confirmation transaction. A foreign key alone cannot prove freshness. |
| `audit_entry` | Monotonic ID PK, kit FK, optional same-kit scan FK, actor type and opaque ID, event type, version and timestamp. Append only for runtime roles. Do not copy raw broker payloads or personal data into logs. |
| `request_key` | PK `(subject, key)`, normalized route, body and precondition fingerprint, kit FK, status, response and expiry. Short-lived replay record committed with each successful command. Allocate the new kit UUID first and defer this FK until transaction commit when opening a kit. |

Use JSONB for the bounded immutable evidence snapshot read as a unit. Normalize recipes, relationships, transitions and privileges for constraints and joins. If per-pocket reporting becomes frequent, extract a table or derived view after measuring. Index scan history by `(kit_id, issued_at DESC, id DESC)`, due work by `next_attempt_at` on pending rows, and history by `(kit_id, id DESC)`. Use restrictive deletes and a documented retention process.

## Failure boundaries and scale

- Keep handlers stateless. Bound request bodies, request duration, connection pools, MQTT in-flight work, pending UI tasks and model input. Keep camera computation off the Tokio reactor. Shut down by stopping leases, draining current transactions and allowing residual work to be redelivered.
- Begin with one subscriber and scheduler. Scale HTTP replicas against the same primary, then use leased jobs and shared subscriptions only when backlog measurements justify them. Preserve per-kit serialization at the database even with multiple consumers. Use separate broker client IDs.
- The GUI can retain immutable published recipe data keyed by ID and revision. Revalidate kit state with ETags and refresh after every change, reconnect or expiry. Include time-driven presentation changes in the representation or ETag. Never cache authorization decisions, serve a confirmation from a replica or use a cached match to enable a write without the server check.
- Measure the oldest pending request, scan-to-evidence latency and pool wait before tuning. A durable queue in the existing database avoids operating Redis or a second broker. When history grows, page with a stable cursor and move cold data according to the agreed retention policy.

See [protocol and API evolution](protocol.md), [testing](quality.md) and [operating guide](operations.md).
