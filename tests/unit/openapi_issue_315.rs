use futures_util::StreamExt;
use openrouter_rs::{
    OpenRouterClient,
    api::{
        analytics::AnalyticsQueryRequest,
        api_keys::{
            ApiKey, ApiKeyTag, CreateApiKeyRequest, ListApiKeysParams, UpdateApiKeyRequest,
        },
        audio::{SpeechInputReference, SpeechOutput, SpeechRequest, SpeechTimestampGranularity},
        guardrail_policies::{
            CreateGuardrailCapacityPolicyRequest, GuardrailCapacityBucket, GuardrailCapacityLimit,
            GuardrailCapacityModelScope, GuardrailCapacityPolicyConfig, GuardrailCapacityUnit,
            GuardrailPolicyType, UpdateGuardrailCapacityPolicyRequest,
            UpdateScimGroupPolicyAssignmentRequest,
        },
        images::{ImageGenerationRequest, ImageInputReference},
        messages::{AnthropicMcpServer, AnthropicMessagesRequest},
        scim::{CreateScimOrganizationRoleMappingRequest, ScimOrganizationRole},
        videos::{VideoGenerationRequest, VideoTask},
    },
    types::{PaginationOptions, ProviderPreferences},
};
use serde_json::{Value, json};

use super::openapi_issue_312::spawn_raw_server;

pub(super) fn capture(
    response: Value,
    expected_line: &str,
    credential: Option<&str>,
) -> (OpenRouterClient, impl FnOnce() -> Option<Value>) {
    capture_status("200 OK", response, expected_line, credential)
}

pub(super) fn capture_status(
    status: &'static str,
    response: Value,
    expected_line: &str,
    credential: Option<&str>,
) -> (OpenRouterClient, impl FnOnce() -> Option<Value>) {
    let (url, rx, server) = spawn_raw_server(
        status,
        "Content-Type: application/json\r\n",
        response.to_string().into_bytes(),
    );
    let client = OpenRouterClient::builder()
        .base_url(&url)
        .api_key("api-test")
        .management_key("management-test")
        .build()
        .unwrap();
    let expected_line = format!("{expected_line} HTTP/1.1");
    let credential = credential.map(str::to_owned);
    let check = move || {
        let captured = rx.recv().unwrap();
        server.join().unwrap();
        assert_eq!(captured.request_line, expected_line);
        let (headers, body) = captured.request_text.split_once("\r\n\r\n").unwrap();
        let auth = headers
            .lines()
            .find(|line| line.to_ascii_lowercase().starts_with("authorization:"));
        assert_eq!(
            auth.map(|line| line.split_once(": ").unwrap().1),
            credential.as_deref()
        );
        (!body.is_empty()).then(|| serde_json::from_str(body).unwrap())
    };
    (client, check)
}

#[tokio::test]
async fn new_catalog_and_batch_paths() {
    let (client, check) = capture(
        json!({"data":[]}),
        "GET /api/v1/rerank/models?offset=2&limit=1",
        Some("Bearer api-test"),
    );
    assert!(
        client
            .rerank()
            .list_models(Some(PaginationOptions::new(Some(2), Some(1))))
            .await
            .unwrap()
            .is_empty()
    );
    check();

    let model = json!({
        "id":"maker/asr", "name":"ASR", "description":"ASR", "created":1,
        "input_modalities":[{"type":"audio","supported_inputs":{"max_duration_seconds":{"value":60}}}],
        "output_modalities":[{"type":"transcription"}], "endpoints":[]
    });
    let (client, check) = capture(
        json!({"data":[model.clone()]}),
        "GET /api/v1/audio/transcriptions/models",
        None,
    );
    let models = client.audio().transcriptions().list_models().await.unwrap();
    assert_eq!(
        models[0].input_modalities[0].capabilities["supported_inputs"]["max_duration_seconds"]["value"],
        60
    );
    check();

    let (client, check) = capture(
        model,
        "GET /api/v1/audio/transcriptions/models/maker/a%2Fb",
        None,
    );
    assert_eq!(
        client
            .audio()
            .transcriptions()
            .get_model("maker", "a/b")
            .await
            .unwrap()
            .id,
        "maker/asr"
    );
    check();

    let (client, check) = capture(
        json!({
            "id":"batch/1","object":"batch","endpoint":"/v1/embeddings","model":"maker/embedding",
            "completion_window":"24h","status":"in_progress","created_at":1,
            "request_counts":{"total":1,"completed":0,"failed":0}
        }),
        "POST /api/v1/batches/batch%2F1/cancel",
        Some("Bearer api-test"),
    );
    assert_eq!(
        client.batches().cancel("batch/1").await.unwrap().status,
        "in_progress"
    );
    assert!(check().is_none());
}

