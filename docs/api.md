# HTTP API | Phase 1

The executable listens on `http://127.0.0.1:3100` by default. Change the process variable `KITLATCH_PORT` to choose another nonzero port. It binds only to IPv4 loopback, accepts no authentication and stores no state. Use synthetic data on a trusted local machine. There is no public demo or write path.

[OpenAPI 3.1 contract](openapi.yaml) · [Planned commands and MQTT contract](protocol.md)

## GET /healthz

Returns **204 No Content** with an empty body if the HTTP process is answering. This says nothing about a database, broker, camera or model.

## POST /v1/assessments

Send UTF-8 `application/json` with a body of at most 16,384 bytes. The response is JSON. A valid hold returns **200**, so a client can display the reasons. An invalid request has no assessment.

```sh
curl -i -H 'Content-Type: application/json' \
  --data-binary @fixtures/swapped.json \
  http://127.0.0.1:3100/v1/assessments
```

| Request field | Contract |
|---|---|
| `recipe` | Array of exactly six named objects. Every slot must appear once. Two pockets can require the same SKU. |
| `frames` | Exactly three arrays, in capture order. Within each, include zero to six readings. Omit a slot when unreadable. Duplicate addresses are errors even if their values agree. |
| `slot` | One of `A1 A2 A3 B1 B2 B3`. Input order within each array is irrelevant. |
| `sku` | One to 32 ASCII characters. Start with an uppercase letter or digit. Later characters can also include a hyphen. No silent trimming, uppercasing or fuzzy correction. |

A reading has the form `{"slot":"A2","sku":"6202-ZZ"}`. Extra fields, repeated JSON keys, positional arrays in place of objects, null SKUs and unknown addresses are rejected. The caller supplies both expected and observed data. This endpoint cannot establish that the camera was live, that the frames were independent or that a recipe is trustworthy.

### Complete worked examples

| Condition | Request | Actual example response | Meaning |
|---|---|---|---|
| Two bearings exchanged | [swapped](../fixtures/swapped.json) | [200 hold](responses/swapped.json) | Four matches and a possible A2/B2 swap |
| Corrected layout | [corrected](../fixtures/corrected.json) | [200 matched](responses/corrected.json) | All six labels agreed in all three frames |
| A2 omitted in frame two | [unreadable](../fixtures/unreadable.json) | [200 hold](responses/unreadable.json) | Observed value is null |
| A2 differs in frame two | [unstable](../fixtures/unstable.json) | [200 hold](responses/unstable.json) | No majority vote |
| Repeated A2 in frame three | [invalid duplicate](../fixtures/invalid-duplicate.json) | [422 error](responses/invalid-duplicate.json) | The first reading cannot be silently overwritten |

Examples are captured from the release binary with `python3 scripts/check_http.py --record`. The ordinary command checks them without writing files. Review any changes before recording new examples.

### Reading a result

- `outcome` is `matched` only when all six positions match. Otherwise the outcome is `hold`. Neither result constitutes a confirmation.
- `counts.matched + counts.mismatched + counts.uncertain` always equals six. The last category combines unreadable and unstable positions.
- `slots` is always ordered A1 through B3. Each contains the expected code, three nullable readings, a nullable observed code and a status. Any missing read yields `unreadable`. Three present but inconsistent reads yield `unstable`. Only unanimous evidence supplies an observed code for `match` or `mismatch`.
- `possible_swap` is null unless the only two exceptions are reciprocal mismatches. Treat the pair as a prompt to inspect both labels.

### Errors and recovery

| HTTP | `code` | Client action |
|---|---|---|
| 400 | `invalid_json` | Fix malformed or unreadable JSON. |
| 404 / 405 | `not_found` / `method_not_allowed` | Check route and method. The assessment route accepts POST. |
| 413 | `body_too_large` | Send bounded label data. Images and audio do not belong in this payload. |
| 415 | `unsupported_media_type` | Use `Content-Type: application/json`. |
| 422 | `invalid_input` | Check the schema, names, number of frames and SKU grammar. |
| 422 | `incomplete_recipe` | Supply all six unique addresses. |
| 422 | `duplicate_recipe_slot` | Correct the repeated `slot` in the recipe. |
| 422 | `duplicate_frame_slot` | Correct the indicated `slot` and one-based `frame` number. |

The JSON error body always includes a code for application-level rejections. An unexpected extractor rejection uses `request_error`. Transport-level failures can occur before routing. Never treat a missing response, parser failure or timeout as a match. A safe retry of a preview has no side effects.

## Failure analysis from development

A four-frame request initially produced HTTP 400. The typed deserializer stopped at the fourth array entry, even though the JSON syntax was valid. It also accepted a two-element array instead of a named reading. A syntax pass over the bounded raw JSON now precedes strict map and type validation. This preserves duplicate-key detection and consistently returns 422 for well-formed requests outside the contract. The extra pass is limited to 16 KiB. See [the regression tests](../tests/assessment_api.rs).
