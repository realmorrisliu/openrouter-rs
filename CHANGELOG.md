# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.31.0] - 2026-12-29

### Added

- OpenRouter OpenAPI schema alignment (#331):
  - `ServerToolUseDetails::web_fetch_requests` and `ImageGenerationUsage::server_tool_use` for provider-native web fetch tool counts.
  - `PricingOverride::min_unit_index` for unit-indexed pricing override thresholds.
  - `Endpoint::allowed_passthrough_parameters` and `PublicEndpoint::allowed_passthrough_parameters` for STT `provider.options` passthrough discovery.
  - `ImageCapabilityDescriptor::{min_edge, max_edge, max_pixels}` for reference image dimension limits.

## [0.30.0] - 2026-12-25

### Added

- Typed Responses API stream events: `ResponsesStreamEvent::into_typed()` returns a `ResponsesTypedStreamEvent` covering text, refusal, reasoning and function-argument deltas, output items, and the terminal and error events. Other events and unexpected shapes stay available unchanged as `Unknown(ResponsesStreamEvent)`. The raw `stream()` output is unchanged.
- `ResponsesResponse::{typed_error, incomplete_reason}` and `ResponsesError`, which carries OpenRouter's `error_type`.
- Runnable `examples/create_response_with_tools.rs` and `examples/stream_response_with_tools.rs` showing tool-calling turns with the typed Responses API items and stream events.

## [0.29.0] - 2026-12-23

### Added

- Additive typed Responses API models and helpers: `ResponsesInputItem`, `ResponsesOutputItem` (with `Unknown(Value)` fallback and lossless replay via `From<ResponsesOutputItem> for ResponsesInputItem` and flattened `extra` maps), `ResponsesOutputContent`, `ResponsesFunctionTool`, `ResponsesUsage`, `ResponsesRequestBuilder::{input_items, input_item, function_tool, function_tools}`, and `ResponsesResponse::{output_items, typed_usage, output_text}`.
- Organization-wide API key tag key management (`list_api_key_tags`, `create_api_key_tag`, `get_api_key_tag`, `update_api_key_tag`, `delete_api_key_tag`) on `client.management()`.
- Workspace shadow routing rules and target discovery (`list_shadow_rules`, `create_shadow_rule`, `list_shadow_rule_targets`, `get_shadow_rule`, `update_shadow_rule`, `delete_shadow_rule`) on `client.management()`.
- Product feedback submission (`submit_product_feedback` for `POST /feedback`, supporting both API-key and anonymous calls) on `client.management()`.
- Stable OpenAPI schema fields across existing endpoints: `CreditsData::{grant_credits, grant_usage}`, `ApiKeyDetails::data_policy`, `enforce_verified_zdr` on guardrails and model-availability policies, `ApiKeyTagPolicy` on organization settings and workspaces (plus `Workspace::shadow_api_key_hash`), `GenerationData::metadata`, benchmark `coding_agent_index`/`coding_agent_name`, `ModelReasoning::persistent`, endpoint `realtime` telemetry, `VideoUrl::{start_offset, end_offset, fps}`, `ImageGenerationRequest::image_edit_details`, `PromptTokensDetails::cache_write_tokens_details`, and `VaultInternConnection::can_suggest_link`.

### Changed

- `UpdateOrganizationSettingsRequest::is_filtered_model_catalog_enabled` is now optional (`Option<bool>`) so callers can update `api_key_tag_policy` independently.

## [0.28.0] - 2026-12-15

### Added

- Submit speech and image jobs with `create_job` and follow their regional polling URLs with `poll_job(&job)`.
- Query file storage usage and call stable Decisions with assets and a reference date.
- Manage enterprise provider routing configurations with a management key, including conditional updates and deletes.
- Support workspace resource indicators for OAuth exchange, named guardrail filters, video quality and fallback controls, experimental reasoning settings, and per-request inference costs.

## [0.27.0] - 2026-12-08

### Added

- Batch cancellation, public transcription model discovery, and paginated rerank model discovery.
- Management-key operations for workspace capacity policies, SCIM group policy assignments and opt-outs, and SCIM organization role mappings. Existing budget, model-availability, and moderation policy creation can move existing assignments.
- API key tags on create, list, get, and update, plus tag filters and analytics tag-key grouping.
- Speech video references, word and character timings, track separation, and SSE delivery. Messages supports MCP server configuration and MCP tool blocks in conversation history.
- TEE routing preferences, image-only generation requests, video task selection, model modality and open weight metadata, generation billed duration, and organization-member external IDs.

### Security

- Require `serde_json` 1.0.157 or later for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

### Removed

- `ExternalApiKeyIdentity::api_key`, which upstream removed from API key creation. Use `ExternalApiKeyIdentity::new(user)`.

## [0.26.1] - 2026-12-01

### Added
- `client.batches().get_results(...)` with `BatchResultsParams` and `BatchResultsPageResponse` for paginated batch result retrieval (`GET /batches/{id}/results`).
- `is_exclusive` on `ByokKey`, `CreateByokKeyRequest`, and `UpdateByokKeyRequest`.
- `allow_provisional_providers` and `allow_safety_retention_openai` on `Guardrail`, `CreateGuardrailRequest`, `UpdateGuardrailRequest` (with `clear_*` support), and `GuardrailModelAvailabilityPolicyConfig`.
- `creator_user_id` filter on `ListApiKeysParams` (`GET /keys`).
- `SpeechResponseFormat::Wav`, `SpeechRequest::output_delivery` (`SpeechOutputDelivery`), `SpeechOutput`, `SpeechUrlResponse`, and `client.audio().speech().create_with_delivery(...)` for `POST /audio/speech` signed-URL or binary delivery.
- `ResponsesRequest::context_management` with `ResponsesContextManagement` (also available via `POST /presets/{slug}/responses`).

### Changed
- Aligned OpenAPI baseline and credit purchase docs with the 2026-12-01 upstream specification (MPP as canonical flow, retaining optional x402 compatibility fields non-breakingly); confirmed flexible surfaces already cover speech output `languages`, Responses `OutputItemToolSearchCall`, Batch `/v1/images/generations` payloads, and `503` credit purchase recovery metadata (`error.metadata.purchase_id`).

## [0.26.0] - 2026-11-24

### Fixed
- Preserve the one-time secret on API key creation, omit unrequested CLI key updates, validate spending limits, and encode key identifiers consistently.
- Omit credentials from debug and CLI configuration errors. Preserve retry delays on credential endpoints.
- End streams at the terminal marker, distinguish reasoning snapshots from deltas, and project function argument deltas onto unified tool events.
- Read back image-only video requests, collect binary downloads directly into the result buffer, and use wire-format finish reasons in the gateway example.
- Route qualified CLI model lookups directly to the single-model endpoint. Keep the deterministic tool tests offline and publish the SDK before creating its GitHub release.

### Added
- Credit purchases support the x402 challenge, signed retry, settlement receipt and recovery URL. MPP remains the default.
- Messages and preset Messages accept `tool_search_tool_result` history blocks with tool references or an error and optional cache control.
- Public speech model discovery and Markdown credit purchase guides. Presets support soft deletion and restoration in a chosen workspace.
- Batches accept a storage URI and expose the resulting output URI. Image generation supports signed URLs, expiry and layer metadata. Transcription accepts a prompt, and video generation exposes data policy preferences and fractional progress.
- New model benchmark range filters, strict tool schema filtering, nested text arrays for embeddings and chat reasoning mode/context. CLI global guardrail assignment lists accept `--workspace-id`.

### Breaking
- Passing `None` to `update_api_key` preserves the existing limit. Use `clear_limit()` on the typed request to remove it explicitly.
- Workspace logging flags and sampling rate are optional in responses, matching the service contract.
- Agent credit purchases use an organization management key, a caller-provided idempotency key and an optional signed payment credential. Callers handle either a payment challenge or an accepted purchase and poll using the purchase ID.
- Preset reads and global guardrail assignment lists take an optional workspace argument. Workspace ID is optional on guardrail policy requests and queries. Guardrail read filters expose enforcement state. Batch request sources and image output fields reflect the upstream alternatives. See `MIGRATION.md` for call-site changes.

## [0.25.0] - 2026-11-10

### Added
- `management()` now covers the `Guardrail Policies` family in new `api::guardrail_policies` types: account-wide policy CRUD, per-workspace budget/model-availability/moderation policy CRUD with assignments, and API key/member policy assignment reads and changes (23 operations, management key required).
- `CreditPurchase`, `CreateCreditPurchaseRequest`, `management().create_credit_purchase(...)` and `management().get_credit_purchase(...)` for `POST /credits/purchases` and `GET /credits/purchases/{id}`.
- `ListModelsParams` gained an `endpoints(...)` filter for `GET /models`.
- `ImageGenerationRequest` gained `frame_count`, `frame_duration_ms` and `markup`; `output_format` accepts `gif`.
- `ServerTool::mcp()` for the `openrouter:mcp` server tool.
- `client.tools()` covers the server tool catalog: `list(...)` with pagination and an `api_format` filter, and `get(name)` for one tool by canonical name or alias (`GET /tools`, `GET /tools/{name}`); typed engines, pricing rows and native-support counts replace the last `/tools*` gap in the endpoint matrix. Both reads now have key-gated live coverage in the read-only contract suite.

### Breaking
- `CreateAuthCodeRequest` no longer carries `spawn_agent`/`spawn_cloud`: upstream removed both fields from `POST /auth/keys/code`.
- `create_chat_completion_preset`, `create_response_preset` and `create_message_preset` take a `workspace_id: Option<&str>` argument and send it as the preset-inference `?workspace_id=` query, so a preset can be created in a chosen workspace. `None` keeps the previous behavior.

### Changed
- Reviewed the rest of the 2026-11-09 drift as already covered: new provider names and BYOK provider slugs, `tools_invoke` `api_type`, viewer roles, `openrouter:mcp` in `disabled_server_tools`, `deferred_tools` controls, Responses `compaction`/`mcp_*` output items, and the `openrouter-stealth-v1` reasoning format all sit on existing string or `Value` surfaces. Deferred: upstream's removal of `PUT /private-endpoints/{id}/parameters` and `/pricing` (never covered).

## [0.24.0] - 2026-11-03

### Added
- `Model` and `UserModel` now carry `endpoints`: the request API paths (`/api/v1/chat/completions`, `/api/v1/responses`, …) that serve the model.
- `PublicEndpoint` now carries `safety_retention`, which `GET /endpoints/zdr` sends for every endpoint.
- `ResponsesRequest` gained `access_programs(...)` with `AccessPrograms` for OpenAI Daybreak programs (`cyber`); the response echo stays readable through `ResponsesResponse::extra`.

### Breaking
- Upstream drift review (#291): `POST /private-providers`, `PATCH /private-providers/{id}`, and every private-provider response no longer carry `data_policy`. `PrivateProviderDataPolicy` and the `data_policy` fields on `PrivateProvider`, `CreatePrivateProviderRequest`, and `UpdatePrivateProviderRequest` are removed.

### Changed
- Reviewed the remaining 2026-11-02 drift as already covered: generation `extractions` modality and provider `provider_sort_order_mode`/`provider_sort_order_rank` stay flexible strings/`extra`, and Batch result bodies keep echoing through `Value`.

## [0.23.0] - 2026-10-30

### Fixed
- `Guardrail`, `CreateGuardrailRequest`, and `UpdateGuardrailRequest` now carry `enforce_first_party_harness_models`; the field was silently dropped on the response and could not be set.
- `PromptCacheBreakpoint` now carries `ttl`, so a per-breakpoint cache lifetime can be expressed (use `explicit_with_ttl(...)`).
- `VaultInternConnectionListResponse` now keeps the `routing` and `routing_text` fields the API returns for an intern's own key.
- `ChatCompletionRequestBuilder`'s reasoning setters now keep the configuration valid. `reasoning_effort(...)` and `reasoning_max_tokens(...)` were replacing the whole reasoning object, so the later call silently dropped the earlier field; the API rejects the two together ("Only one of \"reasoning.effort\" and \"reasoning.max_tokens\" can be specified"), so they are now mutually exclusive and the later call wins. `enable_reasoning()` and `exclude_reasoning()` compose with either selector, as the API accepts those modifiers alongside a budget.

### Breaking
- Upstream drift review (#285): `/end-users*` became `/external-users*` and the `/interns*` family is gone. `client.interns()` and every intern type are removed; the end-user surface is renamed to `*_external_user*`. `management()` gained the `/private-providers*` CRUD methods. `MIGRATION.md` maps each rename.
- Removed the 162 `api::<module>::<function>(base_url, api_key, …)` endpoint functions. Each built its own client, so a call silently ignored timeouts, proxies, TLS configuration, and attribution headers; every endpoint is now reachable only through a domain client. `MIGRATION.md` maps each removed function to its replacement.
- Removed the 109 flat `OpenRouterClient` methods; their domain-client equivalents are unchanged.
- `HttpRequestError` now carries a failure `kind` (`Timeout`, `Connect`, `Request`, `Body`, `Decode`, `Other`), the request `url`, and `is_timeout()`/`is_connect()`. The type stays `Clone + PartialEq + Eq` and backend-neutral; each backend fills in what it can distinguish.
- `ApiErrorContext` exposes `retry_after`, parsed from the `Retry-After` delta-seconds form.
- The unified terminal event maps each source's own token field names, so Responses and Messages streams report usage instead of dropping it.
- Removed `ToolAwareStream`, `StreamEvent`, and `ChatClient::stream_tool_aware`. `stream_unified` is the single event model; `UnifiedStreamEvent::Done` now carries assembled `tool_calls` and typed `usage`.
- An API error delivered inside a chat stream is now `OpenRouterError::Api` instead of a serialization error.
- `ChatCompletionRequest` stores one `tools: Option<Vec<ChatTool>>` list instead of separate function and server tool lists. `tools()` returns an iterator over `ChatTool`; `function_tools()` and `server_tools()` filter it. `ChatCompletionRequestBuilder::server_tools` now preserves function tools instead of replacing the list.
- Added an `Other(String)` variant to `Role`, `ObjectType`, and `AnthropicRole`, and marked `OpenRouterError` `#[non_exhaustive]`, so an unrecognized upstream value no longer fails the containing response.

### Changed
- `ListUserModelsParams` gained a `client` filter (`claude_code`, `claude_desktop`, `codex`) for `GET /models/user`.
- Every JSON endpoint now decodes through one shared success/error path, removing 116 `unreachable!()` call sites and the per-endpoint branch duplication.
- Endpoint functions take one `RequestContext` instead of repeating the transport, credential, and attribution arguments.
- Split `src/client.rs` into `client/{mod,domains,management}.rs`.
- Added `[package.metadata.docs.rs]` so published documentation builds with all features.
- Removed the unused `dotenvy_macro` dependency and the empty `src/generated/` placeholder module.

## [0.22.0] - 2026-10-25

### Added
- Added `reasoning_content` and `reasoning_text` to chat messages: decoded on response `Message` and streaming `Delta`, and sent on request `Message` (with `with_reasoning_content`/`with_reasoning_text`), so reasoning from OpenAI-compatible upstreams that use these fields round-trips through `Message::try_from`.
- Added `ResponseUsage::completion_tokens_details` (`CompletionTokensDetails` with `reasoning_tokens`, `audio_tokens` and `image_tokens`).

### Fixed
- A chat completion choice now decodes by its shape (`message`, `delta` or `text`), so a bad field reports its own error instead of "data did not match any variant of untagged enum Choice".
- A tool call without a `type` now decodes as a `"function"` call, as some providers omit it.
- A top-level API error with a string `code` now preserves its structured message: numeric strings become numeric API codes, while non-numeric strings yield `api_code: None`.

### Changed
- **Breaking:** `ErrorResponse.code` (the error inside a choice) is now `Option<ErrorCode>`, which takes the number OpenRouter sends or the string some upstream providers send. See [MIGRATION.md](MIGRATION.md#021x---0220-lenient-chat-completion-decoding).
- **Breaking:** `ResponseCostDetails::upstream_inference_completions_cost` and `upstream_inference_prompt_cost` are now `Option<f64>`, since OpenRouter can send `null` for them.

## [0.21.1] - 2026-10-25

### Added
- Made `FinishReason::as_str` public, so callers can read the wire name of any finish reason, including an unmodeled `FinishReason::Other`.

## [0.21.0] - 2026-10-24

### Added
- Added a `wasip3` feature that sends requests through the host's `wasi:http/client` (WASI 0.3), so the SDK runs in `wasm32-wasip2` components without reqwest. Streaming works, and the public futures and streams stay `Send`.
- Added `From<HttpRequestError> for OpenRouterError`.
- Added a real-host WASI transport smoke test and a native reqwest charset/BOM compatibility regression test.

### Changed
- **Breaking:** Raised the SDK and workspace CLI MSRV from Rust 1.85 to 1.93 to support WASI 0.3 component linking.
- **Breaking:** reqwest is now behind the default `reqwest` feature. Builds with default features are unchanged. A dependent that already set `default-features = false` must add `features = ["reqwest"]`; without a backend, the build fails with a message saying so.

## [0.20.0] - 2026-10-22

### Added
- Added intern icon reads through `client.interns().get_icon(...)` and vault intern connection reads through `client.vault().list_connections_for_intern(...)` (#273).
- Added Batch `callback_url`, `expires_at` and assigned `provider`; endpoint `service_tier`/`supports_diarization`; guardrail `allow_safety_retention_google`/`allow_safety_retention_other` with explicit clear builders; observability `broadcast_generation_cost_allocation`; video signed `urls`; image provider `data_collection`/`zdr`; intern `created_by_you`/`icon_sha256`; route-bound daemon signing (`route`, nonce and v2 signature); user-model `sort`; and Responses `stop` (#273).
- Added daily crates.io adoption snapshots with keyword rank, recent and trailing download totals, and published reverse-dependency counts, retained as GitHub Actions artifacts.
- Added `/chat/stream` to the Axum gateway example, with bounded inputs, a request deadline, usage forwarding, explicit terminal/error events, and HTTP disconnect tests; added an opt-in real-API tutorial smoke workflow.

### Changed
- **Breaking:** Upgrade the HTTP transport from `reqwest 0.12` to `0.13`. Applications that inject a custom `reqwest::Client` through `.http_client(...)` must use `reqwest 0.13` as well; see the [transport migration guide](MIGRATION.md#019x---0200-compatibility-notes).
- Switch the default native TLS configuration from bundled WebPKI roots and ring to platform certificate verification and AWS-LC. Linux deployments need an up-to-date OS CA bundle; macOS uses its native verifier.
- Reduce the SDK's direct Tokio features from `full` to `io-util`. Native HTTP requests still require a Tokio runtime; applications must declare any Tokio features they use instead of relying on the SDK to enable `full`.
- Put SDK installation, a complete Quick Start, and common workflows before detailed API coverage in the README; updated the community setup page to use maintained installation guidance.
- Vault list/store/delete/copy requests now forward the configured `HTTP-Referer`, `X-Title` and `X-OpenRouter-Categories` attribution headers, matching the declared endpoint parameters.
- Accepted issue #273 against the October 20 OpenAPI snapshot: `140 / 153` operations implemented; the existing 13 deferred operations remain deferred. Chat `alignment`/`safeguard_results`, Responses `openrouter:armor_blocked` items, Armor/alignment plugin configuration and Decisions `box` variants stay on existing flexible `Value`/`Plugin`/`HashMap` surfaces; new 408/409/499 statuses use the shared error parser.

### Fixed
- Made the typed-tool agent example fail on incomplete responses and exhausted limits, preserve correlated assistant/tool messages, and verify the real bounded tool loop with a configurable model and reasoning. Its tools return explicitly labeled demo fixtures.

### Security
- Require patched TLS dependencies on applicable targets: `rustls >= 0.23.46`, `rustls-webpki >= 0.103.16`, and `webpki-root-certs >= 1.0.10` for the bundled-root fallback. Applications must update their own lockfiles and rebuild; the SDK lockfile does not update downstream deployments or system trust stores.

## [0.19.0] - 2026-10-13

### Added
- Added Intern daemon request signing through `client.interns().sign_daemon(...)` and the deprecated `sign_daemon_access(...)` alias, requiring an `ori login --oidc` OAuth session with `vault:read`, with attribution headers, digest validation and credential-safe error handling (#264).
- Added BYOK `declared_region` and explicit clearing, authenticated-key budgets/effective budget, API-key `last_used_at`, expired-key list filters, workspace moves, and video `expires_at` (#264).
- Added speech turn input and top-level instructions, portable `deferred_tools` controls across Chat/Messages/Responses, chat function `defer_loading`, and Anthropic tool-search result blocks (#264).

### Changed
- Reviewed issue #264 against the October 13 OpenAPI snapshot: `138 / 151` operations implemented; the existing 13 deferred operations remain deferred. Flexible Responses/Batch input/output/tools, plugin options and provider strings carry remaining schema additions; end-user constraints and the 500-key guardrail assignment limit remain server-validated.
- **Breaking:** `SpeechRequest::input` now uses `SpeechInput` for text or ordered turns; existing `.input("text")` builder calls and text JSON retain their shape. Direct field access must handle the enum (see `MIGRATION.md`). Existing CLI key list/update calls retain their wire shapes; no CLI flags change.

### Fixed
- Added explicit API-key limit clearing and preserved null clear operations during JSON deserialization for API-key, BYOK, guardrail and observability PATCH requests, retaining existing public field types and builder methods.
- Corrected daemon-signing example and documentation to require an OIDC session credential instead of an ordinary API key, including the deprecated signing alias.
- Corrected the live legacy `include_reasoning` test: `true` maps to an empty reasoning config and does not guarantee reasoning output. Explicit enablement remains covered separately, with a unit regression for legacy flag serialization.

## [0.18.0] - 2026-10-07

### Added
- Exposed optional prompt-token cache read/write and audio/video counts through `ResponseUsage::prompt_tokens_details` (#260).
- Added `Choice::message()` and fallible conversion into chat request messages, retaining modeled assistant metadata, null content, and signed/encrypted reasoning for tool loops (#259).
- Added management-key end-user registration CRUD/list filters and organization settings through `client.management()`, including URL-encoded tracking IDs and soft deactivation (which does not block inference).
- Added Batch provider `allow_fallbacks`, audio speech/transcription provider `data_collection` and `zdr` fields, plus optional activity `cached_tokens` for compatibility with older responses.

### Fixed
- Preserved `reasoning.summary` payloads and exposed them through `ReasoningDetail::content()` in message replay and both chat stream adapters; absent text/data fields are now omitted instead of emitted as null.
- Retained streamed text, reasoning, and ordered reasoning details in the streaming tool-calling example's follow-up request.
- Updated non-streaming tool-agent examples to replay response messages instead of dropping reasoning when rebuilding assistant messages (#259).
- Preserved arbitrary server-tool types when deserializing chat and preset request bodies, matching the upstream generic tool schema.

### Changed
- Accepted issue #257 against the October 6 OpenAPI snapshot: `136 / 149` operations implemented; the existing 13 deferred operations remain deferred. Batch audio payloads, observability cache-write-token configuration, image resolution `1.5K`, and Responses/tool domain patterns use existing flexible fields. Generation ID constraints remain server-validated with typed API errors.

## [0.17.0] - 2026-09-30

### Added
- Added asynchronous batch submission, listing, retrieval and terminal deletion through `client.batches()`, with typed envelopes and flexible per-endpoint result bodies/usage, plus a runnable batch example.
- Added `client.interns().invoke(...)`, `daemon(...)`, and the upstream `daemon_access(...)` alias, marked deprecated on both the domain client and standalone function; use `daemon(...)`.
- Added shared `ProviderPreferences::options`, speech URL/image references, endpoint image/multiple-audio reference capabilities, SCIM display-name/external-ID filters, and transcription URL input, diarization, keyterms, language confidence, entities, speaker labels/channels and word kinds.

### Changed
- Marked the upstream-deprecated Coinbase charge SDK entry points as deprecated and documented the web credits purchase replacement in CLI help and migration notes; compatibility entry points remain available.
- Reviewed issue #254 against the 2026-09-30 OpenAPI snapshot: `129 / 142` operations implemented. Thirteen later additions (Private Endpoints, Tools discovery and effective intern vault secrets) are explicitly deferred in the endpoint matrix. Existing base64 audio constructors, SCIM pagination methods and omitted-field defaults remain compatible.

### Fixed
- Removed response payloads and value-bearing serde messages from shared JSON deserialization errors, protecting malformed daemon, OAuth and API-key responses while retaining context, status and error location.
- Redacted malformed non-success bodies on daemon, OAuth, PKCE and API-key creation responses through a shared credential parser, preserving valid API error envelopes, status codes and request IDs even when reading the error body fails.
- Forwarded configured attribution headers for all Batch calls, new Intern invoke/daemon calls, and both filtered and pagination-only SCIM group calls.
- Rejected explicitly empty audio URLs in both audio input builders, including empty URLs supplied alongside base64 data.

## [0.16.0] - 2026-09-23

### Added
- Added typed Intern lifecycle and streaming chat, workspace/intern vault secrets, and Decisions/System One domain clients.
- Added runnable examples for intern listing and Decisions requests.

### Changed
- Accepted issue #251 against the 2026-09-23 OpenAPI snapshot (`122 / 122` operations), including current API-key, BYOK, audio, embedding, image, message, rerank, video, workspace, generation, and model-endpoint schema updates.
- Canonicalized OpenAPI path-parameter names during drift comparison and classified standard error envelopes as already handled by the shared error parser.

## [0.15.0] - 2026-09-08

### Added
- Added container file list/metadata/download/promotion through `files()`, public OAuth signing keys and workload token exchange through `management()`, and SCIM sync job creation/status through `management()`.
- Added regional guardrails and observability destinations, the `secrets` filter, BYOK API-key allowlists with explicit clearing, external API-key identities, user-model pagination/modality filters, pricing weekdays, endpoint tool-choice/workload performance metadata, server-tool cost, image user identifiers, video processing, chat configuration updates, and Anthropic message/thinking/container-result controls.
- Added `GET /datasets/session-cost` via `client.models().get_session_cost(...)` and `GET /workspaces/{id}/budgets/{interval}` via `client.management().get_workspace_budget(...)`.
- Added `GET /activity` workspace filters/grouping via `client.management().get_activity_with_params(...)` and typed `ActivityItem::workspace_id`.
- Added benchmark search filters (`benchmark_type`, `include_run_config`, `search_engine`, `search_surface`) to `UnifiedBenchmarksParams`.
- Added stateless voice-cloning support for `POST /audio/speech` via `SpeechRequest::input_references`, plus typed `supports_voice_cloning` on model and ZDR endpoints.
- Added typed `GenerationData::workspace_id`, stored `GenerationContentData::error` details, observability destination `broadcast_generation_*` flags, analytics filter `include_unset`, and the `DELETE /workspaces/{id}` `confirm_default_workspace_deletion` option.

### Changed
- Accepted issue #248 against the 2026-09-08 upstream snapshot (`105 / 105` operations); `POST /organization` from the issue report was withdrawn upstream before review.
- Workspace deletion confirmation now uses the upstream query name `confirm_default_workspace_deletion`.
- **Breaking:** `ByokKey::workspace_id` is now `Option<String>` because upstream returns `null` for account-level credentials.
- **Breaking:** `delete_workspace(...)` now takes a `confirm_default_workspace_deletion: Option<bool>` argument; pass `None` to keep the previous behavior.
- Accepted the 2026-08-17 OpenAPI drift review, restoring the official endpoint snapshot to `97 / 97`.

## [0.14.0] - 2026-08-03

### Added
- Added management-key support for SCIM group discovery and group-role mappings through `client.management()`.
- Added provider-aware Files queries and response types for OpenAI and Anthropic-backed file storage.

### Changed
- Accepted the 2026-08-03 OpenAPI drift review, including OpenRouter benchmark rows, optional speech voices, model alias targets, guardrail publication/training controls, and workspace BYOK budget defaults, restoring the official endpoint snapshot to `95 / 95`.

### Fixed
- Preserved streamed tool-call indices through tool-aware accumulation without inventing index `0` when providers omit the optional field, and preserved unknown finish-reason strings via `FinishReason::Other` instead of rejecting the full response frame.

## [0.13.0] - 2026-07-28

### Added
- Added explicit chat prompt-cache breakpoints/options, static predicted output, image provider routing preferences, conditional model pricing overrides, detailed cache-creation usage, and custom guardrail `flag` actions.
- Added assistant-message model annotations, round-tripped BYOK budget controls for guardrails and workspace budgets, workspace default guardrail IDs, transcription speaker labels, and Anthropic compaction and dynamic-tool content blocks.

### Changed
- **Breaking:** `upsert_workspace_budget(...)` now returns `UpsertWorkspaceBudgetResponse`; read the budget from `.data` and the confirmed BYOK policy from `.include_byok_in_budgets`.
- **Breaking:** `ContentPart::Text` now carries `prompt_cache_breakpoint`; callers that construct or match the variant directly should use the provided constructors or a `..` pattern.
- Accepted the 2026-07-22 OpenAPI drift review, including optional prompts for image-only video generation, and refreshed the `89 / 89` official endpoint snapshot.
- Accepted the 2026-07-28 OpenAPI drift review and kept provider/plugin/server-tool/Responses schema growth on the existing flexible payload surfaces.

## [0.12.0] - 2026-07-14

### Added
- Added management-key SDK support for `POST /generation/feedback` via `GenerationFeedbackRequest` and `client.management().submit_generation_feedback(...)`.
- Added the latest model and rankings filters, analytics classifier dimensions/filters, verbose transcription controls and timestamps, XAI guardrail ZDR policy, routed service-tier metadata, server-tool reasoning details, and image-generation text chunks.
- Added OpenRouter server-tool request helpers via `ServerTool` for chat completions, Responses API, Anthropic-compatible Messages, and preset creation request bodies, including `openrouter:web_search`, `openrouter:datetime`, raw custom server-tool escape hatches, and server-tool `tool_choice` helpers.
- Added management-key SDK support for `GET /workspaces/{id}/members` via `api::workspaces::list_workspace_members(...)` and `client.management().list_workspace_members(...)`.

### Changed
- Accepted the 2026-07-14 OpenAPI drift review and normalized equivalent OpenAPI 3.0/3.1 nullable syntax, restoring the repository snapshot to `89 / 89` official endpoint coverage.
- Accepted the 2026-07-06 OpenAPI drift review for server-tool request schemas and workspace member listing, restoring the repository snapshot to `88 / 88` official OpenAPI endpoint coverage.

## [0.11.1] - 2026-07-01

### Fixed
- Accepted OpenRouter's new `max` reasoning effort and preserved future provider-defined effort strings in model metadata, so `/models` deserialization and CLI model listing remain forward-compatible with upstream taxonomy additions.
- Hardened scheduled live Responses checks so transient runtime statuses such as `incomplete` remain service warnings while completed empty outputs, SDK deserialization failures, and non-retryable API errors remain hard failures.

## [0.11.0] - 2026-06-29

### Added
- Added typed SDK support for image generation (`POST /images`, `GET /images/models`, and `GET /images/models/{author}/{slug}/endpoints`) via `api::images` and the canonical `client.images()` surface.
- Added typed SDK support for task classification discovery via `GET /classifications/task` and `client.models().get_task_classifications(...)`.
- Added top-level `cache_control` support to chat completion and Responses API request builders for automatic prompt caching.
- Added typed SDK support for the Files API (`GET|POST /files`, `GET|DELETE /files/{file_id}`, and `GET /files/{file_id}/content`) via `api::files` and the canonical `client.files()` surface.
- Added typed management-key SDK support for analytics metadata and query endpoints (`GET /analytics/meta`, `POST /analytics/query`) via `api::analytics` and `client.management().get_analytics_meta(...)` / `query_analytics(...)`.
- Added typed SDK support for `GET /datasets/app-rankings`, `GET /datasets/benchmarks/artificial-analysis`, and `GET /datasets/benchmarks/design-arena` through the `models()` domain client.
- Added typed SDK support for unified benchmark discovery via `GET /benchmarks`, `api::discovery::UnifiedBenchmarksParams`, and `client.models().get_benchmarks(...)`.
- Added typed management-key SDK support for workspace budgets (`GET /workspaces/{id}/budgets`, `PUT|DELETE /workspaces/{id}/budgets/{interval}`) via `api::workspaces` and `client.management().*_workspace_budget(...)`.
- Added typed SDK support for `GET /model/{author}/{slug}` and expanded `GET /models` filtering through `ListModelsParams`.
- Added management-key SDK support for listing, reading, and versioning presets via `GET /presets`, `GET /presets/{slug}`, `GET /presets/{slug}/versions`, and `GET /presets/{slug}/versions/{version}`.
- Added typed SDK support for `GET /datasets/rankings-daily`, including `api::discovery::RankingsDailyResponse` and the canonical `client.models().get_rankings_daily(...)` surface.
- Added management-key SDK support for creating or updating presets from inference request bodies via `POST /presets/{slug}/chat/completions`, `POST /presets/{slug}/responses`, and `POST /presets/{slug}/messages`.
- Added `AnthropicRole::System` and `AnthropicMessage::system(...)` for the refreshed `/messages` role schema.
- Added typed `GenerationData::preset_id` support on `GET /generation` metadata responses.

### Changed
- Accepted the 2026-06-29 OpenAPI drift review, including image generation endpoints, task classification discovery, optional unified benchmark source filters, nullable benchmark citation metadata, and Responses debug options, restoring the repository snapshot to `87 / 87` official OpenAPI endpoint coverage.
- Accepted the 2026-06-22 OpenAPI drift review, including unified benchmarks, workspace budget management, model reasoning metadata, analytics warnings, server-tool usage metadata, embedding cost details, and Anthropic file document helpers, restoring the repository snapshot to `83 / 83` official OpenAPI endpoint coverage.
- Deprecated the legacy `get_benchmarks_artificial_analysis(...)` and `get_benchmarks_design_arena(...)` compatibility methods in favor of `get_benchmarks(...)`.
- Accepted the 2026-06-16 OpenAPI drift review, including analytics, files, app rankings, benchmark datasets, singular model lookup, preset read/version endpoints, model filter/schema refreshes, rerank multimodal documents, and video input reference refreshes, restoring the repository snapshot to `81 / 81` official OpenAPI endpoint coverage.
- Changed the opt-in OpenRouter metadata request header sent by chat, Responses, and Messages requests from `X-OpenRouter-Experimental-Metadata` to the upstream `X-OpenRouter-Metadata` spelling while preserving the existing request-builder method names.
- Refreshed model and generation metadata deserialization for nullable model context lengths, model links/benchmarks, default parameters, generation `data_region`, floating-point latency, and integer status values.
- Refreshed rerank response document echoes so successful image-only multimodal rerank results deserialize with optional `text` and `image` fields.
- Accepted the 2026-06-01 OpenAPI drift review, including daily rankings datasets, preset creation endpoints, generation metadata additions, and provider taxonomy refreshes, restoring the repository snapshot to `66 / 66` official OpenAPI endpoint coverage.

## [0.10.0] - 2026-05-20

### Added
- `OpenRouterClientBuilder::http_client(...)` — allow injecting a custom `reqwest::Client`. Enables HTTP/SOCKS proxies (e.g. for geo-restricted routes), custom timeouts, retry/tracing middleware, mTLS, and other transport-layer customization. The internal default client is preserved when `.http_client(...)` is not called, so existing code is unaffected. See `examples/custom_http_client.rs`.
- Added `OpenRouterExperimentalMetadata` request-header opt-in for chat completions, Responses API, and Anthropic-compatible Messages requests, plus typed chat response access to `service_tier` and `openrouter_metadata`.
- Added typed SDK support for BYOK provider credential management (`GET|POST /byok`, `GET|PATCH|DELETE /byok/{id}`) via `api::byok` and `client.management().*_byok_key(...)` methods.
- Added typed SDK support for observability destination management (`GET|POST /observability/destinations`, `GET|PATCH|DELETE /observability/destinations/{id}`) via `api::observability` and `client.management().*_observability_destination(...)` methods.
- Added embedding multimodal media helpers for audio, video, and file content parts through `EmbeddingContentPart::input_audio(...)`, `input_video(...)`, and `input_file(...)`.
- Added typed guardrail content-filter support, including built-in filter entries, custom regex filters, and provider-specific ZDR flags on guardrail create/update requests and guardrail responses.
- Added typed `supported_voices` model discovery fields and `GenerationData::service_tier` for generation metadata responses.
- Added typed SDK support for `POST /audio/transcriptions`, including `api::audio::{TranscriptionRequest, TranscriptionInputAudio, TranscriptionResponse}` and the canonical `client.audio().transcriptions().create(...)` surface.
- Added typed OpenRouter chat-completion usage cost fields via `ResponseUsage::cost`, `ResponseUsage::cost_details`, `ResponseUsage::is_byok`, and `ResponseCostDetails`.
- Added ergonomic constructors for non-exhaustive helper types such as `ResponseUsage::new`, `ToolCall::new`, `FunctionCall::new`, `JsonSchemaConfig::new`, embedding multimodal parts, and provider-options wrappers.

### Changed
- Breaking: Marked high-churn public SDK request, response, metadata, usage, pricing, discovery, streaming, and upstream taxonomy types as `#[non_exhaustive]`; construct affected request/configuration types through builders, constructors, or helpers, and include wildcard arms when matching affected public enums outside the crate.
- Accepted the 2026-04-29 OpenAPI drift review, including `stt` generation origins and chat usage cost metadata, and kept the repository snapshot at `51 / 51` official OpenAPI endpoint coverage.
- Accepted the 2026-05-03 OpenAPI drift review, including audio transcription support, and restored the repository snapshot to `52 / 52` official OpenAPI endpoint coverage.
- Accepted the 2026-05-15 OpenAPI drift review, including experimental response metadata, guardrail content filters, model supported voices, and generation service tiers, while keeping the repository snapshot at `52 / 52` official OpenAPI endpoint coverage.
- Accepted the 2026-05-19 OpenAPI drift review, including BYOK provider credentials, observability destinations, embeddings multimodal media parts, and Responses schema refreshes, restoring the repository snapshot to `62 / 62` official OpenAPI endpoint coverage.
- Changed the scheduled OpenAPI drift workflow from daily to weekly while keeping manual `workflow_dispatch` runs available.

### Fixed
- Preserved top-level `openrouter_metadata` and `user_id` fields on normalized API errors so guardrail-blocked responses keep their diagnostic metadata.
- Preserved `openrouter_metadata` and future top-level extras on Anthropic Messages `message_stop` stream events.

## [0.9.0] - 2026-04-28

### Added
- Added typed SDK support for `GET /generation/content`, including `client.get_generation_content(...)` and `client.management().get_generation_content(...)`.
- Added typed `num_fetches` support on `GET /generation` metadata responses via `GenerationData`.
- Added typed `response_cache_source_id` support on `GET /generation` metadata responses.
- Added workspace I/O logging fields on typed workspace responses and create/update requests: `io_logging_api_key_ids` and `io_logging_sampling_rate`.
- Added `callback_url` support on `VideoGenerationRequest` for video completion webhooks.
- Added typed SDK support for `GET /workspaces`, `POST /workspaces`, `GET /workspaces/{id}`, `PATCH /workspaces/{id}`, `DELETE /workspaces/{id}`, `POST /workspaces/{id}/members/add`, and `POST /workspaces/{id}/members/remove`, including canonical `client.management()` methods and a runnable `examples/list_workspaces.rs`.
- Added workspace-aware API-key and guardrail support, including `workspace_id` fields on typed models plus `create_api_key_in_workspace(...)`, `list_api_keys_in_workspace(...)`, and `list_guardrails_in_workspace(...)`.
- Added `openrouter-cli workspaces ...` commands, plus `--workspace-id` support for `openrouter-cli keys list|create` and `openrouter-cli guardrails list|create`.
- Added `openrouter-cli workspaces create|update --io-logging-api-key-id`, `--io-logging-sampling-rate`, and `workspaces update --clear-io-logging-api-key-ids` so CLI workspace I/O logging controls match the SDK request surface.
- Added the canonical SDK audio speech surface: `api::audio::{SpeechRequest, SpeechResponseFormat, SpeechProviderOptions}`, `api::audio::create_speech(...)`, and `client.audio().speech().create(...)`.

### Changed
- Breaking: `client.tts().create(...)`, `api::tts::TtsRequest`, `api::tts::TtsResponseFormat`, and `api::tts::create_tts(...)` are now deprecated compatibility aliases; new code should use the canonical `client.audio().speech().create(...)` and `api::audio` names.
- Breaking: newly added and high-churn public request/response types for audio speech, workspace management, workspace-aware keys, generation metadata/content, and video generation are marked `#[non_exhaustive]` where appropriate; use builders for request construction instead of public struct literals.
- The canonical audio speech path targets official `POST /audio/speech` and falls back to legacy `POST /tts` only for route-unavailable signals, including generic plain-text `404/405` status pages, so request-level `404/405` errors on the official endpoint are still preserved.
- Accepted the 2026-04-21 OpenAPI drift review, refreshed the tracked compatibility surfaces, and restored the repository snapshot to `51 / 51` official OpenAPI endpoint coverage.
- Accepted the 2026-04-22 OpenAPI drift review, refreshed the tracked baseline, and kept the repository snapshot at `51 / 51` official OpenAPI endpoint coverage.
- Accepted the 2026-04-23 OpenAPI drift review, refreshed the tracked baseline, and kept the repository snapshot at `51 / 51` official OpenAPI endpoint coverage.
- Accepted the 2026-04-28 OpenAPI drift review, refreshed the tracked baseline, and kept the repository snapshot at `51 / 51` official OpenAPI endpoint coverage.
- Nightly OpenAPI drift reports now keep the raw upstream diff but separately classify changes already covered by the SDK's global request-metadata handling, dynamic `String` taxonomy fields, provider options maps, and Responses `Option`/`Value` parsing, reducing false-positive follow-up noise.
- OpenAPI drift classification now also recognizes flexible plugin payloads, Anthropic Messages hosted-tool option payloads, and Responses tool/output `Value` payloads.

## [0.8.1] - 2026-04-21

### Added
- Added typed SDK support for `POST /tts`, including the canonical `client.tts().create(...)` surface, raw audio-byte handling, and a runnable example.
- Added live smoke coverage for `POST /rerank` and read-only management coverage for `GET /organization/members`.
- Added `openrouter-cli organization members list` for management-key-backed organization member discovery.

### Changed
- Added `X-OpenRouter-Categories` request metadata support across the existing attribution-enabled SDK request surfaces.
- Restored the repository snapshot to `43 / 43` official OpenAPI endpoint coverage and aligned the endpoint matrix, README, and docs.rs surface with the newly implemented text-to-speech endpoint.


## [0.8.0] - 2026-04-18

### Added
- Added an `axum` gateway example and a practical typed-tool agent example so the repository covers copyable Rust application patterns instead of only endpoint-level demos.
- Added `docs/cli-automation-workflows.md` with JSON-first shell and CI recipes for discovery, usage reporting, and ephemeral key automation.
- Added `docs/compatibility-update-policy.md` and a reusable upstream-compatibility issue template so upstream OpenRouter changes can be tracked outside normal release cuts.
- Added typed SDK support for `POST /rerank`, `POST /videos`, `GET /videos/models`, `GET /videos/{jobId}`, `GET /videos/{jobId}/content`, and `GET /organization/members`, including canonical `rerank()`, `videos()`, and `management().list_organization_members(...)` surfaces.
- Added runnable examples for rerank requests, video generation submission, and organization-member listing.

### Changed
- Completed the SDK HTTP transport migration from `surf -> isahc -> curl` to a Tokio-native `reqwest + rustls` stack while keeping the canonical domain-oriented client surface and SSE semantics intact.
- Normalized the public HTTP error surface around backend-neutral `HttpRequestError` and `http::StatusCode` so transport details no longer leak through public SDK types.
- Reorganized the README example/docs surface around application patterns, Tokio streaming, and CLI automation workflows.
- Aligned OpenAPI drift follow-up docs and issue wording with the new compatibility-update cadence and reporting surfaces.
- Accepted the 2026-04-18 upstream OpenAPI drift baseline and added typed embedding usage support for `prompt_tokens_details`.
- Restored the repository snapshot to `42 / 42` official endpoint coverage and aligned the endpoint matrix, README, docs.rs surface, and Awesome OpenRouter submission materials with the newly implemented rerank, videos, and organization-member endpoints.

### Removed
- Removed `surf` from the SDK dependency graph, including the transitive `curl` chain that came from the legacy transport stack.
- Removed the public `utils` transport shims `with_bearer_auth`, `with_request_metadata`, `with_client_request_headers`, and `handle_error`. Callers that need custom HTTP glue should keep it in their own application code and treat `openrouter-rs` as the typed domain client layer.

## [0.7.0] - 2026-03-16

### Removed
- Removed the SDK-level `config` module and related client surface. `openrouter-rs` no longer exports `OpenRouterConfig` / `ModelConfig`, no longer stores `.config(...)` on `OpenRouterClient`, and no longer treats file/profile config as part of the core SDK API. That behavior now belongs in the companion CLI or the caller's own application layer.

### Changed
- Refreshed the canonical SDK docs around the `0.7.x` domain-oriented client surface and kept file/profile config explicitly outside the SDK core.
- Hot live integration coverage now runs as a Responses-first sweep and validates candidate hot models with a minimal Responses API health check before they enter the pool.

### Fixed
- Assistant `content` values that arrive as structured objects or arrays now surface text correctly in chat completion helpers when they contain text parts.
- `HTTP 200` responses that actually contain `{ "error": ... }` payloads now normalize into `OpenRouterError::Api` with provider/API status information instead of surfacing as generic deserialization failures.

## [0.6.1] - 2026-03-12

### Changed
- Standardized contributor/release verification around `just quality` and `just quality-ci`.
- Added live contract release validation coverage and refreshed the README/CLI docs to match the current canonical `0.6.x` domain-oriented surface.
- `openrouter-cli` release automation now runs through tag-driven GitHub Actions publishing with prebuilt binary assets, and the crate now aligns on `openrouter-rs` `0.6.1`.

### Fixed
- `ToolBuilder` now preserves accumulated fields regardless of setter call order.
- Combined model filters and model resolution ordering now preserve caller intent.
- Chat streaming requests now inherit default client headers.
- SSE frame parsing is more resilient across chat, responses, and messages streaming flows.
- Response parsing failures now normalize into consistent API error context across endpoints.

## [0.6.0] - 2026-03-10

### Removed
- Removed management-key compatibility aliases:
  - `OpenRouterClientBuilder::provisioning_key(...)`
  - `OpenRouterClient::{set_provisioning_key, clear_provisioning_key}`
- Removed deprecated flat API-key pagination shim:
  - `OpenRouterClient::list_api_keys(offset: Option<f64>, include_disabled: Option<bool>)`
- Removed deprecated management auth-code alias:
  - `ManagementClient::exchange_code_for_api_key(...)`
- Removed deprecated legacy-completion compatibility entrypoints:
  - `api::completion::*`
  - `OpenRouterClient::send_completion_request(...)`
- Removed deprecated model-domain aliases:
  - `ModelsClient::list_for_user()`
  - `ModelsClient::count()`

### Changed
- `legacy-completions` is now opt-in (no longer in default crate features).
- Migration docs and smoke coverage now align with the final canonical 0.6 API surface.

## [0.5.2] - 2026-03-01

### Added
- Anthropic-compatible `/messages` API support:
  - `api::messages` module with typed request/response models
  - non-streaming `create_message` and streaming `stream_messages`
  - `OpenRouterClient::{create_message,stream_messages}` wrappers
  - new examples: `create_message.rs` and `stream_messages.rs`
- Discovery and activity endpoint support:
  - `api::discovery` module for `/providers`, `/models/user`, `/models/count`, `/endpoints/zdr`, `/activity`
  - `OpenRouterClient` wrappers for each endpoint
  - management-key requirement documented for `GET /activity` (`.management_key(...)`)
- OAuth auth-code creation support:
  - add `POST /auth/keys/code` request/response types and client wrapper (`create_auth_code`)
  - add PKCE end-to-end doc snippet (`create_auth_code` -> `exchange_code_for_api_key`)
- Guardrails endpoint support:
  - `api::guardrails` module for `/guardrails` and all guardrail assignment endpoints
  - `OpenRouterClient` wrappers for create/read/update/delete and key/member assignment flows
  - management-key requirement documented for guardrail endpoints (`.management_key(...)`)
- Management-key naming alignment:
  - renamed `OpenRouterClient` builder/config surface from `provisioning_key` to `management_key`
  - renamed management-key helpers to `set_management_key` / `clear_management_key`
  - API-key management and governance endpoints consistently require `management_key`
- Domain-oriented client surface:
  - added domain accessors: `chat()`, `responses()`, `messages()`, `models()`, `management()`
  - added typed domain clients with endpoint methods grouped by API domain
  - added domain-oriented examples for chat and management workflows
- `openrouter-cli` foundation (workspace crate):
  - added command bootstrap with `--help`, `profile show`, and `config show/path`
  - added deterministic config/auth resolution order: flags > env > profile config > defaults
  - added profile/config path conventions and CLI-specific tests
  - added OR-20 discovery commands:
    - `models list|show|endpoints`
    - `providers list`
    - `models list` supports `--category` and `--supported-parameter` filters
  - discovery command output now supports both machine-readable JSON and human-readable table text
  - added OR-21 management commands:
    - `keys`: `list/create/get/update/delete`
    - `guardrails`: `list/create/get/update/delete`
    - `guardrails assignments`: `keys|members` with `list/assign/unassign`
- added OR-22 usage/billing commands:
  - `credits show`
  - `credits charge --amount --sender --chain-id`
  - `usage activity --date`
- `0.5.x` deprecation bridge for planned `0.6.0` removals/renames:
  - restored deprecated `provisioning_key` compatibility aliases:
    - `OpenRouterClientBuilder::provisioning_key(...)`
    - `OpenRouterClient::{set_provisioning_key, clear_provisioning_key}`
  - restored deprecated `api::completion` module alias to `api::legacy::completion`
  - added deprecated domain-method aliases:
    - `models().count()` -> `models().get_model_count()`
    - `models().list_for_user()` -> `models().list_user_models()`
  - `management().exchange_code_for_api_key(...)` -> `management().create_api_key_from_auth_code(...)`
  - `list_api_keys` now accepts legacy `Option<f64>` offset inputs as a deprecated compatibility bridge
  - `legacy-completions` is re-enabled in default features for transitional `0.5.x` compatibility
- Migration guidance for `0.5.x` -> `0.6.0`:
  - added `MIGRATION.md` with old->new API mapping tables
  - documented top migration recipes with before/after snippets across auth, models, management, and legacy completions
  - linked migration guide from README
- Migration verification harness:
  - added `tests/migration_smoke.rs` covering representative flat (`0.5`-style) and domain (`0.6`-style) call paths
  - added `scripts/check_migration_docs.sh` to validate migration mapping sections/snippets in docs
  - CI now runs a dedicated `Migration Smoke Checks` job (`docs check + cargo test --test migration_smoke --all-features`)
  - documented migration validation commands in README for contributors
- Unified streaming abstraction across chat/responses/messages:
  - new `types::stream::{UnifiedStreamEvent, UnifiedStreamSource, UnifiedStream}`
  - adapters: `adapt_chat_stream`, `adapt_responses_stream`, `adapt_messages_stream`
  - new domain methods: `chat().stream_unified(...)`, `responses().stream_unified(...)`, `messages().stream_unified(...)`
- Normalized API error model:
  - new `error::{ApiErrorContext, ApiErrorKind}`
  - `OpenRouterError::Api(...)` now consistently carries status/api_code/message/request_id
  - added retryability helpers via `ApiErrorContext::is_retryable()`
- CI now runs `cargo test -p openrouter-cli` for CLI startup/config coverage

### Changed
- Breaking (planned for `0.6.0`) legacy completions isolation:
  - moved legacy completions to `api::legacy::completion` behind the `legacy-completions` feature
  - added explicit legacy client namespace: `client.legacy().completions().create(...)`
  - updated docs/migration mapping from old completion calls to legacy namespace and modern chat APIs
- Breaking (planned for `0.6.0`) method/pagination consistency:
  - unified `ManagementClient` and `ModelsClient` naming on `create_*`/`get_*`/`list_*`/`delete_*`/`stream_*` conventions
  - introduced shared `types::PaginationOptions` for paginated endpoints
  - updated paginated API signatures (`api_keys`, `guardrails`, client wrappers) to use `PaginationOptions`
- CLI output modes standardized on `table|json` (`table` default, `text` alias retained)
- JSON CLI outputs now use versioned envelopes (`schema_version: "0.1"`) with structured JSON error payloads
- deprecation warnings now point to concrete replacement APIs and planned removal in `0.6.0`
- integration tests now load `.env` automatically and allow model overrides via:
  - `OPENROUTER_TEST_CHAT_MODEL`
  - `OPENROUTER_TEST_REASONING_MODEL`

### Fixed
- Unified messages tool-start events now preserve `content_block_start.index` to keep tool chunks correlatable.
- Unified responses stream now only terminates on `response.completed` (avoids premature close on non-terminal `*.completed` events).
- `guardrails update` now supports explicit allowlist clearing via `--clear-allowed-providers` and `--clear-allowed-models`.
- integration API-key metadata assertions now accept sentinel rate-limit values from live API responses.
- live chat/reasoning integration assertions no longer assume prompt echoing in model outputs.

## [0.5.1] - 2026-02-28

### Added
- Support `cache_control` on multipart text content via `ContentPart::text_with_cache_control`, `ContentPart::cacheable_text`, and `ContentPart::cacheable_text_with_ttl`.

### Changed
- Extended reasoning effort support to include `xhigh`, `minimal`, and `none`.

### Fixed
- Updated examples to read `OPENROUTER_API_KEY` and `OPENROUTER_MANAGEMENT_KEY` at runtime (instead of compile-time `.env` macro expansion), preventing CI/build failures.
- Bumped `bytes` from `1.10.1` to `1.11.1` to address `GHSA-434x-w66g-qw3r` (`CVE-2026-25541`).

## [0.5.0] - 2026-02-25

### Added
- **Streaming tool calls support** ([#15](https://github.com/realmorrisliu/openrouter-rs/pull/15), [@svent](https://github.com/svent))
  - New `ToolAwareStream` wrapper for handling tool calls in streaming responses
  - New `PartialToolCall` and `PartialFunctionCall` types for incremental fragments
  - New `StreamEvent` enum with `ContentDelta`, `ReasoningDelta`, `ReasoningDetailsDelta`, `Done`, `Error` variants
  - New `OpenRouterClient::stream_chat_completion_tool_aware()` convenience method
  - New example `stream_chat_with_tools.rs` demonstrating the feature

### Changed
- **Breaking**: `Delta.tool_calls` changed from `Option<Vec<ToolCall>>` to `Option<Vec<PartialToolCall>>`
- **Breaking**: `Choice::tool_calls()` now returns `None` for streaming responses (use `Choice::partial_tool_calls()` or `ToolAwareStream` instead)

## [0.4.7] - 2025-02-25

### Added
- Documentation updates for v0.4.7 features

### Fixed
- Add missing fields for Gemini model compatibility ([#12](https://github.com/realmorrisliu/openrouter-rs/pull/12))

## [0.4.6] - 2025-02-24

### Added
- Typed tools support with automatic JSON schema generation
- Comprehensive tool calling support for OpenRouter API
- Multi-modal content support for vision models

### Fixed
- Enhanced completion types to support Grok-specific fields, reasoning details, and logprobs

## [0.4.5] - 2025-02-21

### Added
- Complete reasoning tokens implementation
- Support for filtering models by supported parameters

### Fixed
- Fixed all clippy warnings

## [0.4.4] - 2025-02-19

### Added
- Initial implementation of reasoning tokens support

## [0.4.3] - 2025-02-18

### Fixed
- Fixed response deserialization issues with certain models

## [0.4.2] - 2025-02-17

### Fixed
- Fixed streaming response handling

## [0.4.1] - 2025-02-16

### Fixed
- Documentation improvements

## [0.4.0] - 2025-02-15

### Added
- Initial release with async OpenRouter API support
- Chat completions and streaming
- Model listing and filtering
- Builder pattern for ergonomic API usage
