use super::openapi_issue_315::{capture, capture_status};
use openrouter_rs::api::{
    audio::SpeechRequest,
    auth::OAuthTokenExchangeRequest,
    decisions::DecisionsRequest,
    images::ImageGenerationRequest,
    routing::UpdateProviderRoutingConfigRequest,
    videos::{VideoGenerationRequest, VideoProviderOptions},
};
use serde_json::{Value, json};
const API: Option<&str> = Some("Bearer api-test");
const MANAGEMENT: Option<&str> = Some("Bearer management-test");

#[tokio::test]
async fn generation_jobs_use_json_and_encoded_ids() {
    let (client, check) = capture_status(
        "202 Accepted",
        json!({"id":"s/1","generation_id":"gen","polling_url":"poll","status":"pending"}),
        "POST /api/v1/audio/speech/jobs",
        API,
    );
    let speech = SpeechRequest::builder()
        .model("maker/model")
        .input("hello")
        .build()
        .unwrap();
    let job = client.audio().speech().create_job(&speech).await.unwrap();
    assert_eq!(check().unwrap()["input"], "hello");
    let (client, check) = capture(
        json!({"id":"s/1","generation_id":"gen","polling_url":"poll","status":"completed","url":"signed","usage":{"input_characters":5,"cost":null}}),
        "GET /api/v1/audio/speech/jobs/s%2F1",
        API,
    );
    let result = client.audio().speech().get_job(&job.id).await.unwrap();
    assert_eq!(result.usage.unwrap().input_characters, Some(5));
    assert_eq!(result.url.as_deref(), Some("signed"));
    assert!(check().is_none());

    let (client, check) = capture_status(
        "202 Accepted",
        json!({"id":"i/1","polling_url":"poll","status":"pending"}),
        "POST /api/v1/images/jobs",
        API,
    );
    let image = ImageGenerationRequest::builder()
        .model("maker/image")
        .prompt("tree")
        .build()
        .unwrap();
    let job = client.images().create_job(&image).await.unwrap();
    let body = check().unwrap();
    assert_eq!(body["stream"], false);
    assert_eq!(body["prompt"], "tree");
    let (client, check) = capture(
        json!({"id":"i/1","polling_url":"poll","status":"failed","error":"expired"}),
        "GET /api/v1/images/jobs/i%2F1",
        API,
    );
    assert_eq!(
        client
            .images()
            .get_job(&job.id)
            .await
            .unwrap()
            .error
            .as_deref(),
        Some("expired")
    );
    assert!(check().is_none());
}

#[tokio::test]
async fn storage_usage_and_stable_decisions() {
    for (id, line) in [
        (None, "GET /api/v1/files/usage"),
        (Some("w 1"), "GET /api/v1/files/usage?workspace_id=w+1"),
    ] {
        let (client, check) = capture(
            json!({"used_bytes":10,"limit_bytes":null,"workspace":{"workspace_id":"w 1","file_bytes":4,"session_bytes":2}}),
            line,
            API,
        );
        let usage = client.files().usage(id).await.unwrap();
        assert_eq!(usage.workspace.file_bytes, 4);
        assert!(usage.limit_bytes.is_none());
        assert!(check().is_none());
    }
    let (client, check) = capture(
        json!({"model":"m","answers":{},"usage":{"input_tokens":1,"output_tokens":2,"passes":2},"truncated":false}),
        "POST /api/v1/decisions",
        API,
    );
    let request = DecisionsRequest::builder()
        .model("m")
        .state("today")
        .reference_date("2026-12-15")
        .questions([(
            "day",
            json!({"type":"extract_date","instructions":"which day?"}),
        )])
        .build()
        .unwrap();
    let response = client.decisions().create_v1(&request).await.unwrap();
    assert_eq!(response.usage.extra["passes"], 2);
    assert_eq!(check().unwrap()["reference_date"], "2026-12-15");
}

#[tokio::test]
async fn management_routing_preserves_clear_and_concurrency_semantics() {
    let config = json!({"id":"id","workspace_id":"a/b","default":null,"models":{},"request_overrides":null,"created_at":"t","updated_at":"t"});
    let (client, check) = capture(
        json!({"data":[config]}),
        "GET /api/v1/routing/provider-configs",
        MANAGEMENT,
    );
    assert_eq!(
        client
            .management()
            .list_provider_routing_configs()
            .await
            .unwrap()[0]
            .id,
        "id"
    );
    assert!(check().is_none());
    let (client, check) = capture(
        json!({"data":config}),
        "GET /api/v1/routing/provider-configs/a%2Fb",
        MANAGEMENT,
    );
    assert_eq!(
        client
            .management()
            .get_provider_routing_config("a/b")
            .await
            .unwrap()
            .workspace_id,
        "a/b"
    );
    assert!(check().is_none());
    let (client, check) = capture(
        json!({"data":config}),
        "PATCH /api/v1/routing/provider-configs/a%2Fb",
        MANAGEMENT,
    );
    let patch = UpdateProviderRoutingConfigRequest::builder()
        .models(Value::Null)
        .updated_at("t")
        .build()
        .unwrap();
    client
        .management()
        .update_provider_routing_config("a/b", &patch)
        .await
        .unwrap();
    assert_eq!(check().unwrap(), json!({"models":null,"updated_at":"t"}));
    let (client, check) = capture(
        json!({"deleted":true,"id":"id"}),
        "DELETE /api/v1/routing/provider-configs/a%2Fb?updated_at=2026-12-15T01%3A02%3A03Z",
        MANAGEMENT,
    );
    assert!(
        client
            .management()
            .delete_provider_routing_config("a/b", Some("2026-12-15T01:02:03Z"))
            .await
            .unwrap()
            .deleted
    );
    assert!(check().is_none());
}

