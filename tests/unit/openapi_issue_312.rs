//! Regression tests for the 2026-12-01 OpenAPI drift (issue #312):
//! `GET /batches/{id}/results`, BYOK `is_exclusive`, guardrail/policy
//! `allow_provisional_providers` & `allow_safety_retention_openai`, `GET /keys`
//! `creator_user_id`, speech `wav` + `output_delivery` + `languages`, Responses
//! `context_management` & `OutputItemToolSearchCall`, and credit purchase `503`
//! recovery metadata.

use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::mpsc,
    thread,
};

use openrouter_rs::{
    api::{
        api_keys::ListApiKeysParams,
        audio::{
            SpeechModel, SpeechOutput, SpeechOutputDelivery, SpeechRequest, SpeechResponseFormat,
        },
        batches::{BatchResultsParams, CreateBatchRequest},
        byok::{ByokKey, CreateByokKeyRequest, UpdateByokKeyRequest},
        credits::CreateCreditPurchaseRequest,
        guardrail_policies::{
            AccountGuardrailPolicyRequest, GuardrailAccountPolicyRequest,
            GuardrailModelAvailabilityPolicyConfig,
        },
        guardrails::{CreateGuardrailRequest, Guardrail, UpdateGuardrailRequest},
        responses::{
            ResponsesContextManagement, ResponsesRequest, ResponsesResponse, ResponsesStreamEvent,
        },
    },
    error::OpenRouterError,
    types::ApiResponse,
};
use serde_json::{Value, json};

use crate::{test_client, test_client_with_attribution};

pub(super) struct CapturedHttpRequest {
    pub request_line: String,
    pub request_text: String,
}

pub(super) fn spawn_raw_server(
    status: &'static str,
    headers: &'static str,
    body: Vec<u8>,
) -> (
    String,
    mpsc::Receiver<CapturedHttpRequest>,
    thread::JoinHandle<()>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener should bind");
    let addr = listener
        .local_addr()
        .expect("listener should have local addr");
    let (tx, rx) = mpsc::channel::<CapturedHttpRequest>();

    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("server should accept connection");
        let mut request_bytes = Vec::new();
        let mut chunk = [0_u8; 1024];
        let header_end = loop {
            let read = stream.read(&mut chunk).expect("server should read request");
            if read == 0 {
                break None;
            }
            request_bytes.extend_from_slice(&chunk[..read]);
            if let Some(pos) = request_bytes
                .windows(4)
                .position(|window| window == b"\r\n\r\n")
            {
                break Some(pos + 4);
            }
        }
        .expect("request should contain headers");

        let header_text = String::from_utf8_lossy(&request_bytes[..header_end]).to_string();
        let request_line = header_text.lines().next().unwrap_or_default().to_string();
        let content_length = header_text
            .lines()
            .find_map(|line| {
                let lower = line.to_ascii_lowercase();
                if lower.starts_with("content-length:") {
                    line.split(':').nth(1)?.trim().parse::<usize>().ok()
                } else {
                    None
                }
            })
            .unwrap_or(0);

        let mut body_bytes = request_bytes[header_end..].to_vec();
        while body_bytes.len() < content_length {
            let read = stream
                .read(&mut chunk)
                .expect("server should read request body");
            if read == 0 {
                break;
            }
            body_bytes.extend_from_slice(&chunk[..read]);
        }
        let body_text = String::from_utf8_lossy(&body_bytes[..content_length]).to_string();
        let request_text = format!("{header_text}{body_text}");
        tx.send(CapturedHttpRequest {
            request_line,
            request_text,
        })
        .expect("request should be captured");

        let header_prefix = format!(
            "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream
            .write_all(header_prefix.as_bytes())
            .expect("server should write headers");
        stream
            .write_all(&body)
            .expect("server should write response body");
    });

    (format!("http://{addr}/api/v1"), rx, handle)
}

