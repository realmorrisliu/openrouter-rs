use crate::test_client;
use crate::test_client_with_attribution;
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::mpsc,
    thread,
    time::Duration,
};

use futures_util::StreamExt;
use openrouter_rs::api::{
    chat::{CacheControl, DebugOptions, Plugin, TraceOptions},
    responses::{
        ResponsesFunctionTool, ResponsesInputItem, ResponsesOutputContent, ResponsesOutputItem,
        ResponsesRequest, ResponsesResponse, ResponsesStreamEvent,
    },
};
use openrouter_rs::types::{OpenRouterExperimentalMetadata, ServerTool};
use serde_json::json;

struct CapturedRequest {
    request_line: String,
    header_text: String,
    body_text: String,
}

fn spawn_server(
    response_body: &str,
    content_type: &str,
) -> (
    String,
    mpsc::Receiver<CapturedRequest>,
    thread::JoinHandle<()>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener should bind");
    let addr = listener
        .local_addr()
        .expect("listener should have local addr");
    let body = response_body.to_string();
    let content_type = content_type.to_string();
    let (tx, rx) = mpsc::channel::<CapturedRequest>();

    let server = thread::spawn(move || {
        let (mut stream, _) = listener
            .accept()
            .expect("server should accept one connection");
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
        .expect("request should contain header terminator");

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
        tx.send(CapturedRequest {
            request_line,
            header_text,
            body_text,
        })
        .expect("server should send request");

        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            content_type,
            body.len(),
            body
        );
        stream
            .write_all(response.as_bytes())
            .expect("server should write response");
    });

    (format!("http://{addr}/api/v1"), rx, server)
}

#[test]
fn test_responses_request_serialization() {
    let request = ResponsesRequest::builder()
        .model("openai/gpt-5")
        .input(json!([{
            "role": "user",
            "content": "Hello from responses API"
        }]))
        .instructions("Be concise")
        .metadata([("env", "test"), ("feature", "responses")])
        .tools(vec![json!({
            "type": "function",
            "name": "get_weather",
            "parameters": { "type": "object" }
        })])
        .tool_choice(json!("auto"))
        .parallel_tool_calls(true)
        .models(vec![
            "openai/gpt-5".to_string(),
            "openai/gpt-4o".to_string(),
        ])
        .max_output_tokens(256)
        .temperature(0.2)
        .top_p(0.9)
        .top_logprobs(5)
        .max_tool_calls(2)
        .presence_penalty(0.0)
        .frequency_penalty(0.0)
        .top_k(40.0)
        .image_config([("aspect_ratio", json!("16:9"))])
        .modalities(vec!["text".to_string(), "image".to_string()])
        .prompt_cache_key("cache-key-1")
        .previous_response_id("resp-prev")
        .include(vec!["reasoning.encrypted_content".to_string()])
        .background(false)
        .safety_identifier("user-123")
        .store(false)
        .service_tier("auto")
        .truncation("auto")
        .user("user-123")
        .session_id("session-abc")
        .cache_control(CacheControl::ephemeral())
        .trace({
            let mut trace = TraceOptions::default();
            trace.trace_id = Some("trace-1".to_string());
            trace.span_name = Some("responses.unit".to_string());
            trace
        })
        .debug({
            let mut debug = DebugOptions::default();
            debug.echo_upstream_body = Some(true);
            debug
        })
        .plugins(vec![Plugin::new("web").option("max_results", 3)])
        .build()
        .expect("responses request should build");

    let value = serde_json::to_value(&request).expect("responses request should serialize");
    assert_eq!(value["model"], "openai/gpt-5");
    assert_eq!(value["instructions"], "Be concise");
    assert_eq!(value["metadata"]["env"], "test");
    assert_eq!(value["tool_choice"], "auto");
    assert_eq!(value["parallel_tool_calls"], true);
    assert_eq!(value["max_output_tokens"], 256);
    assert_eq!(value["modalities"][1], "image");
    assert_eq!(value["plugins"][0]["id"], "web");
    assert_eq!(value["cache_control"]["type"], "ephemeral");
    assert!(value["cache_control"].get("ttl").is_none());
    assert_eq!(value["trace"]["trace_id"], "trace-1");
    assert_eq!(value["trace"]["span_name"], "responses.unit");
    assert_eq!(value["debug"]["echo_upstream_body"], true);
}

