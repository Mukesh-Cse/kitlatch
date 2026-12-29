# Implementation roadmap

One independently verifiable increment at a time. The estimates assume a solo builder comfortable with Rust basics, access to a desktop and a printed tray. They exclude hardware procurement and company approvals. The seven core phases total **80-118 focused hours**. The optional voice path adds 10-18 hours. Budget extra learning time for unfamiliar tools.

## 1 | Foundation and architecture · 8-12 h

1. Write down the physical constraint and limits of label recognition. Define the two-by-three recipe, the three-read policy and the confirmation boundary.
2. Model pocket identity, validating part codes, assessment and uncertainty in Rust. Keep the decision independent of time, the network and storage.
3. Expose a loopback-only axum assessment endpoint and liveness route. Define a body limit, stable error codes, positive and negative fixtures and a machine-readable contract.
4. Lock dependencies. Run formatting, Clippy, unit and HTTP tests, followed by a real request. Capture the count-preserving swap in the README.

**Exit evidence** | Run [the first exercise](../README.md#run-locally). Six stable positions match. The same six codes exchanged at A2 and B2 produce a hold. An unreadable label stays unknown. No write operation exists.

## 2 | Database and backend · 12-18 h

1. Add sqlx with PostgreSQL and a small pool behind an application service. Introduce validated startup settings and an isolated migration user. Keep the Phase 1 preview isolated from the write path.
2. Create station, role, recipe and recipe-slot migrations. Insert a single synthetic recipe in an explicit development fixture. Publish only a complete recipe. Verify revisions are immutable.
3. Add kit, scan, result, confirmation, audit and idempotency tables in foreign-key order. Add the composite latest-scan FK after creating scan. Add partial unique indexes and expiry checks.
4. Implement transactional open-kit and read-kit operations. Enforce station access and an immutable recipe pin. Use a test principal only within the automated harness. Do not expose unauthenticated write routes.

**Exit evidence** | Run fresh migrations against real PostgreSQL, apply again and verify no change. Open a kit, restart and retrieve the same recipe. Race two opens for one station. One succeeds, one reports a conflict. An invalid sixth slot rolls back publication.

### First small change after Phase 1

Start with the recipe migration and round trip alone. Write the failing integration test first. Create a draft, add five pockets and try publishing. Verify the operation fails without changing the state. Add B3, publish, and read the slots back in canonical order. Start a revision 4 draft and prove the published revision 3 cannot change. Then run the existing Phase 1 fixtures against the retrieved recipe. Keep the broker and UI out of this change.

## 3 | Core business workflow · 14-20 h

1. Implement authenticated kit creation, scan, confirmation and cancellation commands with preconditions and idempotency. Centralize row locking, station checks and database time. Test expiry by controlling timestamps in the database fixture.
2. Wire an actual MQTT broker and Rust subscriber. Use pending scan rows to publish bounded non-retained commands. Validate topic, schema, station and scan ID. Commit evidence before acknowledging.
3. Feed the broker recorded or manually prepared label observations through an explicitly named replay client. A replay checks transport and business logic. It provides no evidence of camera accuracy.
4. Record the original hold, rescan, corrected assessment, sign-off and audit trail. Restart the consumer after commit and before acknowledgement.

**Exit evidence** | One receipt survives duplicate delivery, conflicting delivery, a lost HTTP response and two competing confirmations. An old passing packet cannot override the latest hold. A disconnected broker expires pending work without granting eligibility.

## 4 | Advanced engineering · 16-24 h

1. Print a tray with four unique registration markers and six removable labelled bags. Write a Python/OpenCV capture worker. Reject invalid orientation, missing registration or ambiguous reads.
2. Apply a perspective transform and decode six pocket regions in each of three frames. The edge sends slot and code observations, never a business verdict. Cache the original response for retried scan IDs.
3. Build a labelled capture set across multiple setup sessions. Compare full-frame and cropped decoding. Compare one read with three. Preserve failure cases and measure latency, transfer size and false matches.
4. Test glare, borders, a covered code, rotated trays, out-of-order delivery, loss of a worker and retry after restart. Document unsupported conditions.

**Exit evidence** | Run one real capture through the broker, PostgreSQL and the same Rust policy. Present observed counts and timings with a reproducible procedure. Include at least one failure and its corrective action.

## 5 | Frontend and interaction · 12-18 h

1. Build the egui/eframe station view in [the interaction spec](desktop.md). Implement the tray, evidence panel, history and confirmation dialog as focused components with one shared selection model.
2. Move I/O outside rendering. Tag every response with kit identity and version. Test reconnect, late replies, busy, offline, timeout, hold and success. Keep focus stable and text legible at increased scale.
3. Trace the full workflow with keyboard only. Test a narrow window and a touch display. Validate focus, labels and spoken output with a real accessibility tool.
4. **Optional after the core works, +10-18 h.** Add local push-to-talk, real transcription and a typed read-only tool router. Benchmark questions and forbidden actions. Ship a disabled or absent voice control when unconfigured.

**Exit evidence** | A new user can locate both errors without a tutorial, correct and rescan, confirm once, then reopen the historical hold. With speech disabled the complete workflow still works.

## 6 | Testing, security and optimization · 10-14 h

1. Run the [fault matrix](quality.md) against isolated real services. Verify broker ACLs, token audiences and expiry, subject-to-station permissions and bounds. Check logs for sensitive fields.
2. Load a representative mix of correct, swapped and obscured requests. Record hardware, sample size, p50, p95, failure rate, query plans, allocations if relevant and queue age. Optimize only measured bottlenecks.
3. Test whether a rescan invalidates a match even during lock contention. Exercise restart and restore into a clean database. Verify an accepted receipt cannot be silently edited.
4. Keep a bug note with the failure, cause, fix and test. Check dependency advisories, secret handling and published artifacts.

**Exit evidence** | Attach raw measurements and repeatable commands to a versioned test report. Document remaining risks. A failure in the confirmation or authorization invariants blocks a pilot.

## 7 | Deployment and documentation · 8-12 h

1. Prepare a single-site staging deployment with pinned artifacts, TLS, broker ACLs, backups and a scoped service account. Follow [the deployment guide](operations.md). Test schema compatibility and rollback.
2. Exercise an end-to-end staging run with synthetic labels and an isolated identity. Demonstrate camera loss, restart, duplicate delivery and one immutable receipt. Record the build and policy versions.
3. Replace design images with labelled real screenshots where appropriate. Publish a short walkthrough, limitations, exact setup, diagrams, API contract, measured results and evidence of your own technical decisions.
4. Ask a second person to follow the README from a clean checkout. Fix issues and verify source access before sharing.

**Exit evidence** | A fresh checkout passes the documented commands. A staged restore and previous-version rollback have been rehearsed. A pilot still needs a site-specific security, privacy, safety and process review.

## Scope cut if time is short

Finish the exchange-of-bearings workflow, recovery and a usable Rust UI before adding voice. If a hardware test is impossible, demonstrate replay honestly and provide the camera evaluation protocol. Never relabel synthetic data as real capture or a UI design as a running application.
