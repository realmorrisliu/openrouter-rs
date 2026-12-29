# openrouter-rs

<div align="center">

Type-safe, async Rust SDK for the OpenRouter API.

[![Crates.io](https://img.shields.io/crates/v/openrouter-rs)](https://crates.io/crates/openrouter-rs)
[![Documentation](https://docs.rs/openrouter-rs/badge.svg)](https://docs.rs/openrouter-rs)
[![CI](https://github.com/realmorrisliu/openrouter-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/realmorrisliu/openrouter-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

[docs.rs](https://docs.rs/openrouter-rs) |
[examples](https://github.com/realmorrisliu/openrouter-rs/tree/main/examples) |
[crate](https://crates.io/crates/openrouter-rs) |
[docs map](docs/README.md) |
[openrouter-cli](https://github.com/realmorrisliu/openrouter-rs/tree/main/crates/openrouter-cli) |
[contributing](CONTRIBUTING.md) |
[changelog](CHANGELOG.md)

</div>

`openrouter-rs` is a community-maintained Rust SDK for OpenRouter, with typed requests, streaming, tool calling, and access to OpenRouter's model, usage, and management APIs. A [companion CLI](crates/openrouter-cli/README.md) is available for terminal and automation workflows.

## Installation

```toml
[dependencies]
openrouter-rs = "0.31.0"
tokio = { version = "1", features = ["full"] }
```

Requires Rust `1.93+` and Tokio `1.x`. To try it in a new project:

```bash
cargo new openrouter-quickstart
cd openrouter-quickstart
```

Add the dependencies above to `Cargo.toml`, then set your API key:

```bash
export OPENROUTER_API_KEY="your-openrouter-api-key"
```

## Quick Start

Save this as `src/main.rs` and run `cargo run`:

```rust
use openrouter_rs::{
    OpenRouterClient,
    api::chat::{ChatCompletionRequest, Message},
    types::Role,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = OpenRouterClient::builder()
        .api_key(std::env::var("OPENROUTER_API_KEY")?)
        .build()?;

    let request = ChatCompletionRequest::builder()
        .model(std::env::var("OPENROUTER_MODEL").unwrap_or_else(|_| "openai/gpt-4o-mini".into()))
        .messages(vec![Message::new(
            Role::User,
            "Explain Rust ownership in plain English.",
        )])
        .max_tokens(256)
        .build()?;

    let response = client.chat().create(&request).await?;
    let choice = response.choices.first().ok_or("OpenRouter returned no choices")?;
    println!("{}", choice.content().unwrap_or(""));

    Ok(())
}
```

Chat response messages and raw streaming deltas preserve `reasoning_content` and `reasoning_text`; `Message::try_from` replays these fields on follow-up requests. Read completion-token breakdowns through `usage.completion_tokens_details`. `Choice::reasoning()` and the stream adapters still emit only the canonical `reasoning` field; inspect raw deltas for provider-specific fields.

Chat responses accept nullable upstream costs and numeric or string choice error codes. Use `error.code.as_ref().and_then(|code| code.as_i64())` for numeric handling, and preserve `None` for unreported costs. See the [chat decoding migration](MIGRATION.md#021x---0220-lenient-chat-completion-decoding) for the changed field types.

Use `choice.finish_reason().map(|reason| reason.as_str())` to read the finish reason wire name, including unknown provider values preserved by `FinishReason::Other`.

The SDK keeps setup intentionally narrow: configure runtime values on `OpenRouterClient::builder()`, then choose the final `model` on each request builder. File/profile config resolution belongs in the companion CLI or in your application layer, not in the SDK core.

Set `OPENROUTER_MODEL` to use another model ID available to your account. A successful request prints the model's reply. A missing key fails locally; for API authentication, credit, or model-availability errors, check your OpenRouter account and the returned error before retrying. API calls may consume credits.

## Choose a Workflow

These commands run from a checkout of this repository with `OPENROUTER_API_KEY` set:

| Goal | Run | Guide |
| --- | --- | --- |
| Stream a chat response | `cargo run --example stream_chat_completion` | [Streaming example](examples/stream_chat_completion.rs) |
| Execute typed tools against fixed demo fixtures in a bounded agent loop | `cargo run --example typed_tool_agent` | [Typed tool agent](examples/typed_tool_agent.rs) |
| Inspect credits and manage API keys | `cargo run --example get_credits` | [CLI usage recipes](docs/operations/cli-automation-workflows.md) and [key management](examples/domain_management_api_keys.rs) |

Management-governed endpoints require `OPENROUTER_MANAGEMENT_KEY`; chat and credit balance requests use `OPENROUTER_API_KEY`. Agent credit purchases require an organization management key with billing permissions. Send an unpaid MPP quote with `CreateCreditPurchaseRequest::new("10.00")` and an `Idempotency-Key`, handle the `402` challenge from `WWW-Authenticate`, and retry with the same body, idempotency key, and signed `Payment ...` credential (`create_credit_purchase` also retains optional `protocol` / x402 compatibility fields). For a minimal HTTP server, see the [Axum chat gateway](examples/axum_chat_gateway.rs).

## Why `openrouter-rs`

- Domain-oriented clients: `chat()`, `responses()`, `messages()`, `rerank()`, `audio().speech()`, `audio().transcriptions()`, `images()`, `videos()`, `files()`, `models()`, `batches()`, `vault()`, `decisions()`, `management()`, and opt-in `legacy()`
- Typed request/response models with builder-style ergonomics
- Tokio-native `reqwest + rustls` transport by default, or the host's `wasi:http` on `wasm32-wasip2` with the `wasip3` feature
- Streaming support for chat, responses, messages, and image generation, including a unified stream abstraction
- Typed tools, manual JSON-schema tools, OpenRouter server tools, and multimodal chat content
- Typed chat and image usage metadata for token counts, server tool usage (`web_search_requests`, `web_fetch_requests`), OpenRouter cost, provider cost breakdowns, and BYOK status
- Opt-in OpenRouter response metadata for chat, Responses API, and Anthropic-compatible Messages requests
- Discovery, rankings and benchmark datasets, task classifications, rerank, audio speech/transcription, image generation, video generation, provider-backed files, embeddings, API-key management, preset creation/readback/versioning, analytics, BYOK provider credentials, observability destinations, workspace management, SCIM group mappings, organization members/settings, external-user registrations, guardrails and guardrail policies, the server tool catalog, activity, credits and agent credit purchases, and generation metadata/content coverage
- A companion CLI for profile resolution, discovery, management, and billing/usage workflows

Accepted endpoint coverage and live-test status are recorded separately in the [endpoint matrix](docs/operations/official-endpoint-test-matrix.md). See the [changelog](CHANGELOG.md) for release details and [migration guide](MIGRATION.md) when upgrading, including the [0.19 speech input change](MIGRATION.md#018x---0190-compatibility-notes).

**0.20 transport migration:** The SDK now uses `reqwest 0.13`, including the `reqwest::Client` accepted by `.http_client(...)`. Default native TLS uses platform certificate verification and AWS-LC; Linux deployments need an up-to-date OS CA bundle. See the [transport migration guide](MIGRATION.md#019x---0200-compatibility-notes) for custom-client, trust-store, and Tokio feature changes.

Legacy text completions are opt-in:

```toml
[dependencies]
openrouter-rs = { version = "0.31.0", features = ["legacy-completions"] }
```

### HTTP backends and WASI

Requests go through one of two backends, chosen by cargo feature:

| Feature | Default | Backend |
| --- | --- | --- |
| `reqwest` | yes | `reqwest 0.13` with rustls; needs a Tokio runtime; enables `.http_client(...)` |
| `wasip3` | no | the host's `wasi:http/client` (WASI 0.3) on `wasm32-wasip2`; no effect on other targets |

For a WASI component, disable the default reqwest backend and enable `wasip3`:

```toml
[dependencies]
openrouter-rs = { version = "0.31.0", default-features = false, features = ["wasip3"] }
```

The client API is the same on both backends, including streaming. When both features are on a WASI target, the default client uses `wasi:http`. The embedding host controls TLS, networking, redirects and timeouts; configure those policies in the host rather than assuming reqwest settings apply.

### Timeouts and long streams

`reqwest::Client::timeout` covers the whole exchange, including the response body. On a streaming
call that means a slow model response is cut off mid-stream, so a client built for chat completions
should bound the *connection* instead and leave the body alone:

```rust
let http_client = reqwest::Client::builder()
    .connect_timeout(std::time::Duration::from_secs(10)) // fail fast on a dead network
    // no .timeout(): it would also cap the SSE body
    .build()?;

let client = OpenRouterClient::builder().api_key(key).http_client(http_client).build()?;
```

Bound the parts you actually care about:

- non-streaming calls: wrap the whole call in `tokio::time::timeout(..)`
- streaming calls: wrap each `stream.next()`, so a stalled provider is detected without capping the
  total time a long answer may take

The SDK sets no timeout on its default client.

See [`tests/fixtures/wasip3-smoke/src/lib.rs`](tests/fixtures/wasip3-smoke/src/lib.rs) for a runnable WASI 0.3 command component. `just test-wasip3` runs it against a loopback mock server using Wasmtime 50.0.0 (`wasmtime` on PATH, or set `WASMTIME`). It checks authentication, query encoding, multipart upload, binary download, API/body errors, incremental SSE and stream cancellation without an OpenRouter account. Install the compilation target with `rustup target add wasm32-wasip2`.

## API Surface

The canonical public surface is domain-oriented, and each endpoint family has exactly one entry path. The `api::<module>::<function>(base_url, api_key, …)` helpers and the flat `OpenRouterClient` methods were removed in 0.23.0 because they could not honor the configured client; see the [0.23 migration notes](MIGRATION.md#022x---0230-one-entry-path-per-endpoint-family).

| Domain | Canonical methods | Primary endpoints | Auth note |
| --- | --- | --- | --- |
| `chat()` | `create`, `stream`, `stream_unified` | `/chat/completions` | API key |
| `responses()` | `create`, `stream`, `stream_unified` | `/responses` | API key |
| `messages()` | `create`, `stream`, `stream_unified` | `/messages` | API key |
| `rerank()` | `create`, `list_models` | `/rerank`, `/rerank/models` | Reranking requires an API key. The catalog also works without one. |
| `audio().speech()` | `create_job`, `poll_job`, `get_job`, `create`, `create_with_delivery`, `create_stream`, `list_models`, `get_model` | `/audio/speech` (legacy `/tts` fallback), `/audio/speech/jobs*`, `/audio/speech/models*` | Generation requires an API key. The catalog is public. |
| `audio().transcriptions()` | `create`, `list_models`, `get_model` | `/audio/transcriptions*` | Transcribing requires an API key. The catalog is public. |
| `images()` | `create_job`, `poll_job`, `get_job`, `create`, `stream`, `list_models`, `list_model_endpoints` | `/images*` | API key |
| `videos()` | `create`, `list_models`, `get_generation`, `get_content` | `/videos*` | API key |
| `files()` | `usage`, `list`, `upload`, `get_metadata`, `download_content`, `delete` | `/files*` | API key |
| `files()` | `list_container_files`, `get_container_file`, `download_container_file`, `promote_container_file` | `/containers/*/files*` | API key |
| `models()` | `list`, `list_filtered`, `list_by_category`, `list_by_parameters`, `get`, `list_endpoints`, `list_providers`, `list_user_models`, `list_for_user_with_params`, `get_model_count`, `get_rankings_daily`, `get_rankings_daily_filtered`, `get_app_rankings`, `get_session_cost`, `get_task_classifications`, `get_benchmarks`, `list_zdr_endpoints`, `create_embedding`, `list_embedding_models` | `/model*`, `/models*`, `/providers`, `/datasets/*`, `/classifications/task`, `/benchmarks`, `/endpoints/zdr`, `/embeddings*` | API key |
| `management()` | `create_api_key`, `create_api_key_in_workspace`, `create_api_key_with_options`, `list_api_keys`, `list_api_keys_in_workspace`, `list_presets`, `get_preset`, `delete_preset`, `restore_preset`, `list_preset_versions`, `get_preset_version`, `create_chat_completion_preset`, `create_response_preset`, `create_message_preset`, `get_analytics_meta`, `query_analytics`, `list_byok_keys`, `create_byok_key`, `get_byok_key`, `update_byok_key`, `delete_byok_key`, `list_observability_destinations`, `create_observability_destination`, `get_observability_destination`, `update_observability_destination`, `delete_observability_destination`, `create_auth_code`, `create_api_key_from_auth_code`, `list_guardrails`, `list_guardrails_in_workspace`, `create_guardrail`, `list_account_guardrail_policies`, `create_account_guardrail_policy`, `update_account_guardrail_policy`, `delete_account_guardrail_policy`, `list_budget_policies`, `create_budget_policy`, `get_budget_policy`, `update_budget_policy`, `delete_budget_policy`, `list_model_availability_policies`, `create_model_availability_policy`, `get_model_availability_policy`, `update_model_availability_policy`, `delete_model_availability_policy`, `list_moderation_policies`, `create_moderation_policy`, `get_moderation_policy`, `update_moderation_policy`, `delete_moderation_policy`, `get_api_key_policy_assignment`, `change_api_key_policy_assignment`, `get_member_policy_assignment`, `change_member_policy_assignment`, `create_credit_purchase`, `get_credit_purchase`, `list_organization_members`, `get_organization_settings`, `update_organization_settings`, `list_external_users`, `create_external_user`, `get_external_user`, `update_external_user`, `delete_external_user`, `list_private_providers`, `create_private_provider`, `get_private_provider`, `update_private_provider`, `delete_private_provider`, `list_workspaces`, `create_workspace`, `get_workspace`, `update_workspace`, `delete_workspace`, `list_workspace_budgets`, `get_workspace_budget`, `upsert_workspace_budget`, `delete_workspace_budget`, `list_workspace_members`, `add_workspace_members`, `remove_workspace_members`, `get_activity`, `get_activity_with_params`, `get_credits`, `create_coinbase_charge`, `get_credit_purchase_guide`, `create_credit_purchase`, `get_credit_purchase`, `get_generation`, `get_generation_content`, `submit_generation_feedback` | `/keys*`, `/presets*`, `/analytics*`, `/byok*`, `/observability/destinations*`, `/auth/keys*`, `/guardrails*`, `/guardrails/policies*`, `/organization/*`, `/external-users*`, `/private-providers*`, `/workspaces*`, `/activity`, `/credits*`, `/generation*`, `/key` | Organization management key for governance and credit purchases. Credit balance and session endpoints use an API key. Purchase guides are public. |
| `tools()` | `list`, `get` | `/tools*` | API key |
| `batches()` | `list`, `create`, `get`, `get_results`, `cancel`, `delete` | `/batches*` | API key |
| `vault()` | `list`, `list_for_intern`, `list_connections_for_intern`, `store`, `store_for_intern`, `delete`, `delete_for_intern`, `copy_to_intern` | `/vault*` | API key |
| `decisions()` | `create_v1`, `create`, `create_system_one` | `/decisions`, `/api/alpha/decisions`, `/systemone` | API key |
| `management()` | `list_provider_routing_configs`, `get_provider_routing_config`, `update_provider_routing_config`, `delete_provider_routing_config` | `/routing/provider-configs*` | Management key, enterprise private beta |
| `management()` | `get_oauth_jwks`, `exchange_oauth_token` | `/oauth/jwks`, `/oauth/token` | Public signing keys; token exchange authenticates with the workload JWT |
| `management()` | `list_scim_groups`, `list_scim_group_mappings`, `create_scim_group_mapping`, `get_scim_group_mapping`, `update_scim_group_mapping`, `delete_scim_group_mapping`, `create_scim_sync_job`, `get_scim_sync_job` | `/scim/groups`, `/scim/group-mappings*`, `/scim/sync-jobs*` | Management key |
| `management()` | `list_capacity_policies`, `get_capacity_policy`, `create_capacity_policy`, `update_capacity_policy`, `delete_capacity_policy` | `/guardrails/policies/capacity*` | Management key |
| `management()` | `list_scim_group_policy_assignments`, `get_scim_group_policy_assignment`, `update_scim_group_policy_assignment`, `list_scim_group_policy_opt_outs`, `delete_scim_group_policy_opt_out` | `/guardrails/policies/assignments/scim-groups*` | Management key and enterprise private beta access |
| `management()` | `list_scim_organization_role_mappings`, `create_scim_organization_role_mapping`, `delete_scim_organization_role_mapping` | `/scim/organization-role-mappings*` | Management key |
| `legacy()` | `completions().create` | `/completions` | `legacy-completions` feature + API key |

Use `SpeechClient::create_with_delivery` to read signed URLs, buffered audio with timestamps, or separated tracks. Use `SpeechClient::create_stream` for incremental SSE events. Key tags can be attached with `CreateApiKeyRequest::builder().tags(...)`, replaced or cleared with `UpdateApiKeyRequest::builder().tags(...)`, and filtered using `ListApiKeysParams::builder().tag("team:billing")`. External key creation uses `ExternalApiKeyIdentity::new(user)`. See the [upgrade notes](MIGRATION.md#026x-to-0270).

Vault reads follow the same domain-client style:

```rust
// Connections (GitHub, Slack, MCP servers, ...) available to one intern.
for connection in client
    .vault()
    .list_connections_for_intern("intern-id")
    .await?
    .data
{
    println!("{}", connection.key);
}
```

At runtime, the builder/client exposes the values the SDK directly consumes:

- `base_url`
- `api_key`
- `management_key`
- `http_referer`
- `x_title`
- `app_categories`
- `http_client` (feature `reqwest`)

Chat, Responses API, and Anthropic-compatible Messages request builders also expose `experimental_metadata(OpenRouterExperimentalMetadata::Enabled)` for OpenRouter's opt-in routing metadata response header.

Workspace reads expose optional logging settings, including `io_logging_sampling_rate`. A missing setting means the response did not report it. API key creation returns the one-time credential in `ApiKey.key` and CLI JSON `data.key`. Debug output omits it.

## Common Workflows

`openrouter-rs` is not just a thin `/chat/completions` wrapper. The repo currently covers:

- chat completions, responses, and Anthropic-compatible messages
- rerank, audio speech generation, audio transcription, image generation, and video generation polling/content retrieval
- unified streaming across chat, responses, and messages
- manual tools, typed tools backed by `schemars`, and OpenRouter server tools such as `openrouter:web_search` and `openrouter:datetime`
- multimodal chat content, including image, audio, video, and file parts
- model discovery, provider discovery, app rankings, task classifications, unified benchmarks, embeddings, and ZDR endpoints
- typed generation metadata, model voice/benchmark/link metadata, workspace I/O logging controls, video callback URL support, and file upload/download workflows
- explicit chat prompt-cache breakpoints and static predictions, image provider routing controls, conditional model pricing, and image-only video generation requests
- assistant-message model annotations, transcription speaker labels, Anthropic compaction/dynamic-tool blocks, and round-tripped BYOK controls for guardrail/workspace budgets
- management-key workflows for keys, workspace-scoped keys, preset reads/writes, analytics, BYOK provider credentials, observability destinations, auth codes, organization members, workspaces, workspace budgets, workspace member listing/mutation, guardrails, guardrail content filters, workspace-scoped guardrails, and activity, plus API-key-authenticated credits and generation metadata/content endpoints

For deeper examples, prefer the runnable examples in [`examples/`](examples) over long README snippets.

### Server Tools

OpenRouter server tools use the same `ServerTool` type across chat completions, Responses API, Anthropic-compatible Messages, and preset creation request bodies:

```rust
use openrouter_rs::{
    api::chat::{ChatCompletionRequest, Message},
    types::{Role, ServerTool},
};
use serde_json::json;

let request = ChatCompletionRequest::builder()
    .model("openai/gpt-5")
    .messages(vec![Message::new(Role::User, "Find current OpenRouter docs.")])
    .server_tool(ServerTool::web_search_with_parameters(json!({
        "max_results": 3
    })))
    .force_server_tool("openrouter:web_search")
    .build()?;
```

### Typed Responses Streaming

`client.responses().stream(...)` yields raw events. Call `into_typed()` on one to match on typed deltas, output items, and terminal events:

```rust
use futures_util::StreamExt;
use openrouter_rs::api::responses::ResponsesTypedStreamEvent;

let mut stream = client.responses().stream(&request).await?;
while let Some(event) = stream.next().await {
    match event?.into_typed() {
        ResponsesTypedStreamEvent::OutputTextDelta(text) => print!("{}", text.delta),
        ResponsesTypedStreamEvent::OutputItemDone(done) => history.push(done.item.into()),
        ResponsesTypedStreamEvent::Unknown(raw) => eprintln!("unhandled: {}", raw.event_type),
        _ => {}
    }
}
```

See [`examples/stream_response_with_tools.rs`](examples/stream_response_with_tools.rs) for a complete agent turn with error handling.

## Examples

The repo includes runnable examples for the highest-value workflows:

### Application Patterns

| Example | Focus |
| --- | --- |
| [`examples/axum_chat_gateway.rs`](examples/axum_chat_gateway.rs) | Local Axum gateway with JSON and SSE chat, bounded requests, usage forwarding, and disconnect handling |
| [`examples/typed_tool_agent.rs`](examples/typed_tool_agent.rs) | Practical typed-tool agent loop with explicit tool dispatch |
| [`examples/domain_chat_completion.rs`](examples/domain_chat_completion.rs) | Canonical `chat()` request with the domain-oriented client |
| [`examples/custom_http_client.rs`](examples/custom_http_client.rs) | Inject a custom `reqwest::Client` (proxies, timeouts, middleware) |

### Tokio Streaming

| Example | Focus |
| --- | --- |
| [`examples/stream_chat_completion.rs`](examples/stream_chat_completion.rs) | Stream chat deltas into a Tokio task/stdout |
| [`examples/stream_chat_with_tools.rs`](examples/stream_chat_with_tools.rs) | Tool-aware streaming aggregation plus a second round after execution |
| [`examples/stream_response.rs`](examples/stream_response.rs) | `responses()` streaming |
| [`examples/stream_response_with_tools.rs`](examples/stream_response_with_tools.rs) | Typed `responses()` agent turn: live text, function calls, and replayed output items |
| [`examples/stream_messages.rs`](examples/stream_messages.rs) | `messages()` streaming |

### API Surface Demos

| Example | Focus |
| --- | --- |
| [`examples/basic_tool_calling.rs`](examples/basic_tool_calling.rs) | Manual tool-calling loop |
| [`examples/typed_tool_calling.rs`](examples/typed_tool_calling.rs) | Typed tools with generated schema |
| [`examples/create_response.rs`](examples/create_response.rs) | `responses()` create |
| [`examples/create_response_with_tools.rs`](examples/create_response_with_tools.rs) | Typed `responses()` agent turn: function calls and replayed output items |
| [`examples/create_message.rs`](examples/create_message.rs) | `messages()` create |
| [`examples/create_rerank.rs`](examples/create_rerank.rs) | `rerank().create(...)` |
| [`examples/create_speech.rs`](examples/create_speech.rs) | `audio().speech().create(...)` |
| [`examples/create_transcription.rs`](examples/create_transcription.rs) | `audio().transcriptions().create(...)` |
| [`examples/create_image_generation.rs`](examples/create_image_generation.rs) | `images().create(...)` |
| [`examples/create_video_generation.rs`](examples/create_video_generation.rs) | `videos().create(...)` |
| [`examples/create_embedding.rs`](examples/create_embedding.rs) | `models().create_embedding(...)` |
| [`examples/domain_batches.rs`](examples/domain_batches.rs) | `batches().create(...)` |
| [`examples/domain_vault.rs`](examples/domain_vault.rs) | `vault().list_connections_for_intern(...)` |
| [`examples/domain_decisions.rs`](examples/domain_decisions.rs) | `decisions().create_v1(...)` |
| [`examples/domain_management_api_keys.rs`](examples/domain_management_api_keys.rs) | API-key management via `management()` |
| [`examples/list_byok_keys.rs`](examples/list_byok_keys.rs) | `management().list_byok_keys(...)` |
| [`examples/list_observability_destinations.rs`](examples/list_observability_destinations.rs) | `management().list_observability_destinations(...)` |
| [`examples/list_organization_members.rs`](examples/list_organization_members.rs) | Organization members/settings and external-user registration listing |
| [`examples/list_workspaces.rs`](examples/list_workspaces.rs) | `management().list_workspaces(...)` |
| [`examples/exchange_code_for_api_key.rs`](examples/exchange_code_for_api_key.rs) | PKCE/auth-code flow |
| [`examples/send_completion_request.rs`](examples/send_completion_request.rs) | Legacy completions (`legacy-completions` required) |

Typical local usage:

```bash
export OPENROUTER_API_KEY=sk-or-v1-...

cargo run --example axum_chat_gateway
cargo run --example domain_chat_completion
cargo run --example stream_chat_completion
cargo run --example typed_tool_agent
cargo run --example typed_tool_calling
cargo run --example create_response
cargo run --example create_message
cargo run --example create_rerank
cargo run --example create_speech
cargo run --example create_transcription
cargo run --example create_image_generation
cargo run --example create_embedding
cargo run --example list_byok_keys
cargo run --example list_observability_destinations
cargo run --example custom_http_client
```

For shell and CI automation recipes built around the companion CLI, see [`docs/operations/cli-automation-workflows.md`](docs/operations/cli-automation-workflows.md).

### Continuing a chat after tool calls

Retain the response message before appending tool results so signed/encrypted reasoning
and other modeled assistant metadata survive the next `client.chat().create(...)` call:

```rust,ignore
if let Some(message) = choice.message() {
    messages.push(openrouter_rs::api::chat::Message::try_from(message)?);
}
// Then append Message::tool_response(...) for each tool call.
```

`Choice::message()` returns `None` for streaming and legacy text choices. The conversion
preserves modeled response fields and rejects missing/unsupported roles; response content
parts retain the SDK's existing text normalization. See `examples/typed_tool_agent.rs`.
`ReasoningDetail::summary` and `content()` expose `reasoning.summary` blocks.
For streaming tool loops, `examples/stream_chat_with_tools.rs` collects text/reasoning
and retains reasoning-detail objects in arrival order before sending tool results.

Prompt-cache usage is available through `response.usage` → `prompt_tokens_details` →
`cached_tokens` / `cache_write_tokens`. These are optional provider-reported counts;
missing data is not evidence of a cache miss. The same usage type is used for streaming.

## CLI Companion

This workspace also contains [`crates/openrouter-cli`](crates/openrouter-cli), a companion CLI for profile resolution, discovery, management, and usage/billing workflows.

Examples:

```bash
cargo run -p openrouter-cli -- --help
cargo run -p openrouter-cli -- profile show
cargo run -p openrouter-cli -- models list --category programming
cargo run -p openrouter-cli -- keys list --include-disabled
cargo run -p openrouter-cli -- workspaces list --limit 20
cargo run -p openrouter-cli -- usage activity --date 2026-03-01
```

See [`crates/openrouter-cli/README.md`](crates/openrouter-cli/README.md) for the full command surface and config/auth precedence rules.
For copy-paste shell/CI recipes, see [`docs/operations/cli-automation-workflows.md`](docs/operations/cli-automation-workflows.md).

## Project Status

- Community-maintained third-party SDK; not affiliated with OpenRouter
- Canonical docs and examples prefer the domain clients over older flat helpers
- Accepted endpoint coverage is tracked against the current OpenAPI snapshot, and the current baseline is reviewed, with `140 / 154` operations implemented at the SDK surface and 14 newer operations deferred
- Live integration coverage and gaps are published in [`docs/operations/official-endpoint-test-matrix.md`](docs/operations/official-endpoint-test-matrix.md)
- Migration guidance for the `0.9.x -> 0.10.0` public-model future-proofing release, the `0.8.x -> 0.9.0` audio speech release, the `0.7.x -> 0.8.0` transport/error-surface release, and the archived `0.5.x -> 0.6.x` naming guide lives in [`MIGRATION.md`](MIGRATION.md)
- Legacy `POST /completions` support remains available behind the `legacy-completions` feature

### 🔁 0.10 Public Model Migration

Full migration guide: [`MIGRATION.md`](MIGRATION.md)

- High-churn public SDK request, response, metadata, usage, pricing, discovery, streaming, and upstream taxonomy types are `#[non_exhaustive]`
- Replace affected struct literals with builders, constructors, helpers, or serde deserialization
- Add wildcard arms when matching affected public enums outside the crate
- Use constructors such as `ResponseUsage::new(...)`, `ToolCall::new(...)`, `FunctionCall::new(...)`, and `JsonSchemaConfig::new(...)` for small helper/test fixtures
- This source-level break lands in `0.10.0`

### 🔁 0.9 Audio Speech Migration

- `client.tts().create(...)` -> `client.audio().speech().create(...)`
- `api::tts::TtsRequest` -> `api::audio::SpeechRequest`
- `api::tts::TtsResponseFormat` -> `api::audio::SpeechResponseFormat`
- `api::tts` remains as a deprecated compatibility module, but new examples and docs use `api::audio`
- Newly added and high-churn public request/response structs use builder construction and may be marked `#[non_exhaustive]`; prefer request builders over struct literals

### 🔁 0.8 Transport/Error Migration

Full migration guide: [`MIGRATION.md`](MIGRATION.md)

- `OpenRouterError::HttpRequest(surf::Error)` -> `OpenRouterError::HttpRequest(HttpRequestError)`
- `ApiErrorContext.status: surf::StatusCode` -> `ApiErrorContext.status: http::StatusCode`
- `openrouter_rs::utils::{with_bearer_auth, with_request_metadata, with_client_request_headers, handle_error}` -> caller-owned transport helpers or direct use of the canonical domain clients
- No API migration is required if you only use `OpenRouterClient` plus `chat()`, `responses()`, `messages()`, `rerank()`, `audio()`, `images()`, `videos()`, `files()`, `models()`, `management()`, and `legacy()`

### 🔁 0.6 Naming/Pagination Migration

Full migration guide: [`MIGRATION.md`](MIGRATION.md)

- `models().count()` -> `models().get_model_count()`
- `models().list_for_user()` -> `models().list_user_models()`
- `management().exchange_code_for_api_key(...)` -> `management().create_api_key_from_auth_code(...)`
- `management().list_guardrails(offset, limit)` -> `management().list_guardrails(Some(PaginationOptions::with_offset_and_limit(offset, limit)))`
- `client.list_api_keys(offset, include_disabled)` -> `management().list_api_keys(Some(PaginationOptions::with_offset(offset)), include_disabled)`

`0.6.0` removed the transitional aliases above; use the canonical method names shown here.

## Development

Prefer the `just` recipes so local work stays aligned with CI:

```bash
just quality
just quality-ci
just test-live-contract
OPENROUTER_MANAGEMENT_KEY=... just test-live-contract-management
```

Focused commands:

- `just test-unit`
- `just test-lib`
- `just test-doc`
- `just test-integration-subsets`
- `just test-cli`
- `just check-migration-docs`
- `just test-migration-smoke`
- `just test-integration`

Environment and model-pool details live in [`tests/integration/README.md`](tests/integration/README.md). A starter env file lives at [`.env.example`](.env.example).

## Docs Map

Start with [`docs/README.md`](docs/README.md) for grouped navigation across root docs, `docs/`, `specs/`, and subsystem READMEs.

### Users And Setup

- [`MIGRATION.md`](MIGRATION.md) for upgrade guidance across breaking SDK changes
- [`crates/openrouter-cli/README.md`](crates/openrouter-cli/README.md) for CLI behavior, examples, and auth/config precedence
- [`CHANGELOG.md`](CHANGELOG.md) for release-by-release history

### Contributors And Project Policies

- [`CONTRIBUTING.md`](CONTRIBUTING.md) for contributor workflow and review expectations
- [`docs/policies/maintenance-policy.md`](docs/policies/maintenance-policy.md) for release, MSRV, and breaking-change policy
- [`docs/policies/compatibility-update-policy.md`](docs/policies/compatibility-update-policy.md) for upstream compatibility reporting cadence, templates, and update rules
- [`SECURITY.md`](SECURITY.md) for vulnerability reporting
- [`SUPPORT.md`](SUPPORT.md) for support boundaries and issue-reporting guidance

### Design And Roadmap

- [`docs/design/generated-core-architecture.md`](docs/design/generated-core-architecture.md) for the generated-core plus idiomatic-wrapper design baseline
- [`docs/design/http-transport-migration.md`](docs/design/http-transport-migration.md) for the historical design baseline behind the completed `reqwest + rustls` transport migration

### Operations, Validation, And Distribution

- [`docs/operations/official-endpoint-test-matrix.md`](docs/operations/official-endpoint-test-matrix.md) for endpoint-by-endpoint implementation and test status
- [`docs/operations/openapi-drift-reporting.md`](docs/operations/openapi-drift-reporting.md) for weekly upstream-spec drift detection and baseline refresh workflow
- [`docs/operations/cli-automation-workflows.md`](docs/operations/cli-automation-workflows.md) for JSON-first shell and CI recipes built around `openrouter-cli`
- [`tests/integration/README.md`](tests/integration/README.md) for live test pools and env switches
- [`docs/community/awesome-openrouter/README.md`](docs/community/awesome-openrouter/README.md) for the Awesome OpenRouter submission kit and directory-safe assets

## 📈 Release History

### Unreleased

### Version 0.31.0 *(Latest)*

- OpenRouter OpenAPI schema alignment (#331): `ServerToolUseDetails::web_fetch_requests` and `ImageGenerationUsage::server_tool_use` for provider-native web fetch tool counts, `PricingOverride::min_unit_index`, `Endpoint` and `PublicEndpoint::allowed_passthrough_parameters`, and `ImageCapabilityDescriptor::{min_edge, max_edge, max_pixels}`.

### Version 0.30.0

- Typed Responses API stream events through `ResponsesStreamEvent::into_typed()`, with an `Unknown` fallback that keeps the raw event, plus `ResponsesResponse::{typed_error, incomplete_reason}` and `ResponsesError`.
- Runnable typed Responses API tool-calling examples for both non-streaming (`examples/create_response_with_tools.rs`) and streaming (`examples/stream_response_with_tools.rs`) agent loops.

### Version 0.29.0

- Additive typed Responses API items (`ResponsesInputItem`, `ResponsesOutputItem` with `Unknown(Value)` fallback and lossless replay via `From<ResponsesOutputItem> for ResponsesInputItem`, `ResponsesFunctionTool`, and `ResponsesUsage`) alongside existing raw `Value` fields.
- Management-key CRUD for organization-wide API key tag key definitions (`/api-key-tags*`) and workspace shadow routing rules and target discovery (`/routing/shadow-rules*`).
- Product feedback submission (`POST /feedback`) supporting both API-key and anonymous calls, plus stable OpenAPI schema additions across credits, key data policies, guardrails (`enforce_verified_zdr`), organization/workspace tag policies, generation metadata, benchmarks, endpoint realtime telemetry, video offsets/FPS, image edit details, and prompt cache write token details.

### Version 0.28.0

- Submit speech and image jobs with `create_job` and use `poll_job(&job)` to follow the regional polling URL.
- Check storage usage with `files().usage(...)` and use `decisions().create_v1(...)` for stable Decisions.
- Manage workspace provider routing with conditional updates and deletes in the enterprise private beta.
- Select OAuth workspaces by resource URL, name guardrail filters, configure video quality and fallbacks, and inspect per-request costs. See the [0.28.0 migration guide](MIGRATION.md#027x-to-0280).

### Version 0.27.0

- Added 17 OpenAPI operations for batch cancellation, transcription and rerank catalogs, capacity policies, SCIM policy assignments, and SCIM organization role mappings.
- Added API key tags and analytics grouping, speech timings, track separation and SSE, Messages MCP configuration, TEE routing, and updated image, video, and model metadata.
- Requires `serde_json` 1.0.157 or later for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.
- **Breaking change** — Remove uses of `ExternalApiKeyIdentity::api_key` and use `ExternalApiKeyIdentity::new(user)`. See the [0.27.0 migration guide](MIGRATION.md#026x-to-0270).

### Version 0.26.1

- Added `client.batches().get_results(...)` (`BatchResultsParams`, `BatchResultsPageResponse`) for cursor-paginated batch results (`GET /batches/{id}/results`).
- Added `is_exclusive` on BYOK credentials, `allow_provisional_providers` and `allow_safety_retention_openai` on guardrails and model-availability policies, and `creator_user_id` filtering on `GET /keys`.
- Added `SpeechResponseFormat::Wav`, `SpeechOutputDelivery` (`stream` / `url`), and `client.audio().speech().create_with_delivery(...)` for signed-URL or raw-byte speech delivery, plus `ResponsesRequest::context_management` (`ResponsesContextManagement`).
- Accepted the 2026-12-01 OpenAPI snapshot (`166 / 177` documented endpoints implemented) and aligned credit purchase docs with the canonical MPP flow while retaining optional x402 fields non-breakingly.

### Version 0.26.0

- Credit purchases support MPP and x402 challenges, signed retries and recovery. Use an organization management key and reuse the original idempotency key for retries.
- Key updates preserve spending limits when the limit is omitted. Streaming stops at the terminal marker and preserves reasoning and tool-call deltas.
- Messages accept tool search results in conversation history. Batches support storage URIs and image generation supports signed output URLs.
- **Breaking changes** affect credit purchases, preset and guardrail workspace arguments, workspace logging fields, batch inputs and image outputs. See the [0.26.0 migration guide](MIGRATION.md#025x-to-0260).

### Version 0.25.0

- Added the guardrail policy family: account-wide and per-workspace budget, model-availability and moderation policies with assignments, plus API-key/member policy assignment reads and changes (23 operations on `management()`).
- Added agent credit purchases (`POST /credits/purchases`, `GET /credits/purchases/{id}`), `client.tools()` for the server tool catalog, a `models().list` `endpoints` filter, image frame/markup/gif controls, and `ServerTool::mcp()`.
- **Breaking:** `CreateAuthCodeRequest` dropped the upstream-removed `spawn_agent`/`spawn_cloud`, and `create_*_preset(...)` now takes `workspace_id: Option<&str>`. See the [migration notes](MIGRATION.md#024x---unreleased-guardrail-policies-and-two-small-removals).
- SDK coverage is `158 / 169` documented endpoints (`93.5%`) and live coverage `27 / 169`; `/tools` reads run in the read-only contract suite.

### Version 0.24.0

- Accepted the November 3 OpenAPI snapshot: `Model`/`UserModel` expose `endpoints`, ZDR endpoints expose `safety_retention`, and Responses requests can opt into OpenAI access programs. `POST /api/alpha/extractions` stays deferred.
- **Breaking:** private providers dropped `data_policy` upstream, so `PrivateProviderDataPolicy` and the `data_policy` fields are removed. See the [0.24 migration notes](MIGRATION.md#023x---0240-private-providers-drop-data_policy).
- The [endpoint matrix](docs/operations/official-endpoint-test-matrix.md) now matches the shipped surface again, and `test_real_tool_call` runs in the live workflow instead of being skipped everywhere.

### Version 0.23.0

- **Breaking:** One entry path per endpoint family: the 162 `api::*` endpoint functions and 109 flat `OpenRouterClient` methods are gone, so every call honours the configured client. See the [0.23 migration notes](MIGRATION.md#022x---0230-one-entry-path-per-endpoint-family).
- **Breaking:** Transport failures carry `HttpRequestErrorKind`, the request URL, and `retry_after`; streaming has one event model (`UnifiedStreamEvent`) whose terminal event carries assembled `tool_calls` and typed `usage`.
- **Breaking:** Upstream drift accepted in the same release: `client.interns()` is removed, `/end-users*` became `/external-users*`, and `management()` gained `/private-providers*`.
- Reasoning setters keep the request valid: `reasoning_effort` and `reasoning_max_tokens` are mutually exclusive, as the API requires.
- Accepted drift fills gaps that were silently dropped: guardrail harness flag, prompt-cache breakpoint `ttl`, `GET /models/user` `client` filter, and vault routing metadata.

### Version 0.22.0

- Preserve `reasoning_content`/`reasoning_text` across chat responses, raw deltas and request replay; expose completion-token details.
- Decode choices by shape with useful errors, accept omitted tool-call types, and preserve structured API errors with string codes.
- **Breaking:** Choice error codes are now `Option<ErrorCode>` and upstream chat cost fields are `Option<f64>`. See the [migration guide](MIGRATION.md#021x---0220-lenient-chat-completion-decoding).

### Version 0.21.1

- Expose `FinishReason::as_str` to read wire names directly, including unknown provider finish reasons.

### Version 0.21.0

- Added opt-in WASI 0.3 HTTP transport for `wasm32-wasip2`, including streaming and `Send` futures, plus `From<HttpRequestError> for OpenRouterError`.
- **Breaking:** Raised the SDK and workspace CLI MSRV to Rust 1.93. Consumers using `default-features = false` must explicitly enable `reqwest` or `wasip3`; see the [0.21 migration notes](MIGRATION.md#0200---0210-http-backend-features).
- Preserved native reqwest charset/BOM decoding and added real-host WASI coverage for multipart, binary responses, errors, incremental SSE and cancellation.

### Version 0.20.0

- **Breaking:** Upgraded the HTTP transport to `reqwest 0.13`; `.http_client(...)` now accepts only a `reqwest 0.13` client. Default native TLS uses platform certificate verification and AWS-LC, and the SDK's direct Tokio features narrowed to `io-util`. See the [0.20 migration notes](MIGRATION.md#019x---0200-compatibility-notes).
- Added intern icon and vault connection reads, plus the October 20 schema surface: Batch callback/expiry/provider metadata, endpoint service tiers and diarization, guardrail safety-retention controls with clear builders, observability cost-allocation broadcasting, video signed URLs, image privacy controls, and Responses `stop`.
- Accepted the October 20 OpenAPI snapshot (`140 / 153` operations implemented; 13 deferred), forwarded vault attribution headers, and added adoption-metrics plus Axum streaming coverage.

### Version 0.19.0

- Added Intern daemon signing with an OIDC session carrying `vault:read`, BYOK declared regions, key budgets/last-used timestamps, expired-key filters, workspace moves and video expiration.
- Added speech turn input/instructions, portable deferred-tool controls across Chat/Messages/Responses, chat function deferral and Messages tool-search result blocks.
- **Breaking:** `SpeechRequest::input` (including the TTS alias) now uses `SpeechInput` for text or turns. Existing text builder calls work unchanged; direct field access needs the [0.19 migration notes](MIGRATION.md#018x---0190-compatibility-notes).
- Added explicit key-limit clearing and preserved existing PATCH clear operations through JSON round trips. Corrected the legacy reasoning test and accepted the October 13 OpenAPI snapshot (`138 / 151` implemented; 13 deferred).

### Version 0.18.0

- Added prompt-cache usage details and assistant-message replay helpers that preserve modeled metadata, including reasoning summaries, signed/encrypted reasoning, and null content. Updated non-streaming and streaming tool-agent examples to retain context.
- Added end-user registration management and organization settings, plus Batch fallback, audio provider, and activity cache-token fields. Preserved generic server-tool request types.
- Accepted the October 6 OpenAPI review with `136 / 149` operations implemented and 13 explicitly deferred. Absent reasoning text/data fields now serialize as omitted rather than null.

### Version 0.17.0

- Added asynchronous Batch APIs, Intern invocation/daemon access, shared provider options, audio URL/image references, transcription metadata, and SCIM filters.
- Hardened credential response errors, forwarded Batch/Intern/SCIM attribution headers, and rejected empty audio URLs.
- Deprecated daemon-access and Coinbase charge aliases with documented replacements; retained compatibility entry points. Accepted the September 30 OpenAPI review with `129 / 142` operations implemented and 13 explicitly deferred.

### Version 0.16.0

- Added typed Intern lifecycle and streaming chat, workspace/intern vault secrets, and Decisions/System One domain clients, with runnable examples.
- Accepted the 2026-09-23 OpenAPI drift across all `122 / 122` operations, including current API-key, BYOK, audio, embedding, image, message, rerank, video, workspace, generation, and model-endpoint schemas.

### Version 0.15.0

- Added container files, workload OAuth token exchange/signing keys, SCIM sync jobs, regional management controls, and expanded message/model fields. Accepted the 2026-09-08 OpenAPI review with `105 / 105` tracked operations.

- Added session-cost datasets, single-interval workspace budgets, activity workspace filters, benchmark search filters, speech voice cloning, observability generation broadcast flags, and stored generation content errors.
- **Breaking:** `ByokKey::workspace_id` is now optional, and `delete_workspace(...)` takes an optional `confirm_default_workspace_deletion` argument.
- Accepted the 2026-08-17 OpenAPI drift review and restored tracked endpoint coverage to `97 / 97`.

### Version 0.14.0

- Tool-aware chat streaming now preserves provider-supplied tool-call indices without inventing missing values, and `FinishReason::Other` keeps unknown provider finish reasons forward-compatible.
- Added SCIM group and group-role mapping management plus provider-aware Files API support.
- Accepted the 2026-08-03 OpenAPI drift review and restored tracked endpoint coverage to `95 / 95`.

### Version 0.13.0

- Added explicit prompt-cache controls, static predicted output, image provider routing, conditional pricing overrides, cache-creation usage details, and guardrail `flag` actions.
- Added assistant-message model annotations, BYOK-aware guardrail/workspace budgets, workspace default guardrail IDs, transcription speaker labels, and Anthropic compaction/dynamic-tool blocks.
- Enabled image-only video requests and kept the accepted OpenAPI snapshot at `89 / 89` through the 2026-07-28 review.
- **Breaking:** workspace budget upserts now return `UpsertWorkspaceBudgetResponse`; read the budget from `.data`.
- **Breaking:** direct construction or matching of `ContentPart::Text` must account for `prompt_cache_breakpoint`; prefer the provided constructors or `..` patterns.

### Version 0.12.0

- Added OpenRouter server-tool request helpers for chat completions, Responses API, Anthropic-compatible Messages, and preset creation request bodies.
- Added management-key SDK support for generation feedback and workspace member listing.
- Added model/rankings filters, analytics classifier controls, verbose transcription fields, XAI ZDR policy, routed service tiers, server-tool reasoning details, and image text chunks.
- Accepted OpenAPI drift through 2026-07-14 and restored tracked endpoint coverage to `89 / 89`.

### Version 0.11.1

- Accepted OpenRouter's new `max` reasoning effort and preserved future provider-defined effort strings in model metadata, keeping `/models` deserialization and CLI model listing forward-compatible with upstream taxonomy additions.
- Hardened scheduled live Responses checks so transient runtime statuses stay service warnings while completed empty outputs, SDK deserialization failures, and non-retryable API errors remain hard failures.

### Version 0.11.0

- Added typed SDK coverage for image generation, files, analytics, app rankings, task classifications, unified benchmarks, singular model lookup, rankings-daily, preset listing/readback/versioning, workspace budgets, and expanded model filters.
- Added automatic prompt caching request support through top-level `cache_control` builders for chat completions and Responses API requests.
- Refreshed multimodal and metadata schemas, including rerank image-only document echoes, nullable model/generation metadata, Responses debug options, and Anthropic Messages system-role helpers.
- Accepted OpenAPI drift through the 2026-06-29 review and restored the tracked endpoint snapshot to `87 / 87`.

### Version 0.10.0

- Marked high-churn public SDK request, response, metadata, usage, pricing, discovery, streaming, and upstream taxonomy types as `#[non_exhaustive]`; use builders, constructors, helpers, serde deserialization, or wildcard enum arms when migrating from `0.9.x`.
- Added typed SDK coverage for audio transcriptions, BYOK provider credentials, observability destinations, multimodal embedding media parts, experimental response metadata, and model/generation metadata refreshes.
- Added `OpenRouterClientBuilder::http_client(...)` for injecting a custom `reqwest::Client` while preserving the default transport when omitted.
- Accepted OpenAPI drift through the 2026-05-19 review and restored the tracked endpoint snapshot to `62 / 62`, while preserving OpenRouter metadata on normalized API errors and Anthropic Messages stream stop events.

### Version 0.9.0

- Added the canonical `audio().speech()` SDK surface for official `/audio/speech`, with deprecated `tts()` compatibility aliases.
- Expanded workspace, workspace-scoped keys/guardrails, workspace I/O logging, generation content/metadata, and video callback coverage while keeping the endpoint snapshot at `51 / 51`.
- Marked high-churn public types as builder-first/future-proof and documented the `0.8.x -> 0.9.0` migration path.

### Version 0.8.1

- Added typed `POST /tts` support with the canonical `tts()` client surface and a runnable example.
- Added live smoke coverage for `POST /rerank` and `GET /organization/members`, and restored the repo snapshot to `43 / 43` accepted OpenAPI endpoints.
- Added `openrouter-cli organization members list` and aligned the CLI/docs surface with the latest management coverage.

### Version 0.8.0

- Completed the SDK transport migration to `reqwest + rustls` and removed the legacy `surf` / `curl` dependency chain.
- Made the public HTTP error surface backend-neutral and documented the `0.7.x -> 0.8.0` breaking changes.
- Expanded the repo snapshot with rerank, video, and organization-member coverage plus refreshed examples and CLI automation docs.

### Version 0.7.0

- Removed the SDK-level config surface and kept file/profile config out of the core crate.
- Standardized the canonical domain-oriented client docs around the `0.7.x` API surface.
- Improved error normalization for `HTTP 200` payloads that actually contain API error bodies.

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the full contributor workflow.

At a minimum, if you change public API surface, examples, or docs:

- update the relevant README/docs in the same change
- run `just quality`
- run `just quality-ci` if you touched migration docs, CLI behavior, or CI-aligned release/test flows

Related policies:

- [`docs/policies/maintenance-policy.md`](docs/policies/maintenance-policy.md)
- [`SECURITY.md`](SECURITY.md)
- [`SUPPORT.md`](SUPPORT.md)

## License

MIT. See [LICENSE](LICENSE).