#[test]
fn test_responses_request_server_tool_helpers() {
    let request = ResponsesRequest::builder()
        .model("openai/gpt-5")
        .input(json!("Find current docs"))
        .server_tool(ServerTool::web_search_with_parameters(
            json!({"max_results": 2}),
        ))
        .server_tool(ServerTool::datetime_with_timezone("UTC"))
        .force_server_tool("openrouter:web_search")
        .build()
        .expect("responses request should build");

    let value = serde_json::to_value(&request).expect("responses request should serialize");
    assert_eq!(value["tools"][0]["type"], "openrouter:web_search");
    assert_eq!(value["tools"][0]["parameters"]["max_results"], 2);
    assert_eq!(value["tools"][1]["type"], "openrouter:datetime");
    assert_eq!(value["tools"][1]["parameters"]["timezone"], "UTC");
    assert_eq!(
        value["tool_choice"],
        json!({
            "type": "allowed_tools",
            "mode": "required",
            "tools": [{"type": "openrouter:web_search"}]
        })
    );
}

#[test]
fn test_responses_force_server_tool_preserves_openrouter_types() {
    let web_search = ResponsesRequest::builder()
        .input(json!("search"))
        .force_server_tool("openrouter:web_search")
        .build()
        .expect("responses request should build");
    let apply_patch = ResponsesRequest::builder()
        .input(json!("patch"))
        .force_server_tool("openrouter:apply_patch")
        .build()
        .expect("responses request should build");
    let shell = ResponsesRequest::builder()
        .input(json!("shell"))
        .force_server_tool("openrouter:shell")
        .build()
        .expect("responses request should build");
    let bash = ResponsesRequest::builder()
        .input(json!("bash"))
        .force_server_tool("openrouter:bash")
        .build()
        .expect("responses request should build");
    let datetime = ResponsesRequest::builder()
        .input(json!("datetime"))
        .force_server_tool("openrouter:datetime")
        .build()
        .expect("responses request should build");

    assert_eq!(
        serde_json::to_value(&web_search).expect("request should serialize")["tool_choice"],
        json!({
            "type": "allowed_tools",
            "mode": "required",
            "tools": [{"type": "openrouter:web_search"}]
        })
    );
    assert_eq!(
        serde_json::to_value(&apply_patch).expect("request should serialize")["tool_choice"],
        json!({
            "type": "allowed_tools",
            "mode": "required",
            "tools": [{"type": "openrouter:apply_patch"}]
        })
    );
    assert_eq!(
        serde_json::to_value(&shell).expect("request should serialize")["tool_choice"],
        json!({
            "type": "allowed_tools",
            "mode": "required",
            "tools": [{"type": "openrouter:shell"}]
        })
    );
    assert_eq!(
        serde_json::to_value(&bash).expect("request should serialize")["tool_choice"],
        json!({
            "type": "allowed_tools",
            "mode": "required",
            "tools": [{"type": "openrouter:bash"}]
        })
    );
    assert_eq!(
        serde_json::to_value(&datetime).expect("request should serialize")["tool_choice"],
        json!({
            "type": "allowed_tools",
            "mode": "required",
            "tools": [{"type": "openrouter:datetime"}]
        })
    );
}

#[test]
fn test_responses_force_server_tool_uses_direct_native_response_choices() {
    let preview = ResponsesRequest::builder()
        .input(json!("search"))
        .force_server_tool("web_search_preview")
        .build()
        .expect("responses request should build");
    let dated_preview = ResponsesRequest::builder()
        .input(json!("search"))
        .force_server_tool("web_search_preview_2025_03_11")
        .build()
        .expect("responses request should build");
    let apply_patch = ResponsesRequest::builder()
        .input(json!("patch"))
        .force_server_tool("apply_patch")
        .build()
        .expect("responses request should build");
    let shell = ResponsesRequest::builder()
        .input(json!("shell"))
        .force_server_tool("shell")
        .build()
        .expect("responses request should build");
    let web_search_alias = ResponsesRequest::builder()
        .input(json!("search"))
        .force_server_tool("web_search")
        .build()
        .expect("responses request should build");

    assert_eq!(
        serde_json::to_value(&preview).expect("request should serialize")["tool_choice"],
        json!({"type": "web_search_preview"})
    );
    assert_eq!(
        serde_json::to_value(&dated_preview).expect("request should serialize")["tool_choice"],
        json!({"type": "web_search_preview_2025_03_11"})
    );
    assert_eq!(
        serde_json::to_value(&apply_patch).expect("request should serialize")["tool_choice"],
        json!({"type": "apply_patch"})
    );
    assert_eq!(
        serde_json::to_value(&shell).expect("request should serialize")["tool_choice"],
        json!({"type": "shell"})
    );
    assert_eq!(
        serde_json::to_value(&web_search_alias).expect("request should serialize")["tool_choice"],
        json!({
            "type": "allowed_tools",
            "mode": "required",
            "tools": [{"type": "web_search"}]
        })
    );
}

