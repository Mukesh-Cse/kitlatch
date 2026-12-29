# KitLatch | Product brief

**Catch misplaced parts before an assembly tray leaves the kitting bench.** A fixed camera reads each pocket. A Rust service compares the evidence with the pinned recipe. An operator owns the final confirmation.

This describes the planned product. The [README](../README.md) lists what runs today.

## The failure worth demonstrating

A small manufacturer prepares subassemblies in sequence. Workers pick by position. A sealed bearing and a shielded bearing have similar dimensions and different specifications. Both bags are present, so a check of total quantity or even the complete list of part codes passes. A worker following the sequence can still fit the wrong bearing.

The camera checks visible package identifiers at a point in time. It cannot certify the contents of a bag, detect all hidden items, identify a forged code, guarantee that the tray stays still afterwards or establish that a component is safe. Confirmation records a human check. It never actuates a machine or updates an ERP.

### A reproducible case

Use a two-row, three-column tray. Mark its top edge so A1 stays at the operator's upper left. The following is an illustrative recipe for fixture KT-1042, PUMP-07 revision 3 at Bench 02. IDs and SKUs are synthetic.

| Pocket | Item expected | Recipe code | All three reads | Verdict |
|---|---|---|---|---|
| A1 | End cap | CAP-35 | CAP-35 | Match |
| A2 | Sealed bearing | 6202-2RS | 6202-ZZ | Mismatch |
| A3 | Shaft seal | SEAL-15 | SEAL-15 | Match |
| B1 | Shaft key | KEY-05 | KEY-05 | Match |
| B2 | Shielded bearing | 6202-ZZ | 6202-2RS | Mismatch |
| B3 | Retaining ring | RING-35 | RING-35 | Match |

A multiset comparison sees the correct six labels. The positional rule finds four matches and two mismatches. It can suggest inspecting A2 and B2 together because the two discrepancies are exact inverses and every other slot is certain. The suggestion never changes a recipe.

## Users and jobs

- **Kitting operator.** Open a work item, inspect the highlighted pockets, correct a placement, request another capture and confirm a recent match.
- **Shift lead or quality reviewer.** Open the original attempt and see why a kit was held even if the recipe has since changed. Review recurring label problems without watching camera footage.
- **Commissioning engineer.** Validate corner alignment and repeat a known swap, glare and disconnect sequence before a new bench is used.

A normal run catches a swap before handoff. A glare-obscured label prompts a rescan instead of an accusation that the part is missing. A delayed message after a network outage can be traced without undoing a later decision.

## Seven features with a reason to exist

| # | Operator benefit and engineering work | Proof of value | Phase |
|---|---|---|---|
| 1 | **Position-aware comparison.** Check each pocket and suggest an exact reciprocal swap. This is the differentiator when counts agree. | A2 and B2 exchanged, six codes still present, hold with the exact two slots. Two unrelated mismatches give no swap hint. | 1 |
| 2 | **Three-frame evidence.** Register the tray, reject ambiguous reads and distinguish unreadable from unstable. This combines computer vision with a conservative Rust rule. | Occlude one tag in one frame. It stays uncertain even when the other two look right. | 1 rules, 4 camera |
| 3 | **Resilient rescans.** A durable PostgreSQL request drives MQTT. A server-issued scan ID fences delayed and duplicate results. | Kill the worker, reconnect and replay an earlier pass. The current attempt stays blocked. | 2-3 |
| 4 | **Human confirmation.** Bind the authenticated person, station, recipe and latest fresh scan in one locked transaction. This addresses authorization and double-clicks. | Concurrent confirmations cannot create two receipts. A reviewer or stale screen cannot confirm. | 2-3, 5-6 |
| 5 | **Traceable reinspection.** Keep immutable readings, policy version and a linked decision log. A shift lead can distinguish a bad label from a bad placement. | Open the held attempt beside the corrected one after a recipe revision. | 2, 5 |
| 6 | **Fast local capture.** Decode six regions at the edge and send bounded label evidence. Keep frames off the broker and off the UI thread. | Compare full-frame and region decoding on identical captures. Publish byte counts, latency and any change in errors before choosing. | 4, 6 |
| 7 | **Read-only voice help.** Ask “Which pockets need checking?” via push-to-talk. Speech recognition and a constrained LLM select a read-only tool. | A real utterance yields the current slot evidence. “Confirm this kit” cannot reach a write tool. The tray works without either model. | 5 extension |

## Scope and open decisions

| Working assumption | Why it keeps the build feasible | What to validate before a pilot |
|---|---|---|
| One site, one camera, one active tray per station, six pockets and one visible label per pocket | A printed mat and sample bags suffice. No robot, GPU or ERP contract is required. | Confirm workers actually pick by pocket. If they pick only by SKU, this workflow loses its premise. |
| A fixture holds the tray still until the operator signs | A short evidence lifetime can be used without continuous tracking. | Observe handoff. If trays move freely, add an interlock or re-identification before considering operational use. |
| Three consecutive reads, a 10 s capture deadline and a 30 s confirmation limit measured from issue | Easy to test and explain. These are policy hypotheses. | Measure glare, motion, network jitter and task time. Tune on a development split and record the policy version. |
| Printed, non-sensitive SKU codes and local processing | No dependency on private customer data or paid inference. | Confirm label dimensions, camera quality, lighting, permitted retention, speech language and hardware. |
| One operator role and one read-only reviewer role | Makes access decisions testable without a complex admin UI. | Agree identity provider, station assignments, audit retention, recovery targets and who may retire an abandoned kit. |

A managed warehouse, purchasing, inventory accounting, forklift control, live ERP writes, bespoke model training and a free-form chatbot are outside this project. A printed test mat and optical readings are enough to test the premise. If hardware is unavailable, process a real recorded clip offline and label the demo as replay.

## Outcome measures

Judge value by false matches on wrong trays, unnecessary holds on correct trays, the median time to correct a hold, and capture-to-result p95. Compare with a count-only baseline and a single-frame policy on the same trials. The [quality plan](quality.md) defines denominators. No factory results have been measured.