#[test]
fn resource_only_exchange_and_video_quality() {
    let exchange = OAuthTokenExchangeRequest::builder()
        .subject_token("a.b.c")
        .resource("https://openrouter.ai/workspaces/id")
        .build()
        .unwrap();
    let body = serde_json::to_value(exchange).unwrap();
    assert!(body.get("federation_policy_id").is_none());
    assert_eq!(body["resource"], "https://openrouter.ai/workspaces/id");
    let mut provider = VideoProviderOptions::default();
    provider.allow_fallbacks = Some(false);
    let request = VideoGenerationRequest::builder()
        .model("m")
        .quality("high")
        .provider(provider)
        .build()
        .unwrap();
    let body = serde_json::to_value(request).unwrap();
    assert_eq!(body["quality"], "high");
    assert_eq!(body["provider"]["allow_fallbacks"], false);
}

#[test]
fn new_response_items_and_filter_metadata_round_trip() {
    use openrouter_rs::{
        api::{
            guardrails::{ContentFilterAction, ContentFilterEntry},
            responses::{ResponsesRequest, ResponsesResponse},
        },
        types::{ReasoningConfig, completion::ResponseCostDetails},
    };
    let mut filter = ContentFilterEntry::new("pattern", ContentFilterAction::Block);
    filter.name = Some("named".into());
    assert_eq!(serde_json::to_value(filter).unwrap()["name"], "named");
    let costs: ResponseCostDetails =
        serde_json::from_value(json!({"upstream_inference_request_cost":0.01})).unwrap();
    assert_eq!(costs.upstream_inference_request_cost, Some(0.01));
    let reasoning: ReasoningConfig =
        serde_json::from_value(json!({"experimental":{"persistent":{"deadline":"24h"}}})).unwrap();
    let request = ResponsesRequest::builder()
        .model("model")
        .input(json!([{"role":"user","content":[{"type":"input_audio","audio_url":"https://example.org/audio"}]}]))
        .reasoning(serde_json::to_value(reasoning).unwrap())
        .include(["message.output_text.logprobs"])
        .tools([json!({"type":"clock"})])
        .build().unwrap();
    let wire = serde_json::to_value(request).unwrap();
    assert_eq!(
        wire["reasoning"]["experimental"]["persistent"]["deadline"],
        "24h"
    );
    assert_eq!(wire["tools"][0]["type"], "clock");
    let response: ResponsesResponse =
        serde_json::from_value(json!({"output":[{"type":"clock_call"}]})).unwrap();
    assert_eq!(response.output.unwrap()[0]["type"], "clock_call");
}

#[test]
fn messages_tool_input_examples_survive_round_trip() {
    use openrouter_rs::api::messages::AnthropicTool;

    let wire = json!({
        "name": "lookup",
        "input_schema": {"type":"object"},
        "input_examples": [{"city":"Shanghai"}]
    });
    let tool: AnthropicTool = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(tool.extra["input_examples"][0]["city"], "Shanghai");
    assert_eq!(serde_json::to_value(tool).unwrap(), wire);
}

#[tokio::test]
async fn poll_job_preserves_returned_path_and_query() {
    use super::openapi_issue_312::spawn_raw_server;
    use openrouter_rs::{OpenRouterClient, api::images::ImageGenerationJobResponse};

    let (base, rx, server) = spawn_raw_server(
        "200 OK",
        "Content-Type: application/json\r\n",
        json!({"id":"job","polling_url":"poll","status":"completed"})
            .to_string()
            .into_bytes(),
    );
    let client = OpenRouterClient::builder()
        .base_url(&base)
        .api_key("api-test")
        .build()
        .unwrap();
    let job: ImageGenerationJobResponse = serde_json::from_value(json!({
        "id":"job", "status":"pending",
        "polling_url":format!("{base}/images/jobs/allocated?region=eu")
    }))
    .unwrap();
    assert_eq!(
        client.images().poll_job(&job).await.unwrap().status,
        "completed"
    );
    let captured = rx.recv().unwrap();
    server.join().unwrap();
    assert_eq!(
        captured.request_line,
        "GET /api/v1/images/jobs/allocated?region=eu HTTP/1.1"
    );
    assert!(
        captured
            .request_text
            .to_ascii_lowercase()
            .contains("authorization: bearer api-test")
    );
}