#[tokio::test]
async fn batch_results_endpoint_supports_encoding_pagination_and_headers() {
    let page = json!({
        "object": "list",
        "data": [{
            "id": "br_1",
            "custom_id": "item-1",
            "response": {
                "status_code": 200,
                "request_id": "req_1",
                "body": {
                    "created": 1700000000,
                    "expires_at": 1700086400,
                    "data": [{
                        "url": "https://cdn.example.com/image.png",
                        "media_type": "image/png"
                    }]
                }
            },
            "error": null
        }],
        "has_more": true,
        "next_cursor": "cursor_2"
    });

    // Without params: no query string, attribution headers forwarded, encoded ID.
    let (url, rx, server) = spawn_raw_server(
        "200 OK",
        "Content-Type: application/json\r\n",
        page.to_string().into_bytes(),
    );
    let client = test_client_with_attribution(
        &url,
        "api-secret",
        &Some("My App".into()),
        &Some("https://example.com".into()),
        &Some(vec!["cli-agent".into()]),
    );
    let res = client
        .batches()
        .get_results("batch/with space", None)
        .await
        .expect("batch results without params should succeed");
    assert_eq!(res.object, "list");
    assert!(res.has_more);
    assert_eq!(res.next_cursor.as_deref(), Some("cursor_2"));
    assert_eq!(res.data.len(), 1);
    assert_eq!(res.data[0].custom_id, "item-1");

    let captured = rx.recv().unwrap();
    assert_eq!(
        captured.request_line,
        "GET /api/v1/batches/batch%2Fwith%20space/results HTTP/1.1"
    );
    let headers = captured.request_text.to_ascii_lowercase();
    assert!(headers.contains("authorization: bearer api-secret"));
    assert!(headers.contains("x-openrouter-title: my app"));
    assert!(headers.contains("http-referer: https://example.com"));
    assert!(headers.contains("x-openrouter-categories: cli-agent"));
    server.join().unwrap();

    // With params: limit and cursor query params attached.
    let (url, rx, server) = spawn_raw_server(
        "200 OK",
        "Content-Type: application/json\r\n",
        page.to_string().into_bytes(),
    );
    let params = BatchResultsParams::builder()
        .limit(250)
        .cursor("cursor_1")
        .build()
        .unwrap();
    let res = test_client(&url, "api-secret")
        .batches()
        .get_results("batch_abc123", Some(&params))
        .await
        .expect("batch results with params should succeed");
    assert_eq!(res.data[0].id, "br_1");
    let captured = rx.recv().unwrap();
    assert_eq!(
        captured.request_line,
        "GET /api/v1/batches/batch_abc123/results?limit=250&cursor=cursor_1 HTTP/1.1"
    );
    server.join().unwrap();
}

#[test]
fn create_batch_accepts_images_generations_endpoint() {
    let req = CreateBatchRequest::builder()
        .endpoint("/v1/images/generations")
        .model("openai/gpt-image-1")
        .requests(Vec::new())
        .build()
        .unwrap();
    let val = serde_json::to_value(req).unwrap();
    assert_eq!(val["endpoint"], "/v1/images/generations");
}