#[tokio::test]
async fn capacity_policy_methods_preserve_wire_contract() {
    let capacity = json!({
        "id":"cap", "name":"Production", "policy_type":"rate_limit",
        "config":{"bucket_by":["workspace","api_key"],"limits":[
            {"limit":10,"unit":"tokens","models":"all"},
            {"limit":2,"unit":"requests","models":["maker/model"]}
        ]}
    });
    let mut summary = capacity.clone();
    summary["updated_at"] = Value::Null;
    summary["api_key_count"] = json!(0);
    summary["member_count"] = json!(0);
    let (client, check) = capture(
        json!({"data":[summary],"total_count":1}),
        "GET /api/v1/guardrails/policies/capacity?workspace_id=ws+one&limit=1",
        Some("Bearer management-test"),
    );
    let list = client
        .management()
        .list_capacity_policies("ws one", Some(PaginationOptions::with_limit(1)))
        .await
        .unwrap();
    assert_eq!(list.data[0].updated_at, None);
    let config = &list.data[0].policy.config;
    assert_eq!(config.limits[0].models, GuardrailCapacityModelScope::All);
    assert_eq!(
        config.limits[1].models,
        GuardrailCapacityModelScope::Models(vec!["maker/model".into()])
    );
    check();

    let mut detail = capacity.clone();
    for field in [
        "member_ids",
        "api_key_hashes",
        "opted_out_api_key_hashes",
        "overridden_api_key_hashes",
    ] {
        detail[field] = json!([]);
    }
    detail["updated_at"] = Value::Null;
    let (client, check) = capture(
        json!({"data":detail}),
        "GET /api/v1/guardrails/policies/capacity/cap%2F1?workspace_id=ws",
        Some("Bearer management-test"),
    );
    assert_eq!(
        client
            .management()
            .get_capacity_policy("cap/1", "ws")
            .await
            .unwrap()
            .policy
            .id,
        "cap"
    );
    check();

    let config = GuardrailCapacityPolicyConfig::new(
        vec![GuardrailCapacityBucket::Workspace],
        vec![GuardrailCapacityLimit::new(
            10,
            GuardrailCapacityUnit::Requests,
            GuardrailCapacityModelScope::All,
        )],
    );
    let create = CreateGuardrailCapacityPolicyRequest::builder()
        .name("Production")
        .workspace_id("ws")
        .config(config.clone())
        .move_existing_assignments(true)
        .build()
        .unwrap();
    let (client, check) = capture(
        json!({"data":capacity}),
        "POST /api/v1/guardrails/policies/capacity",
        Some("Bearer management-test"),
    );
    client
        .management()
        .create_capacity_policy(&create)
        .await
        .unwrap();
    assert_eq!(
        check().unwrap(),
        json!({
            "name":"Production","workspace_id":"ws","policy_type":"rate_limit","move_existing_assignments":true,
            "config":{"bucket_by":["workspace"],"limits":[{"limit":10,"unit":"requests","models":"all"}]}
        })
    );

    let update = UpdateGuardrailCapacityPolicyRequest::builder()
        .name("Renamed")
        .workspace_id("ws")
        .config(config)
        .build()
        .unwrap();
    let (client, check) = capture(
        json!({"data":capacity}),
        "PUT /api/v1/guardrails/policies/capacity/cap",
        Some("Bearer management-test"),
    );
    client
        .management()
        .update_capacity_policy("cap", &update)
        .await
        .unwrap();
    let body = check().unwrap();
    assert_eq!(body["name"], "Renamed");
    assert!(body.get("policy_type").is_none());

    let (client, check) = capture(
        json!({"data":true}),
        "DELETE /api/v1/guardrails/policies/capacity/cap?workspace_id=ws",
        Some("Bearer management-test"),
    );
    assert!(
        client
            .management()
            .delete_capacity_policy("cap", "ws")
            .await
            .unwrap()
    );
    check();
}