#[test]
fn test_responses_response_deserialization() {
    let raw = r#"{
        "id": "resp-abc123",
        "object": "response",
        "created_at": 1704067200,
        "model": "gpt-4",
        "status": "completed",
        "output": [{
            "type": "message",
            "id": "msg-abc123",
            "status": "completed",
            "role": "assistant",
            "content": [{
                "type": "output_text",
                "text": "Hello!",
                "annotations": []
            }]
        }],
        "usage": {
            "input_tokens": 10,
            "output_tokens": 25,
            "total_tokens": 35
        }
    }"#;

    let response: ResponsesResponse =
        serde_json::from_str(raw).expect("responses payload should deserialize");
    assert_eq!(response.id.as_deref(), Some("resp-abc123"));
    assert_eq!(response.object_type.as_deref(), Some("response"));
    assert_eq!(response.status.as_deref(), Some("completed"));
    assert!(response.output.is_some());
    assert!(response.usage.is_some());
}

#[test]
fn test_responses_server_tool_output_items_preserve_fields() {
    let raw = r#"{
        "id": "resp-server-tools",
        "object": "response",
        "status": "completed",
        "output": [
            {
                "type": "openrouter:web_search",
                "id": "ws_tmp_abc123",
                "status": "completed",
                "action": {
                    "type": "search",
                    "query": "latest AI news",
                    "sources": [{"type": "url", "url": "https://example.com"}]
                }
            },
            {
                "type": "openrouter:datetime",
                "id": "dt_tmp_abc123",
                "status": "completed",
                "datetime": "2026-03-12T14:30:00.000Z",
                "timezone": "UTC"
            }
        ]
    }"#;

    let response: ResponsesResponse =
        serde_json::from_str(raw).expect("responses payload should deserialize");
    let output = response.output.expect("output should be present");

    assert_eq!(output[0]["type"], "openrouter:web_search");
    assert_eq!(output[0]["status"], "completed");
    assert_eq!(output[0]["action"]["query"], "latest AI news");
    assert_eq!(
        output[0]["action"]["sources"][0]["url"],
        "https://example.com"
    );
    assert_eq!(output[1]["type"], "openrouter:datetime");
    assert_eq!(output[1]["datetime"], "2026-03-12T14:30:00.000Z");
    assert_eq!(output[1]["timezone"], "UTC");
}

#[test]
fn test_responses_stream_event_deserialization() {
    let raw = r#"{
        "type": "response.output_text.delta",
        "sequence_number": 4,
        "delta": "Hello"
    }"#;

    let event: ResponsesStreamEvent =
        serde_json::from_str(raw).expect("stream event should deserialize");
    assert_eq!(event.event_type, "response.output_text.delta");
    assert_eq!(event.sequence_number, Some(4));
    assert_eq!(
        event.data.get("delta").and_then(|value| value.as_str()),
        Some("Hello")
    );
}

#[test]
fn test_responses_stream_event_with_response_payload() {
    let raw = r#"{
        "type": "response.completed",
        "sequence_number": 10,
        "response": {
            "id": "resp-abc123",
            "status": "completed"
        }
    }"#;

    let event: ResponsesStreamEvent =
        serde_json::from_str(raw).expect("stream event with response should deserialize");
    assert_eq!(event.event_type, "response.completed");
    assert_eq!(event.sequence_number, Some(10));
    assert_eq!(
        event
            .data
            .get("response")
            .and_then(|value| value.get("id"))
            .and_then(|value| value.as_str()),
        Some("resp-abc123")
    );
}

