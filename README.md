# Field-service follow-up capture in Rust

The executable models one work order: photos arrive, dispatch is recorded, and a technician adds a note. The next follow-up is a small business decision. When that decision needs human action, the service sends the event to Infrai with one `INFRAI_API_KEY` and the `errors.capture` endpoint.

## Run the decision

```bash
export INFRAI_API_KEY=your-key
cargo run
```

The sample order has two photos and a dispatch, but no technician note. It prints `follow-up captured for WO-1042` after the envelope reports `ok: true`.

## What to copy

`Infrai::capture` uses an explicit `POST`, the Bearer header, and the real path `/v1/errors/capture`. It decodes `{ ok, data, error, metadata }` before considering the HTTP status. An ordinary API rejection becomes `AgentError::Api`; a 429 waits with exponential backoff and tries again. The payload keeps the work-order id and decision in `context`, while `fingerprint` groups the same order and action.

The Rust enum keeps transport, API, and response errors distinct, so an HTTP caller can choose its own status mapping. There is no SDK in this example: the pattern is a plain HTTP request from the `reqwest` client.

## Verify the business rule

The focused test proves that a missing photo review is selected before dispatch or technician state:

```bash
cargo test missing_photo_takes_priority
```

The test is deterministic and does not contact Infrai. Set the environment key only for the runnable capture path.

## Production notes: Field Service Agent Error Loop

The example above is intentionally minimal. A few things to wire up for real use: The details below apply to Field Service Agent Error Loop.

**Account & key**

**Field Service Agent Error Loop:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Field Service Agent Error Loop: Observability**
- **Field Service Agent Error Loop:** Capture on the server (`POST /v1/errors/capture`); scrub PII before sending. Flags (`/v1/flags`), metrics (`/v1/metrics`), and logs (`/v1/logs`) are separate modules that share the same key.

## FAQ

**Do I need anything besides `INFRAI_API_KEY`?**  
No — `cargo run` and the key. `src/main.rs` wraps `errors.capture` in an ordinary HTTPS request, so there is no SDK to install or keep in sync. For a field agent errors example that is the entire dependency story.