#[test]
fn byok_is_exclusive_round_trips_and_defaults_false() {
    let create = CreateByokKeyRequest::builder()
        .provider("openai")
        .key("sk-test")
        .is_exclusive(true)
        .build()
        .unwrap();
    let val = serde_json::to_value(&create).unwrap();
    assert_eq!(val["is_exclusive"], true);

    let create_omitted = CreateByokKeyRequest::builder()
        .provider("openai")
        .key("sk-test")
        .build()
        .unwrap();
    assert!(
        serde_json::to_value(&create_omitted)
            .unwrap()
            .get("is_exclusive")
            .is_none()
    );

    let update = UpdateByokKeyRequest::builder()
        .is_exclusive(false)
        .build()
        .unwrap();
    let update_val = serde_json::to_value(&update).unwrap();
    assert_eq!(update_val["is_exclusive"], false);

    let update_round_trip: UpdateByokKeyRequest = serde_json::from_value(update_val).unwrap();
    assert_eq!(update_round_trip.is_exclusive, Some(false));

    let older_byok: ByokKey = serde_json::from_value(json!({
        "id": "byok_1",
        "provider": "openai",
        "label": "OpenAI",
        "disabled": false,
        "is_fallback": false,
        "sort_order": 1,
        "created_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap();
    assert!(!older_byok.is_exclusive);

    let exclusive_byok: ByokKey = serde_json::from_value(json!({
        "id": "byok_2",
        "provider": "openai",
        "label": "OpenAI",
        "disabled": false,
        "is_fallback": false,
        "is_byok_only": true,
        "is_exclusive": true,
        "is_required": false,
        "sort_order": 1,
        "created_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap();
    assert!(exclusive_byok.is_exclusive);
}

#[test]
fn guardrails_and_policies_support_provisional_and_openai_safety_flags() {
    let create = CreateGuardrailRequest::builder()
        .name("Strict ZDR")
        .allow_provisional_providers(false)
        .allow_safety_retention_openai(false)
        .build()
        .unwrap();
    let create_val = serde_json::to_value(&create).unwrap();
    assert_eq!(create_val["allow_provisional_providers"], false);
    assert_eq!(create_val["allow_safety_retention_openai"], false);

    let update = UpdateGuardrailRequest::builder()
        .allow_provisional_providers(true)
        .clear_allow_safety_retention_openai()
        .build()
        .unwrap();
    let update_val = serde_json::to_value(&update).unwrap();
    assert_eq!(update_val["allow_provisional_providers"], true);
    assert_eq!(update_val["allow_safety_retention_openai"], Value::Null);

    let cleared_provisional = UpdateGuardrailRequest::builder()
        .clear_allow_provisional_providers()
        .allow_safety_retention_openai(true)
        .build()
        .unwrap();
    let cleared_val = serde_json::to_value(&cleared_provisional).unwrap();
    assert_eq!(cleared_val["allow_provisional_providers"], Value::Null);
    assert_eq!(cleared_val["allow_safety_retention_openai"], true);

    let deserialized_update: UpdateGuardrailRequest = serde_json::from_value(json!({
        "allow_provisional_providers": null,
        "allow_safety_retention_openai": false
    }))
    .unwrap();
    let reserialized = serde_json::to_value(&deserialized_update).unwrap();
    assert_eq!(reserialized["allow_provisional_providers"], Value::Null);
    assert_eq!(reserialized["allow_safety_retention_openai"], false);

    let guardrail: Guardrail = serde_json::from_value(json!({
        "id": "gr_1",
        "name": "Strict ZDR",
        "allow_provisional_providers": false,
        "allow_safety_retention_openai": true,
        "created_at": "2026-12-01T00:00:00Z"
    }))
    .unwrap();
    assert_eq!(guardrail.allow_provisional_providers, Some(false));
    assert_eq!(guardrail.allow_safety_retention_openai, Some(true));

    let policy_config = GuardrailModelAvailabilityPolicyConfig::builder()
        .allow_provisional_providers(false)
        .allow_safety_retention_openai(true)
        .build()
        .unwrap();
    let policy_val = serde_json::to_value(&policy_config).unwrap();
    assert_eq!(policy_val["allow_provisional_providers"], false);
    assert_eq!(policy_val["allow_safety_retention_openai"], true);

    let account_policy = AccountGuardrailPolicyRequest::ModelAvailability(
        GuardrailAccountPolicyRequest::builder()
            .name("Account availability")
            .config(policy_config)
            .build()
            .unwrap(),
    );
    let account_val = serde_json::to_value(&account_policy).unwrap();
    assert_eq!(account_val["config"]["allow_provisional_providers"], false);
    assert_eq!(account_val["config"]["allow_safety_retention_openai"], true);
}

#[tokio::test]
async fn list_api_keys_with_only_creator_user_id_sends_query_param() {
    let (url, rx, server) = spawn_raw_server(
        "200 OK",
        "Content-Type: application/json\r\n",
        br#"{"data":[]}"#.to_vec(),
    );
    let params = ListApiKeysParams::builder()
        .creator_user_id("user_2dHFtVWx2n56w6HkM0000000000")
        .build()
        .unwrap();
    let keys = test_client(&url, "mgmt-secret")
        .management()
        .list_api_keys_with_params(&params)
        .await
        .expect("list_api_keys_with_params should succeed");
    assert!(keys.is_empty());

    let captured = rx.recv().unwrap();
    assert_eq!(
        captured.request_line,
        "GET /api/v1/keys?creator_user_id=user_2dHFtVWx2n56w6HkM0000000000 HTTP/1.1"
    );
    server.join().unwrap();
}

#[tokio::test]
async fn speech_wav_output_delivery_and_languages_metadata() {
    let req = SpeechRequest::builder()
        .model("openai/tts-1")
        .input("Hello world")
        .response_format(SpeechResponseFormat::Wav)
        .output_delivery(SpeechOutputDelivery::Url)
        .build()
        .unwrap();
    let req_val = serde_json::to_value(&req).unwrap();
    assert_eq!(req_val["response_format"], "wav");
    assert_eq!(req_val["output_delivery"], "url");

    // Signed URL JSON delivery (integer expires_at).
    let (url, rx, server) = spawn_raw_server(
        "200 OK",
        "Content-Type: application/json; charset=utf-8\r\n",
        json!({
            "url": "https://cdn.example.com/speech.wav",
            "expires_at": 1764600000,
            "media_type": "audio/wav"
        })
        .to_string()
        .into_bytes(),
    );
    let output = test_client(&url, "api-secret")
        .audio()
        .speech()
        .create_with_delivery(&req)
        .await
        .expect("JSON URL delivery should succeed");
    match output {
        SpeechOutput::Url(info) => {
            assert_eq!(info.url, "https://cdn.example.com/speech.wav");
            assert_eq!(info.expires_at, Some(json!(1764600000)));
            assert_eq!(info.media_type.as_deref(), Some("audio/wav"));
        }
        other => panic!("expected Url output, got {other:?}"),
    }
    let captured = rx.recv().unwrap();
    assert_eq!(captured.request_line, "POST /api/v1/audio/speech HTTP/1.1");
    server.join().unwrap();

    // Signed URL JSON delivery (ISO string expires_at) + raw bytes fallback.
    let (url, _rx, server) = spawn_raw_server(
        "200 OK",
        "Content-Type: application/json\r\n",
        json!({
            "url": "https://cdn.example.com/speech2.wav",
            "expires_at": "2026-12-02T00:00:00Z"
        })
        .to_string()
        .into_bytes(),
    );
    let output = test_client(&url, "api-secret")
        .audio()
        .speech()
        .create_with_delivery(&req)
        .await
        .expect("ISO expires_at URL delivery should succeed");
    match output {
        SpeechOutput::Url(info) => {
            assert_eq!(info.expires_at, Some(json!("2026-12-02T00:00:00Z")));
        }
        other => panic!("expected Url output, got {other:?}"),
    }
    server.join().unwrap();

    let wav_bytes = b"RIFFdemoWAVE".to_vec();
    let (url, _rx, server) =
        spawn_raw_server("200 OK", "Content-Type: audio/wav\r\n", wav_bytes.clone());
    let output = test_client(&url, "api-secret")
        .audio()
        .speech()
        .create_with_delivery(&req)
        .await
        .expect("raw audio fallback should succeed");
    match output {
        SpeechOutput::Bytes { data, content_type } => {
            assert_eq!(data, wav_bytes);
            assert_eq!(content_type.as_deref(), Some("audio/wav"));
        }
        other => panic!("expected Bytes output, got {other:?}"),
    }
    server.join().unwrap();

    // SpeechModel preserves output_modalities[].capabilities["languages"].
    let model: ApiResponse<SpeechModel> = serde_json::from_value(json!({
        "data": {
            "id": "acme/speech-1",
            "name": "Speech 1",
            "description": "Multilingual TTS",
            "created": 1700000000,
            "input_modalities": [{"type": "text"}],
            "output_modalities": [{
                "type": "speech",
                "languages": ["en", "fr", "pt-BR"],
                "supported_parameters": {}
            }],
            "endpoints": []
        }
    }))
    .unwrap();
    assert_eq!(
        model.data.output_modalities[0].capabilities["languages"],
        json!(["en", "fr", "pt-BR"])
    );
}

#[test]
fn responses_context_management_and_tool_search_call_round_trip() {
    let custom = ResponsesContextManagement::builder()
        .strategy_type("compaction")
        .compact_threshold(200_000)
        .option("custom_flag", json!(true))
        .build()
        .unwrap();
    let req = ResponsesRequest::builder()
        .model("openai/gpt-5")
        .input(json!("Hello"))
        .context_management(vec![
            ResponsesContextManagement::compaction(Some(120_000)),
            custom,
        ])
        .build()
        .unwrap();
    let req_val = serde_json::to_value(&req).unwrap();
    assert_eq!(
        req_val["context_management"],
        json!([
            {"type": "compaction", "compact_threshold": 120000},
            {"type": "compaction", "compact_threshold": 200000, "custom_flag": true}
        ])
    );

    let response: ResponsesResponse = serde_json::from_value(json!({
        "id": "resp_1",
        "object": "response",
        "status": "completed",
        "output": [{
            "id": "ts_1",
            "type": "tool_search_call",
            "call_id": "call_search_1",
            "execution": "client",
            "status": "completed",
            "arguments": {"query": "weather"}
        }]
    }))
    .unwrap();
    let output = response.output.unwrap();
    assert_eq!(output[0]["type"], "tool_search_call");
    assert_eq!(output[0]["call_id"], "call_search_1");

    let event: ResponsesStreamEvent = serde_json::from_value(json!({
        "type": "response.output_item.done",
        "sequence_number": 4,
        "output_index": 0,
        "item": {
            "type": "tool_search_call",
            "call_id": "call_search_1",
            "execution": "client",
            "status": "completed",
            "arguments": {"query": "weather"}
        }
    }))
    .unwrap();
    assert_eq!(event.event_type, "response.output_item.done");
    assert_eq!(event.data["item"]["type"], "tool_search_call");
}

#[tokio::test]
async fn credit_purchase_503_preserves_purchase_id_metadata() {
    let error_body = json!({
        "error": {
            "code": 503,
            "message": "Purchase outcome unknown",
            "metadata": {
                "purchase_id": "pi_unknown_123"
            }
        }
    });
    let (url, _rx, server) = spawn_raw_server(
        "503 Service Unavailable",
        "Content-Type: application/json\r\nLocation: /api/v1/credits/purchases/pi_unknown_123\r\n",
        error_body.to_string().into_bytes(),
    );
    let err = test_client(&url, "mgmt-secret")
        .management()
        .create_credit_purchase(
            &CreateCreditPurchaseRequest::new("10.00"),
            "idem-503",
            Some("Payment credential"),
        )
        .await
        .expect_err("503 should surface as Api error");

    match err {
        OpenRouterError::Api(ctx) => {
            assert_eq!(ctx.status, http::StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(ctx.api_code, Some(503));
            assert_eq!(
                ctx.metadata
                    .as_ref()
                    .and_then(|meta| meta.get("purchase_id"))
                    .and_then(Value::as_str),
                Some("pi_unknown_123")
            );
        }
        other => panic!("expected Api error, got {other:?}"),
    }
    server.join().unwrap();
}