#[tokio::test]
async fn test_create_response_sets_stream_false_and_headers() {
    let (base_url, rx, server) = spawn_server(
        r#"{"id":"resp_1","object":"response","status":"completed"}"#,
        "application/json",
    );

    let request = ResponsesRequest::builder()
        .model("openai/gpt-5")
        .input(json!([{"role":"user","content":"hello"}]))
        .server_tool(ServerTool::files())
        .experimental_metadata(OpenRouterExperimentalMetadata::Enabled)
        .build()
        .expect("responses request should build");
    let x_title = Some("openrouter-rs-tests".to_string());
    let http_referer = Some("https://github.com/realmorrisliu/openrouter-rs".to_string());
    let app_categories = Some(vec!["cli-agent".to_string()]);

    let response = test_client_with_attribution(
        &base_url,
        "api-key",
        &x_title,
        &http_referer,
        &app_categories,
    )
    .responses()
    .create(&request)
    .await
    .expect("create response should succeed");
    assert_eq!(response.id.as_deref(), Some("resp_1"));
    assert_eq!(response.status.as_deref(), Some("completed"));

    let captured = rx
        .recv_timeout(Duration::from_secs(2))
        .expect("should capture request");
    assert_eq!(captured.request_line, "POST /api/v1/responses HTTP/1.1");

    let headers_lower = captured.header_text.to_ascii_lowercase();
    assert!(
        headers_lower.contains("authorization: bearer api-key")
            || headers_lower.contains("authorization:bearer api-key"),
        "authorization header should include API key, headers:\n{}",
        captured.header_text
    );
    assert!(
        headers_lower.contains("x-openrouter-title: openrouter-rs-tests")
            || headers_lower.contains("x-openrouter-title:openrouter-rs-tests"),
        "x-openrouter-title header should be present, headers:\n{}",
        captured.header_text
    );
    assert!(
        headers_lower.contains("x-title: openrouter-rs-tests")
            || headers_lower.contains("x-title:openrouter-rs-tests"),
        "x-title header should be present, headers:\n{}",
        captured.header_text
    );
    assert!(
        headers_lower.contains("http-referer: https://github.com/realmorrisliu/openrouter-rs")
            || headers_lower
                .contains("http-referer:https://github.com/realmorrisliu/openrouter-rs"),
        "http-referer header should be present, headers:\n{}",
        captured.header_text
    );
    assert!(
        headers_lower.contains("x-openrouter-categories: cli-agent")
            || headers_lower.contains("x-openrouter-categories:cli-agent"),
        "x-openrouter-categories header should be present, headers:\n{}",
        captured.header_text
    );
    assert!(
        headers_lower.contains("x-openrouter-metadata: enabled")
            || headers_lower.contains("x-openrouter-metadata:enabled"),
        "experimental metadata header should be present, headers:\n{}",
        captured.header_text
    );
    assert!(
        headers_lower.contains("x-openrouter-file-ids: openrouter")
            || headers_lower.contains("x-openrouter-file-ids:openrouter"),
        "files tool header should be present, headers:\n{}",
        captured.header_text
    );

    let request_json: serde_json::Value =
        serde_json::from_str(&captured.body_text).expect("request body should be valid JSON");
    assert_eq!(request_json["stream"], false);
    assert_eq!(request_json["model"], "openai/gpt-5");
    assert_eq!(request_json["tools"][0]["type"], "openrouter:files");
    assert!(request_json.get("experimental_metadata").is_none());

    server.join().expect("server thread should finish");
}

#[tokio::test]
async fn test_stream_response_sets_stream_true_and_parses_sse() {
    let (base_url, rx, server) = spawn_server(
        concat!(
            "data: {\"type\":\"response.output_text.delta\",\"sequence_number\":1,\"delta\":\"Hi\"}\r\n",
            "\r\n",
            "data: [DONE]\r\n",
            "\r\n"
        ),
        "text/event-stream",
    );

    let request = ResponsesRequest::builder()
        .model("openai/gpt-5")
        .input(json!([{"role":"user","content":"hello"}]))
        .build()
        .expect("responses request should build");
    let _x_title = Some("openrouter-rs-tests".to_string());
    let _http_referer = Some("https://github.com/realmorrisliu/openrouter-rs".to_string());
    let _app_categories = Some(vec!["cli-agent".to_string()]);

    let mut stream = test_client(&base_url, "api-key")
        .responses()
        .stream(&request)
        .await
        .expect("stream response should succeed");
    let mut events = Vec::new();
    while let Some(item) = stream.next().await {
        events.push(item.expect("stream event should parse"));
    }
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event_type, "response.output_text.delta");
    assert_eq!(events[0].sequence_number, Some(1));
    assert_eq!(
        events[0].data.get("delta").and_then(|value| value.as_str()),
        Some("Hi")
    );

    let captured = rx
        .recv_timeout(Duration::from_secs(2))
        .expect("should capture request");
    assert_eq!(captured.request_line, "POST /api/v1/responses HTTP/1.1");
    let request_json: serde_json::Value =
        serde_json::from_str(&captured.body_text).expect("request body should be valid JSON");
    assert_eq!(request_json["stream"], true);

    server.join().expect("server thread should finish");
}

