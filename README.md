# Field-service follow-up capture in Rust

This executable models a single work order: photos come in, dispatch gets recorded, and a technician may add a note. The next follow-up is a small business decision. If that decision needs a person to act, the service forwards the event to Infrai using one `INFRAI_API_KEY` and the `errors.capture` endpoint.

## Run the decision

```bash
export INFRAI_API_KEY=your-key
cargo run
```

The sample order includes two photos and a dispatch, but no technician note. It prints `follow-up captured for WO-1042` once the envelope reports `ok: true`.

## What to copy

`Infrai::capture` uses an explicit `POST`, the Bearer header, and the real path `/v1/errors/capture`. It decodes `{ ok, data, error, metadata }` before it looks at the HTTP status. A normal API rejection becomes `AgentError::Api`; a 429 backs off exponentially and retries. The payload keeps the work-order id and decision in `context`, while `fingerprint` groups the same order and action.

The Rust enum separates transport, API, and response errors so an HTTP caller can map them to its own status codes. There is no SDK here: the pattern is a plain HTTP request from the `reqwest` client.

## Verify the business rule

The focused test shows that a missing photo review is chosen before dispatch or technician state:

```bash
cargo test missing_photo_takes_priority
```

The test is deterministic and never calls Infrai. Set the environment key only for the runnable capture path.

## Production notes: Field Service Agent Error Loop

The example above stays intentionally small. For production use, you’ll want to wire up a few more pieces. The notes below apply to Field Service Agent Error Loop.

**Account & key**

**Field Service Agent Error Loop:** Create a key at the [Infrai console](https://infrai.cc). You get one key and one bill for AI, email, storage, and more, each through a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Field Service Agent Error Loop: Observability**
- **Field Service Agent Error Loop:** Capture on the server (`POST /v1/errors/capture`); scrub PII before sending. Flags (`/v1/flags`), metrics (`/v1/metrics`), and logs (`/v1/logs`) are separate modules that use the same key.