#[tokio::test]
async fn scim_group_policy_methods_keep_patch_nulls_and_management_auth() {
    let assignment = json!({
        "scim_group_mapping_id":"mapping", "scim_group_id":"group", "workspace_id":"ws",
        "budget":null, "model_availability":null, "moderation":null, "rate_limit":"policy"
    });
    let auth = Some("Bearer management-test");
    let (client, check) = capture(
        json!({"data":[assignment.clone()]}),
        "GET /api/v1/guardrails/policies/assignments/scim-groups",
        auth,
    );
    assert_eq!(
        client
            .management()
            .list_scim_group_policy_assignments()
            .await
            .unwrap()
            .len(),
        1
    );
    check();

    let (client, check) = capture(
        json!({"data":assignment}),
        "GET /api/v1/guardrails/policies/assignments/scim-groups/mapping",
        auth,
    );
    assert_eq!(
        client
            .management()
            .get_scim_group_policy_assignment("mapping")
            .await
            .unwrap()
            .rate_limit
            .as_deref(),
        Some("policy")
    );
    check();

    let (client, check) = capture(
        json!({"data":assignment}),
        "PATCH /api/v1/guardrails/policies/assignments/scim-groups/mapping",
        auth,
    );
    let update = UpdateScimGroupPolicyAssignmentRequest::builder()
        .budget(None)
        .rate_limit(Some("policy".into()))
        .build()
        .unwrap();
    client
        .management()
        .update_scim_group_policy_assignment("mapping", &update)
        .await
        .unwrap();
    assert_eq!(
        check().unwrap(),
        json!({"budget":null,"rate_limit":"policy"})
    );
    let decoded: UpdateScimGroupPolicyAssignmentRequest =
        serde_json::from_value(json!({"budget":null})).unwrap();
    assert_eq!(decoded.budget, Some(None));
    assert_eq!(decoded.rate_limit, None);

    let (client, check) = capture(
        json!({"data":[{"user_id":"u/1","policy_type":"rate_limit"}]}),
        "GET /api/v1/guardrails/policies/assignments/scim-groups/mapping/opt-outs",
        auth,
    );
    assert_eq!(
        client
            .management()
            .list_scim_group_policy_opt_outs("mapping")
            .await
            .unwrap()[0]
            .policy_type,
        GuardrailPolicyType::RateLimit
    );
    check();

    let (client, check) = capture(
        json!({"deleted":true}),
        "DELETE /api/v1/guardrails/policies/assignments/scim-groups/mapping/opt-outs?user_id=u%2F1&policy_type=rate_limit",
        auth,
    );
    assert!(
        client
            .management()
            .delete_scim_group_policy_opt_out("mapping", "u/1", GuardrailPolicyType::RateLimit)
            .await
            .unwrap()
    );
    check();
}

