# Operating and deployment guide

## What can be run now

Only the Phase 1 loopback preview is deployable as a **local development binary**. It has no login, persistent state, TLS, per-user rate limit, live camera, MQTT consumer, model integration or hosted environment. Use synthetic data on a trusted machine. Do not expose it through a public tunnel or proxy. Its request limit is not a complete defense against an untrusted client.

1. Install stable Rust with Cargo and a platform linker. Use a clean checkout and keep `Cargo.lock`.
2. Run [the checks](quality.md#repeatable-checks-today). Inspect the response examples before accepting a change.
3. Launch with `cargo run --release --locked` or run the built `target/release/kitlatch` on Unix. To change port, run `KITLATCH_PORT=3200 cargo run --release --locked`. The app reads the process environment and does not load dotenv files. The [example environment](../.env.example) contains no secrets.
4. Verify `curl -i http://127.0.0.1:3100/healthz` returns 204, then send [the swapped request](api.md#post-v1assessments). Replace the port in both commands when overridden.
5. Press Ctrl+C for graceful shutdown. No data migration or rollback is needed. A previous local binary can be started on the same port after shutdown.

| Symptom | Check |
|---|---|
| Invalid port or address already in use | Use a free port in 1 through 65535 on the same host. Invalid configuration exits at startup. |
| Connection refused | Check the startup line, port and that the client shares the loopback interface. |
| 415 or 422 | Verify JSON media type and use an unmodified fixture. Read the error code before retrying. |
| Smoke check cannot find the binary | Build in release mode in the normal Cargo target directory. |
| Smoke check differs from documentation | Investigate contract drift. Never update example snapshots just to turn CI green. |

## Staging plan for Phase 7

The following is a runbook for future components. It is not currently executable end to end. A single-site staging installation needs one Linux host for the Rust service, PostgreSQL and an MQTT broker, plus a native workstation and the camera worker. Start with supervised services, private networking and one primary database. The deployment does not require Kubernetes or a managed cloud.

### Access, configuration and protection

| Actor | Allowed scope |
|---|---|
| Operator | Read assigned-station data, open kits, rescan, explicitly confirm a fresh match and cancel an open kit with a reason. |
| Reviewer | Read authorized station history and evidence. No writes. |
| Camera | Subscribe to its own capture topic, publish its own observation and optional status. No HTTP user token or database account. |
| Voice adapter | Read a minimal snapshot of the active authorized scan only through a narrow adapter. No generic HTTP, credentials or tools for writes. |
| Service and migrator | Separate credentials. Runtime service has only required table and sequence privileges. Schema changes and controlled retention use separate roles. |

- Use the site's OpenID Connect provider. Native sign-in uses Authorization Code with PKCE and a system browser. Validate state, nonce, issuer, audience, expiry and allowed signatures with maintained libraries. Keep access tokens in memory, use the OS credential store only for necessary refresh credentials and sign out on inactivity. Never embed a client secret in a native app.
- Apply role and station checks on every server query and command, including replay lookups. A withdrawn assignment must prevent new writes. Lock or recheck the assignment at the transaction boundary. Treat device assertions, UI state, transcripts and model output as untrusted input.
- Require HTTPS to the API, authenticated TLS to PostgreSQL and mutual TLS to the broker. Pin broker permissions to station-specific topics with no unauthenticated or wildcard device access. Disable retained evidence and cap protocol packet size and in-flight work. Rotate and revoke per-device identities independently.
- Provide database, identity provider and broker settings through a secret manager or mode-restricted mounted files. Validate mandatory settings on startup. Keep secrets out of source, UI bundles, logs, arguments and screenshots. Treat example identifiers as synthetic. Protect disks and backups, and document key rotation before collecting real data.
- Enforce body, query, request duration, connection, pagination and per-user/device rate limits. Use sqlx-bound parameters and fixed sort keys. Reject unsupported schema versions and unknown fields. Disable the caller-supplied preview route in the authenticated deployment.
- Keep audio and camera frames ephemeral at the station by default. Keep normalized label evidence and opaque actor references only. For a supervised test, propose deleting local response spools after the retry horizon, request keys after 24 h and personal test evidence after an agreed short window. Obtain site approval for purpose, retention, access and deletion, including backups. These controls do not establish legal compliance.

### Future configuration contract

These names describe a proposed deployment. The current program reads **only** `KITLATCH_PORT`. Never paste real values into this file.

```dotenv
DATABASE_URL_FILE=/run/secrets/kitlatch-database
OIDC_ISSUER=https://identity.example.invalid
OIDC_AUDIENCE=kitlatch-api
MQTT_HOST=broker.example.invalid
MQTT_PORT=8883
MQTT_CA_FILE=/run/certs/ca.pem
MQTT_CERT_FILE=/run/certs/service.pem
MQTT_KEY_FILE=/run/secrets/service-key
CAPTURE_DEADLINE_SECONDS=10
CONFIRM_LIMIT_SECONDS=30
VOICE_ENABLED=false
```

Per-station configuration is separate. Give each device its own station ID, server trust roots, certificate and restricted key. The server alone sets business deadlines. Do not share service credentials with a camera.

### Release sequence and recovery

1. **Verify the revision.** The current GitHub workflow covers Phase 1. Extend it with a real ephemeral PostgreSQL and broker, migration and SQL query checks, Rust and Python tests, ACL tests and an end-to-end synthetic pass. Pin release tooling, review advisories and run a secret scan. Avoid deploying untrusted pull request artifacts.
2. **Package once.** Build release executables and a locked Python environment for supported targets. Record revision, migration level, policy revision, device schema and dependency inventory in a release manifest. Check artifact integrity before deploying the same artifacts tested in staging.
3. **Prepare the site.** Install a restricted service account, private broker and database, TLS material, device ACLs and a backup destination. Restore the last backup into an isolated environment. Check sample recipe pins, open attempts and receipt counts. Agree recovery point and recovery time targets with the site first.
4. **Migrate safely.** Take a backup. Apply additive migrations first using the migration role. Verify compatibility with the current and previous service. Deploy the Rust service, check readiness, then the operator client and camera. Keep voice disabled until its own tests pass. Reject unsupported client or device schema versions explicitly.
5. **Canary one bench.** Verify authentication, the paper swap, a covered label, a corrected rescan, a single human receipt and a duplicate observation after restart. Confirm monitoring labels and redaction. Expand only after recording results and sign-off from the responsible site owner.
6. **Roll back safely.** Stop new captures and fail closed. Keep committed receipts. Redeploy the previous compatible client, worker and service. Do not down-migrate away evidence. If state is corrupted, isolate writers, restore to a separate database, reconcile post-backup receipts, invalidate pending work, verify access and require fresh scans before reopening. Rehearse this procedure in staging.

### Logging, monitoring and incident response

The current binary reports its bound address and startup failures. The following telemetry belongs to later stages.

- Emit structured events with request, station, kit and scan IDs, event type, policy revision, error code and duration. Correlate a capture through its scan ID across REST and MQTT. Keep identifiers out of metric labels. Exclude tokens, raw request bodies, audio, images, free text and stack traces from client responses.
- Keep liveness independent of downstream outages. A future readiness probe checks database connectivity, schema and subscriber status. Show a separate per-station degraded state for camera loss. Model outage only disables voice.
- Measure request duration by route and status class, scan latency, result counts by reason, pending count and oldest age, broker reconnects, expired jobs, duplicate conflicts, authorization denials, DB pool wait and time since last device heartbeat. Track human corrections using intentional feedback. An ordinary hold is a business event.
- Alert immediately on contradictory results for one scan ID or a receipt invariant violation. As initial tuning values, investigate three missed heartbeats, p95 above two seconds for ten minutes, or pending rows older than the deadline plus one dispatcher cycle. Establish a minimum sample count before alerting on percentiles.
- For a stale queue check broker connectivity, leases, transaction wait and edge health. For unexpected eligibility stop new sign-offs, preserve redacted audit evidence and inspect station assignment, latest ID, deadline and policy version. Do not repair by editing a past result.