#[tokio::test]
async fn test_stream_response_parses_multiline_sse_data_frames() {
    let (base_url, _rx, server) = spawn_server(
        concat!(
            ": keep-alive\r\n",
            "event: response.output_text.delta\r\n",
            "data: {\r\n",
            "data:   \"type\":\"response.output_text.delta\",\r\n",
            "data:   \"sequence_number\":2,\r\n",
            "data:   \"delta\":\"Hello from multiline SSE\"\r\n",
            "data: }\r\n",
            "\r\n",
            "data: [DONE]\r\n",
            "\r\n"
        ),
        "text/event-stream",
    );

    let request = ResponsesRequest::builder()
        .model("openai/gpt-5")
        .input(json!([{"role":"user","content":"hello"}]))
        .build()
        .expect("responses request should build");

    let mut stream = test_client(&base_url, "api-key")
        .responses()
        .stream(&request)
        .await
        .expect("stream response should succeed");
    let mut events = Vec::new();
    while let Some(item) = stream.next().await {
        events.push(item.expect("stream event should parse"));
    }

    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event_type, "response.output_text.delta");
    assert_eq!(events[0].sequence_number, Some(2));
    assert_eq!(
        events[0].data.get("delta").and_then(|value| value.as_str()),
        Some("Hello from multiline SSE")
    );

    server.join().expect("server thread should finish");
}

#[test]
fn test_responses_typed_input_items_and_function_tools() {
    let weather_tool = ResponsesFunctionTool::builder()
        .name("get_weather")
        .description("Fetch weather for a city")
        .parameters(json!({
            "type": "object",
            "properties": { "city": { "type": "string" } },
            "required": ["city"]
        }))
        .strict(true)
        .option("async", json!(true))
        .build()
        .expect("function tool should build");

    let request = ResponsesRequest::builder()
        .model("openai/gpt-5")
        .input_items([
            ResponsesInputItem::developer("Be concise."),
            ResponsesInputItem::user("What's the weather in Ahmedabad?"),
        ])
        .input_item(ResponsesInputItem::function_call_output(
            "call_1",
            r#"{"temp_c":34}"#,
        ))
        .function_tool(weather_tool)
        .server_tool(ServerTool::web_search())
        .build()
        .expect("responses request should build");

    let serialized = serde_json::to_value(&request).expect("request should serialize");
    let input = serialized["input"].as_array().expect("input array");
    assert_eq!(input.len(), 3);
    assert_eq!(
        input[0],
        json!({"role": "developer", "content": "Be concise."})
    );
    assert_eq!(
        input[1],
        json!({"role": "user", "content": "What's the weather in Ahmedabad?"})
    );
    assert_eq!(
        input[2],
        json!({
            "type": "function_call_output",
            "call_id": "call_1",
            "output": "{\"temp_c\":34}"
        })
    );

    let tools = serialized["tools"].as_array().expect("tools array");
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[0]["type"], "function");
    assert_eq!(tools[0]["name"], "get_weather");
    assert_eq!(tools[0]["strict"], true);
    assert_eq!(tools[0]["async"], true);
    assert_eq!(tools[1]["type"], "openrouter:web_search");
}