#[tokio::test]
async fn scim_organization_role_mapping_methods() {
    let mapping = json!({
        "id":"mapping","role":"admin","scim_group_id":null,"scim_group_display_name":"Operators",
        "precedence":0,"created_at":"2026-12-08T00:00:00Z","updated_at":"2026-12-08T00:00:00Z"
    });
    let auth = Some("Bearer management-test");
    let (client, check) = capture(
        json!({"data":[mapping.clone()],"total_count":1,"role_mapping_enabled":true}),
        "GET /api/v1/scim/organization-role-mappings",
        auth,
    );
    let response = client
        .management()
        .list_scim_organization_role_mappings()
        .await
        .unwrap();
    assert!(response.role_mapping_enabled);
    assert_eq!(response.data[0].scim_group_id, None);
    check();

    let (client, check) = capture(
        json!({"data":mapping}),
        "POST /api/v1/scim/organization-role-mappings",
        auth,
    );
    let request = CreateScimOrganizationRoleMappingRequest::builder()
        .scim_group_id("group")
        .role(ScimOrganizationRole::Admin)
        .build()
        .unwrap();
    assert_eq!(
        client
            .management()
            .create_scim_organization_role_mapping(&request)
            .await
            .unwrap()
            .role,
        ScimOrganizationRole::Admin
    );
    assert_eq!(
        check().unwrap(),
        json!({"scim_group_id":"group","role":"admin"})
    );

    let (client, check) = capture(
        json!({"deleted":true}),
        "DELETE /api/v1/scim/organization-role-mappings/mapping",
        auth,
    );
    assert!(
        client
            .management()
            .delete_scim_organization_role_mapping("mapping")
            .await
            .unwrap()
    );
    check();
}

#[tokio::test]
async fn key_tags_preserve_omit_clear_filter_and_legacy_responses() {
    let create = CreateApiKeyRequest::builder()
        .name("tagged")
        .tags(vec![
            ApiKeyTag::new("team", Some("billing".into())),
            ApiKeyTag::new("internal", None),
        ])
        .build()
        .unwrap();
    assert_eq!(
        serde_json::to_value(create).unwrap()["tags"],
        json!([{"key":"team","value":"billing"},{"key":"internal","value":null}])
    );
    assert_eq!(
        serde_json::to_value(UpdateApiKeyRequest::default()).unwrap(),
        json!({})
    );
    let patch: UpdateApiKeyRequest =
        serde_json::from_value(json!({"tags":[],"limit":null})).unwrap();
    assert_eq!(
        serde_json::to_value(patch).unwrap(),
        json!({"tags":[],"limit":null})
    );
    let old: ApiKey = serde_json::from_value(json!({"hash":"old"})).unwrap();
    assert!(old.tags.is_empty());

    let (client, check) = capture(
        json!({"data":[]}),
        "GET /api/v1/keys?tag=team%3Abilling",
        Some("Bearer management-test"),
    );
    let query = ListApiKeysParams::builder()
        .tag("team:billing")
        .build()
        .unwrap();
    client
        .management()
        .list_api_keys_with_params(&query)
        .await
        .unwrap();
    check();
}

