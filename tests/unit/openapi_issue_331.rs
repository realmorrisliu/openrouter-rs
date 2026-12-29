use serde_json::json;

use openrouter_rs::{
    api::{
        audio::SpeechModality,
        discovery::PublicEndpoint,
        images::{ImageCapabilityDescriptor, ImageGenerationUsage},
        models::{Endpoint, ModelModality, PricingOverride},
        observability::ObservabilityFilterRule,
    },
    types::{
        completion::{ResponseUsage, ServerToolUseDetails},
        tool::ServerTool,
    },
};

#[test]
fn issue_331_server_tool_use_web_fetch_requests_deserializes() {
    let details: ServerToolUseDetails = serde_json::from_value(json!({
        "tool_calls_executed": 3,
        "tool_calls_requested": 4,
        "web_fetch_requests": 2,
        "web_search_requests": 1
    }))
    .unwrap();
    assert_eq!(details.tool_calls_executed, Some(3));
    assert_eq!(details.tool_calls_requested, Some(4));
    assert_eq!(details.web_fetch_requests, Some(2));
    assert_eq!(details.web_search_requests, Some(1));

    let usage: ResponseUsage = serde_json::from_value(json!({
        "prompt_tokens": 100,
        "completion_tokens": 25,
        "total_tokens": 125,
        "server_tool_use_details": {
            "web_fetch_requests": 5,
            "web_search_requests": 2
        }
    }))
    .unwrap();
    let stu = usage.server_tool_use_details.unwrap();
    assert_eq!(stu.web_fetch_requests, Some(5));
    assert_eq!(stu.web_search_requests, Some(2));

    let image_usage: ImageGenerationUsage = serde_json::from_value(json!({
        "prompt_tokens": 50,
        "completion_tokens": 10,
        "total_tokens": 60,
        "server_tool_use": {
            "web_fetch_requests": 1,
            "web_search_requests": 2
        }
    }))
    .unwrap();
    let img_stu = image_usage.server_tool_use.unwrap();
    assert_eq!(img_stu.web_fetch_requests, Some(1));
    assert_eq!(img_stu.web_search_requests, Some(2));
}

#[test]
fn issue_331_pricing_override_min_unit_index_and_endpoint_passthrough_params() {
    let pricing: PricingOverride = serde_json::from_value(json!({
        "min_prompt_tokens": 100000.0,
        "min_unit_index": 200000.0,
        "prompt": "0.000005"
    }))
    .unwrap();
    assert_eq!(pricing.min_prompt_tokens, Some(100000.0));
    assert_eq!(pricing.min_unit_index, Some(200000.0));

    let endpoint: Endpoint = serde_json::from_value(json!({
        "name": "Deepgram",
        "context_length": 0.0,
        "pricing": {"prompt": "0", "completion": "0"},
        "provider_name": "Deepgram",
        "supported_parameters": [],
        "allowed_passthrough_parameters": ["smart_format", "punctuate"]
    }))
    .unwrap();
    assert_eq!(
        endpoint.allowed_passthrough_parameters,
        Some(vec!["smart_format".to_string(), "punctuate".to_string()])
    );

    let zdr: PublicEndpoint = serde_json::from_value(json!({
        "name": "Deepgram",
        "model_id": "deepgram/nova-3",
        "model_name": "Nova 3",
        "context_length": 0.0,
        "pricing": {"prompt": "0", "completion": "0"},
        "provider_name": "Deepgram",
        "tag": "deepgram",
        "supports_implicit_caching": false,
        "allowed_passthrough_parameters": ["diarize"]
    }))
    .unwrap();
    assert_eq!(
        zdr.allowed_passthrough_parameters,
        Some(vec!["diarize".to_string()])
    );
}

#[test]
fn issue_331_range_capability_modalities_observability_and_web_search_options() {
    let cap: ImageCapabilityDescriptor = serde_json::from_value(json!({
        "type": "range",
        "min": 1.0,
        "max": 4.0,
        "min_edge": 256,
        "max_edge": 4096,
        "max_pixels": 16777216
    }))
    .unwrap();
    assert_eq!(cap.min_edge, Some(256));
    assert_eq!(cap.max_edge, Some(4096));
    assert_eq!(cap.max_pixels, Some(16_777_216));

    let model_modality: ModelModality = serde_json::from_value(json!({
        "type": "image",
        "max_pixels": {
            "value": 2097152,
            "unit": "pixel"
        }
    }))
    .unwrap();
    assert_eq!(
        model_modality.capabilities["max_pixels"]["value"],
        2_097_152
    );
    assert_eq!(model_modality.capabilities["max_pixels"]["unit"], "pixel");

    let speech_modality: SpeechModality = serde_json::from_value(json!({
        "type": "text",
        "max_characters": 5000
    }))
    .unwrap();
    assert_eq!(speech_modality.capabilities["max_characters"], 5000);

    let rule = ObservabilityFilterRule::builder()
        .field("storage_restricted")
        .operator("eq")
        .value(json!(true))
        .build()
        .unwrap();
    assert_eq!(rule.field, "storage_restricted");

    let reasons_rule = ObservabilityFilterRule::builder()
        .field("storage_restriction_reasons")
        .operator("contains")
        .value(json!("zdr"))
        .build()
        .unwrap();
    assert_eq!(reasons_rule.field, "storage_restriction_reasons");

    let web_search = ServerTool::web_search().option("allow_uncapped_native", true);
    let serialized = serde_json::to_value(&web_search).unwrap();
    assert_eq!(serialized["type"], "openrouter:web_search");
    assert_eq!(serialized["allow_uncapped_native"], true);
}