#[test]
fn test_responses_typed_output_items_lossless_round_trip_and_usage() {
    let reasoning_raw = json!({
        "type": "reasoning",
        "id": "rs_1",
        "status": "completed",
        "summary": [{"type": "summary_text", "text": "Checking weather tool."}],
        "encrypted_content": "enc_blob_123",
        "signature": "sig_abc_456",
        "format": "anthropic-claude-v1",
        "custom_upstream_flag": true
    });
    let function_call_raw = json!({
        "type": "function_call",
        "id": "fc_1",
        "call_id": "call_weather_1",
        "name": "get_weather",
        "arguments": "{\"city\":\"Ahmedabad\"}",
        "status": "completed",
        "namespace": "weather_mcp",
        "extra_call_meta": 42
    });
    let message_raw = json!({
        "type": "message",
        "id": "msg_1",
        "role": "assistant",
        "status": "completed",
        "content": [
            {
                "type": "output_text",
                "text": "It is 34C.",
                "annotations": [{"type": "url_citation", "url": "https://example.com"}],
                "extra_text_field": "kept"
            },
            {
                "type": "future_part",
                "payload": [1, 2, 3]
            }
        ],
        "extra_msg_field": "preserved"
    });
    let unknown_raw = json!({
        "type": "web_search_call",
        "id": "ws_1",
        "status": "completed",
        "query": "Ahmedabad weather"
    });

    let response: ResponsesResponse = serde_json::from_value(json!({
        "id": "resp_1",
        "object": "response",
        "created_at": 1766400000,
        "model": "openai/gpt-5",
        "status": "completed",
        "output": [
            reasoning_raw.clone(),
            function_call_raw.clone(),
            message_raw.clone(),
            unknown_raw.clone()
        ],
        "usage": {
            "input_tokens": 120,
            "output_tokens": 45,
            "total_tokens": 165,
            "input_tokens_details": {
                "cached_tokens": 80,
                "cache_write_tokens": 10
            },
            "output_tokens_details": {
                "reasoning_tokens": 20
            },
            "cost": 0.0012,
            "is_byok": false
        }
    }))
    .expect("response should deserialize");

    let items = response.output_items();
    assert_eq!(items.len(), 4);

    match &items[0] {
        ResponsesOutputItem::Reasoning(reasoning) => {
            assert_eq!(reasoning.id.as_deref(), Some("rs_1"));
            assert_eq!(reasoning.signature.as_deref(), Some("sig_abc_456"));
            assert_eq!(reasoning.encrypted_content.as_deref(), Some("enc_blob_123"));
            assert_eq!(reasoning.summary_texts(), vec!["Checking weather tool."]);
            assert_eq!(
                reasoning.extra.get("format").and_then(|v| v.as_str()),
                Some("anthropic-claude-v1")
            );
        }
        other => panic!("expected reasoning item, got {other:?}"),
    }

    match &items[1] {
        ResponsesOutputItem::FunctionCall(call) => {
            assert_eq!(call.call_id, "call_weather_1");
            assert_eq!(call.name, "get_weather");
            assert_eq!(call.arguments, "{\"city\":\"Ahmedabad\"}");
            assert_eq!(call.namespace.as_deref(), Some("weather_mcp"));
        }
        other => panic!("expected function_call item, got {other:?}"),
    }

    match &items[2] {
        ResponsesOutputItem::Message(message) => {
            assert_eq!(message.role, "assistant");
            assert_eq!(message.text(), "It is 34C.");
            assert_eq!(message.content.len(), 2);
            assert!(matches!(
                message.content[0],
                ResponsesOutputContent::OutputText(_)
            ));
            assert!(matches!(
                message.content[1],
                ResponsesOutputContent::Unknown(_)
            ));
        }
        other => panic!("expected message item, got {other:?}"),
    }

    assert_eq!(items[3], ResponsesOutputItem::Unknown(unknown_raw.clone()));
    assert_eq!(response.output_text(), "It is 34C.");

    // Replay every output item back as input and verify byte-for-byte JSON fidelity.
    let mut next_input: Vec<ResponsesInputItem> = items.into_iter().map(Into::into).collect();
    next_input.push(ResponsesInputItem::function_call_output(
        "call_weather_1",
        "{\"temp_c\":34}",
    ));

    let next_req = ResponsesRequest::builder()
        .model("openai/gpt-5")
        .input_items(next_input)
        .build()
        .expect("follow-up request should build");
    let next_json = serde_json::to_value(&next_req).expect("follow-up request should serialize");
    let replayed = next_json["input"].as_array().expect("replayed input array");
    assert_eq!(replayed[0], reasoning_raw);
    assert_eq!(replayed[1], function_call_raw);
    assert_eq!(replayed[2], message_raw);
    assert_eq!(replayed[3], unknown_raw);
    assert_eq!(replayed[4]["type"], "function_call_output");
    assert_eq!(replayed[4]["call_id"], "call_weather_1");

    // Verify typed usage parsing.
    let usage = response
        .typed_usage()
        .expect("usage should parse")
        .expect("usage should be present");
    assert_eq!(usage.input_tokens, Some(120));
    assert_eq!(usage.output_tokens, Some(45));
    assert_eq!(usage.total_tokens, Some(165));
    assert_eq!(
        usage
            .input_tokens_details
            .as_ref()
            .and_then(|d| d.cached_tokens),
        Some(80)
    );
    assert_eq!(
        usage
            .output_tokens_details
            .as_ref()
            .and_then(|d| d.reasoning_tokens),
        Some(20)
    );
    assert_eq!(usage.cost, Some(0.0012));
    assert_eq!(usage.is_byok, Some(false));
}
