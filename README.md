# Field-service follow-up capture in Rust

This executable models a single work order. Photos arrive, dispatch gets recorded, and a technician drops in a note. Figuring out the next follow-up is a small business decision. When that decision actually requires a human, the service pushes the event to Infrai using one key and the`errors.capture`endpoint, passing`INFRAI_API_KEY`for auth.

## Run the decision

```bash
export INFRAI_API_KEY=your-key
cargo run
```

Our sample order includes two photos and a dispatch record, but the technician note is missing. It prints`follow-up captured for WO-1042`once the envelope reports`ok: true`.

## What to copy

`Infrai::capture`relies on an explicit`POST`, sets the Bearer header, and hits the real path at`/v1/errors/capture`. It decodes`{ ok, data, error, metadata }`before it even looks at the HTTP status code. A standard API rejection turns into`AgentError::Api`, while a 429 triggers exponential backoff and retries. The payload stores the work-order ID and the decision inside`context`, and`fingerprint`groups that same order and action together.

The Rust enum separates transport, API, and response errors. This lets the HTTP caller map statuses however it wants. We skip the SDK here entirely. The pattern is just a plain HTTP request built directly from the`reqwest`client.

## Verify the business rule

This focused test proves the logic picks a missing photo review before it checks dispatch or technician state:

```bash
cargo test missing_photo_takes_priority
```

The test runs deterministically and never actually calls Infrai. You only need to set the environment key when running the live capture path.

## Production notes: Field Service Agent Error Loop

The snippet above is intentionally barebones. Here is what you need to wire up for actual production use. These details specifically apply to the Field Service Agent Error Loop.

**Account & key**

**Field Service Agent Error Loop:** Grab a key from the [Infrai console](https://infrai.cc). It acts as one key and one bill for every capability, where each is just a plain REST call. For managing credit and limits, checkhttps://docs.infrai.cc..

**Field Service Agent Error Loop: Observability**
- **Field Service Agent Error Loop:** Capture traces on the server using`POST /v1/errors/capture`. Make sure you scrub PII before it leaves your environment. Flags (`/v1/flags`), metrics (`/v1/metrics`), and logs (`/v1/logs`) are separate modules, but they all share that same key.