#[tokio::test]
async fn speech_parses_timed_audio_separated_tracks_and_incremental_events() {
    let request = SpeechRequest::builder()
        .model("maker/voice")
        .input("hello")
        .input_references([SpeechInputReference::video(
            "https://example.com/reference.mp4",
        )])
        .timestamp_granularities([SpeechTimestampGranularity::Word])
        .build()
        .unwrap();
    let (client, check) = capture(
        json!({"audio":"aGVsbG8=","media_type":"audio/wav","words":[{"text":"hello","start":0,"end":0.5}]}),
        "POST /api/v1/audio/speech",
        Some("Bearer api-test"),
    );
    let SpeechOutput::TimedAudio(audio) = client
        .audio()
        .speech()
        .create_with_delivery(&request)
        .await
        .unwrap()
    else {
        panic!("expected timed audio")
    };
    assert_eq!(audio.words.unwrap()[0].end, 0.5);
    let sent = check().unwrap();
    assert_eq!(sent["timestamp_granularities"], json!(["word"]));
    assert_eq!(sent["input_references"][0]["type"], "video_url");

    let tracks = SpeechRequest::builder()
        .model("maker/voice")
        .input("separate the tracks")
        .input_references([SpeechInputReference::audio("aGVsbG8=")])
        .separate_tracks(true)
        .build()
        .unwrap();
    let (client, check) = capture(
        json!({"tracks":[{"audio":"aGVsbG8=","type":"bgm","media_type":"audio/wav"},{"url":"https://example.com/track","expires_at":123,"type":"speaker","media_type":"audio/wav"}]}),
        "POST /api/v1/audio/speech",
        Some("Bearer api-test"),
    );
    let SpeechOutput::SeparatedTracks(tracks) = client
        .audio()
        .speech()
        .create_with_delivery(&tracks)
        .await
        .unwrap()
    else {
        panic!("expected separated tracks")
    };
    assert_eq!(tracks.tracks[0].audio.as_deref(), Some("aGVsbG8="));
    assert_eq!(tracks.tracks[1].expires_at, Some(123));
    assert_eq!(check().unwrap()["separate_tracks"], true);

    let (url, rx, server) = spawn_raw_server(
        "200 OK",
        "Content-Type: text/event-stream; charset=utf-8\r\nX-Audio-Media-Type: audio/wav\r\n",
        b"event: speech.audio.delta\ndata: {\"audio\":\"aGVsbG8=\"}\n\nevent: speech.audio.done\ndata: {}\n\n".to_vec(),
    );
    let client = super::test_client(&url, "speech-test");
    let mut stream = client
        .audio()
        .speech()
        .create_stream(&request)
        .await
        .unwrap();
    assert_eq!(stream.audio_media_type.as_deref(), Some("audio/wav"));
    assert_eq!(
        stream.events.next().await.unwrap().unwrap().data["audio"],
        "aGVsbG8="
    );
    assert_eq!(
        stream
            .events
            .next()
            .await
            .unwrap()
            .unwrap()
            .event
            .as_deref(),
        Some("speech.audio.done")
    );
    assert!(stream.events.next().await.is_none());
    assert!(
        rx.recv()
            .unwrap()
            .request_text
            .contains(r#""stream_format":"sse""#)
    );
    server.join().unwrap();
}

#[test]
fn new_request_fields_and_messages_mcp_round_trip() {
    let request: AnthropicMessagesRequest = serde_json::from_value(json!({
        "model":"maker/model","max_tokens":5,
        "messages":[{"role":"assistant","content":[{"type":"mcp_tool_use","id":"1","name":"lookup","server_name":"catalog"}]},
                    {"role":"user","content":[{"type":"mcp_tool_result","tool_use_id":"1","content":"found","is_error":false}]}],
        "mcp_servers":[{"type":"url","name":"catalog","url":"https://example.com/mcp"}],
        "provider":{"tee":false}
    })).unwrap();
    let wire = serde_json::to_value(request).unwrap();
    assert_eq!(wire["messages"][0]["content"][0]["server_name"], "catalog");
    assert_eq!(wire["messages"][1]["content"][0]["content"], "found");
    assert_eq!(wire["mcp_servers"][0]["name"], "catalog");
    assert_eq!(wire["provider"]["tee"], false);
    let mut mcp = AnthropicMcpServer::url("catalog", "https://example.com/mcp");
    mcp.authorization_token = Some("secret-token".into());
    assert!(!format!("{mcp:?}").contains("secret-token"));
    let built = AnthropicMessagesRequest::builder()
        .model("maker/model")
        .max_tokens(5)
        .messages(vec![])
        .mcp_servers([mcp])
        .build()
        .unwrap();
    assert_eq!(
        serde_json::to_value(built).unwrap()["mcp_servers"][0]["authorization_token"],
        "secret-token"
    );

    let image = ImageGenerationRequest::builder()
        .model("maker/image")
        .input_references([ImageInputReference::image_url("https://example.com/a.png")])
        .resolution("2.5K")
        .build()
        .unwrap();
    let wire = serde_json::to_value(image).unwrap();
    assert!(wire.get("prompt").is_none());
    assert_eq!(wire["resolution"], "2.5K");
    let video = VideoGenerationRequest::builder()
        .model("maker/video")
        .task(VideoTask::Extend)
        .build()
        .unwrap();
    assert_eq!(serde_json::to_value(video).unwrap()["task"], "extend");
    let analytics = AnalyticsQueryRequest::builder()
        .metrics(["requests"])
        .api_key_tag_key("team")
        .build()
        .unwrap();
    assert_eq!(
        serde_json::to_value(analytics).unwrap()["api_key_tag_key"],
        "team"
    );
    let provider: ProviderPreferences = serde_json::from_value(json!({"tee":true})).unwrap();
    assert_eq!(provider.tee, Some(true));
}
