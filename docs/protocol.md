# Target contracts | Phases 2 through 5

These routes, topics and devices are design decisions for later increments. The [local assessment API](api.md) is the only implemented interface. A persistent installation must disable the caller-supplied preview path.

## HTTP resources

Serve HTTPS only. Require an authenticated user, the correct API audience and an active role at the resource's station. The service derives identity from verified claims. It loads the immutable recipe and the accepted scan itself. Requests never supply another actor, a success flag or a replacement set of expected labels.

| Method and path | Request or query | Result |
|---|---|---|
| GET `/v1/recipes/{recipe_id}` | Read a published revision with station access | 200 immutable recipe and pocket display names, 304 on valid cache hit |
| POST `/v1/kits` | `station_id`, published `recipe_id`, bounded unique `reference` | 201, Location, versioned kit with no attempt. 409 if a station already has an open kit. |
| GET `/v1/kits/{kit_id}` | Optional If-None-Match | 200 current kit, latest scan, phase, expiry instants, policy and evidence where available, or 304. |
| POST `/v1/kits/{kit_id}/scans` | Empty JSON object, If-Match | 202 with persisted scan ID, deadline and updated ETag. Supersede the old pending scan immediately. |
| GET `/v1/kits/{kit_id}/scans/{scan_id}` | Both resources must be related | 200 original timestamps, state, accepted evidence and policy version. |
| PUT `/v1/kits/{kit_id}/confirmation` | `scan_id`, If-Match, explicit operator action | 201 immutable receipt with kit, scan, actor, time and policy reference. At most one per kit. |
| POST `/v1/kits/{kit_id}/cancellation` | Enum reason `wrong_job` or `abandoned`, If-Match | 200 terminal cancellation with pending scan superseded and audit event. No cancellation after confirmation. |
| GET `/v1/kits/{kit_id}/history` | Opaque cursor and limit, default 20 and maximum 100 | 200 descending audit entries, attempt IDs and next cursor. |
| GET `/v1/stations/{station_id}/kits` | Optional exact reference or state, cursor and limit | 200 station-scoped work history. Enables recovery after restart. |

### Concurrency and recovery

1. Require a random `Idempotency-Key` on all writes. In one transaction check the user's current permissions, then reserve the subject and key under a unique constraint. Compare the normalized route, body and If-Match. Return the original committed response for the same key and command. A changed command with that key is a conflict. Recheck access even on replay. A lost response must never demand a second physical action.
2. Lock the kit row, then the scan row when needed. The worker follows this same ordering. Read database time **after** acquiring locks. Validate the strong ETag against the version and time-sensitive phase. Pending-to-expired and review-to-expired change the tag even without a write. Compute the current phase on the server. Return absolute instants and the HTTP Date header, never a cached authorization.
3. Confirmation additionally requires an open kit, enabled station, operator role, latest scan in the accepted state with no conflict, matched decision and database time strictly before `confirm_until`. Check the deadline again when inserting the receipt. Atomically write the receipt, terminal state, new version, audit entry and replay record. On failure roll back all changes. The unique kit key is an independent guard against double submission.
4. Keep replay records for a proposed 24 h. After expiry use the real resource to reconcile before considering another command. The receipt and external reference constraints outlive replay keys. Poll pending work every 500 ms with conditional GET, back off on 429/503 and stop on terminal state.

Use `application/problem+json` for future authenticated errors, with status, a stable code, safe detail and request ID. Use 401 for a missing or invalid token, 403 for a forbidden operation in scope, 404 for an absent or out-of-scope resource, 409 for conflicting state or a reused key with different intent, 412 for a stale ETag, 422 for a rejected command and 428 for a missing required precondition. Bound request size and duration. Return 429 or 503 with Retry-After when overloaded. Refresh and show evidence again after a conflict. Never silently retry a human sign-off with a new key.

## MQTT 5

One private broker. TLS with a separate device certificate and topic ACL per station. Use QoS 1, non-retained messages, a stable client session and bounded message expiry. A broker PUBACK confirms transport, not a committed business result. The application database owns retries and completion.

| Topic under `kitlatch/v1/stations/{station_id}/` | Publisher → subscriber | Semantics |
|---|---|---|
| `capture` | Rust dispatcher → assigned camera only | Request a snapshot for an existing single-use scan. |
| `observation` | Assigned camera → Rust consumer only | Return three arrays of observed labels or a typed capture error. |
| `status` | Camera → Rust consumer only | Optional liveness, never evidence of a match. Discard stale heartbeats. |

All IDs are server-issued UUIDs. Reject extra fields, oversized bodies, a retained capture/result, a topic/body disagreement, unsupported schema or a scan that belongs to another station. Check the station by joining the scan to its kit. The broker binds one client identity to that station's topics. Do not trust an ID in a payload alone.

### Example capture request

```json
{
  "schema": 1,
  "station_id": "4fe15ea6-e075-4c45-bc5d-62f34a72bb5c",
  "scan_id": "76f688c3-92af-4201-9893-934492f0ef37",
  "deadline_at": "2026-09-10T09:41:10Z"
}
```

### Example observation with limited visibility

This example contains a single readable pocket and would hold the kit. Complete successful examples will carry the same three frame arrays as the [corrected fixture](../fixtures/corrected.json), with its recipe omitted.

```json
{
  "schema": 1,
  "station_id": "4fe15ea6-e075-4c45-bc5d-62f34a72bb5c",
  "scan_id": "76f688c3-92af-4201-9893-934492f0ef37",
  "decoder_version": "opencv-tags-1",
  "frames": [
    [{"slot": "A1", "sku": "CAP-35"}],
    [{"slot": "A1", "sku": "CAP-35"}],
    [{"slot": "A1", "sku": "CAP-35"}]
  ]
}
```

An error observation replaces `frames` with exactly one `error` value of `no_camera`, `registration_failed` or `capture_timeout`. Fail that attempt and append a reason. The operator must initiate another scan. Device timestamps may assist diagnostics but cannot extend eligibility.

### Dispatch and consumption

- Set a 10 s server deadline and 30 s confirmation limit at issue. Use a short lease on a due pending row, selected with `FOR UPDATE SKIP LOCKED`. Commit the lease before network work. Reissue the **same** ID with bounded jittered backoff at roughly 0, 1, 3 and 7 seconds. A crashed dispatcher loses its lease. The pending scan survives.
- On the device, coalesce in-flight commands by scan ID. Persist the original bounded response atomically on local disk before publishing. Retain it past broker expiry and delete it on a bounded schedule. Reuse those bytes for duplicates, including after restart. If the device cannot determine whether a prior capture completed, fail closed and request a new scan. No image spool.
- On receipt, validate the envelope and take locks in the established order. Compare normalized frame contents in frame order with readings sorted by slot, plus schema, station, scan and decoder revision. A prior identical result is a no-op. A conflicting duplicate raises a diagnostic and never overwrites the first receipt. If still open and current, transition the scan once to conflicted, invalidate eligibility, increment the version and require a new scan. Further conflicts must not repeatedly advance the version. If already confirmed, preserve history and alert the reviewer.
- For an unseen result, check the latest pending ID and `clock_timestamp() < deadline_at`. Reject obsolete or late results. For an accepted observation commit assessment, attempt state, kit version and audit together. Configure manual acknowledgement **after** commit. A crash before commit permits redelivery. A crash after commit replays the no-op case.
- A malformed packet is not a transient fault. Record a bounded reason and acknowledge after classification so a poison message cannot monopolize the consumer. On database failure leave the packet unacknowledged, back off and reconnect with the same persistent session. If the broker loses the session the pending row drives a retry. If it is too late, expire and require a rescan.

The protocol provides at-least-once delivery with idempotent database effects. It cannot guarantee that a camera saw the real tray or that a human kept it stationary.
