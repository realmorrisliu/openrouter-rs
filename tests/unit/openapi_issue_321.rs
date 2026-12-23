use super::openapi_issue_312::spawn_raw_server;
use super::openapi_issue_315::{capture, capture_status};
use openrouter_rs::{
    OpenRouterClient,
    api::{
        api_key_tags::{CreateApiKeyTagRequest, UpdateApiKeyTagRequest},
        api_keys::ApiKeyDetails,
        chat::VideoUrl,
        credits::CreditsData,
        discovery::{PublicEndpoint, UnifiedBenchmarksAAItem},
        generation::{GenerationData, ProductFeedbackRequest},
        guardrail_policies::GuardrailModelAvailabilityPolicyConfig,
        guardrails::{CreateGuardrailRequest, Guardrail, UpdateGuardrailRequest},
        images::{ImageEditDetail, ImageGenerationRequest},
        models::{AABenchmarkEntry, Endpoint, ModelReasoning},
        organization::{ApiKeyTagPolicy, OrganizationSettings, UpdateOrganizationSettingsRequest},
        routing::{CreateShadowRuleRequest, UpdateShadowRuleRequest},
        vault::VaultInternConnection,
        workspaces::{UpdateWorkspaceRequest, Workspace},
    },
    types::completion::PromptTokensDetails,
};
use serde_json::{Value, json};

const API: Option<&str> = Some("Bearer api-test");
const MANAGEMENT: Option<&str> = Some("Bearer management-test");

#[tokio::test]
async fn api_key_tags_crud_uses_management_key_and_encodes_key() {
    let tag_json = json!({
        "key": "team/core",
        "is_values_locked": true,
        "allowed_values": ["ads", "infra"]
    });

    let (client, check) = capture(
        json!({"data": [tag_json]}),
        "GET /api/v1/api-key-tags",
        MANAGEMENT,
    );
    let listed = client.management().list_api_key_tags().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].key, "team/core");
    assert!(listed[0].is_values_locked);
    assert!(check().is_none());

    let (client, check) = capture_status(
        "201 Created",
        json!({"data": tag_json}),
        "POST /api/v1/api-key-tags",
        MANAGEMENT,
    );
    let create_req = CreateApiKeyTagRequest::builder()
        .key("team/core")
        .is_values_locked(true)
        .allowed_values(["ads", "infra"])
        .build()
        .unwrap();
    let created = client
        .management()
        .create_api_key_tag(&create_req)
        .await
        .unwrap();
    assert_eq!(created.allowed_values, vec!["ads", "infra"]);
    let sent = check().unwrap();
    assert_eq!(sent["key"], "team/core");
    assert_eq!(sent["is_values_locked"], true);

    let (client, check) = capture(
        json!({"data": tag_json}),
        "GET /api/v1/api-key-tags/team%2Fcore",
        MANAGEMENT,
    );
    let fetched = client
        .management()
        .get_api_key_tag("team/core")
        .await
        .unwrap();
    assert_eq!(fetched.key, "team/core");
    assert!(check().is_none());

    let (client, check) = capture(
        json!({"data": {"key": "team/core", "is_values_locked": false, "allowed_values": ["search"]}}),
        "PATCH /api/v1/api-key-tags/team%2Fcore",
        MANAGEMENT,
    );
    let patch_req = UpdateApiKeyTagRequest::builder()
        .is_values_locked(false)
        .allowed_values(["search"])
        .build()
        .unwrap();
    let updated = client
        .management()
        .update_api_key_tag("team/core", &patch_req)
        .await
        .unwrap();
    assert!(!updated.is_values_locked);
    assert_eq!(updated.allowed_values, vec!["search"]);
    assert_eq!(check().unwrap()["is_values_locked"], false);

    let (client, check) = capture(
        json!({"deleted": true, "removed_from_key_count": 3}),
        "DELETE /api/v1/api-key-tags/team%2Fcore",
        MANAGEMENT,
    );
    let deleted = client
        .management()
        .delete_api_key_tag("team/core")
        .await
        .unwrap();
    assert!(deleted.deleted);
    assert_eq!(deleted.removed_from_key_count, 3);
    assert!(check().is_none());
}

#[tokio::test]
async fn shadow_routing_rules_and_targets_cover_crud_and_null_clears() {
    let rule_json = json!({
        "id": "rule-1",
        "workspace_id": "ws-1",
        "source_model": "anthropic/claude-opus-5.5-20260921",
        "target_endpoint_id": "ep-1",
        "target_byok_key_id": null,
        "target_model": null,
        "sample_percent": 10,
        "enabled": true,
        "created_at": "2026-12-20T00:00:00Z",
        "updated_at": "2026-12-20T00:00:00Z"
    });

    let (client, check) = capture(
        json!({"data": [rule_json]}),
        "GET /api/v1/routing/shadow-rules?workspace_id=ws-1",
        MANAGEMENT,
    );
    let rules = client.management().list_shadow_rules("ws-1").await.unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].sample_percent, Some(10));
    assert!(check().is_none());

    let (client, check) = capture_status(
        "201 Created",
        json!({"data": rule_json}),
        "POST /api/v1/routing/shadow-rules",
        MANAGEMENT,
    );
    let create_req = CreateShadowRuleRequest::builder()
        .workspace_id("ws-1")
        .source_model("anthropic/claude-opus-5.5-20260921")
        .target_endpoint_id("ep-1")
        .sample_percent(10)
        .enabled(true)
        .build()
        .unwrap();
    let created = client
        .management()
        .create_shadow_rule(&create_req)
        .await
        .unwrap();
    assert_eq!(created.id, "rule-1");
    assert_eq!(check().unwrap()["target_endpoint_id"], "ep-1");

    let (client, check) = capture(
        json!({
            "data": {
                "endpoints": [{
                    "id": "ep-1",
                    "model": "anthropic/claude-opus-5.5-20260921",
                    "provider_name": "Anthropic",
                    "is_private": true,
                    "is_draft": false,
                    "quantization": null,
                    "service_tier": "priority",
                    "provider_region": "us",
                    "ineligibility_reasons": []
                }],
                "byok_keys": [{
                    "id": "byok-1",
                    "name": "Prod Key",
                    "allowed_models": null
                }]
            }
        }),
        "GET /api/v1/routing/shadow-rules/targets?workspace_id=ws-1&model=openai%2Fgpt-5",
        MANAGEMENT,
    );
    let targets = client
        .management()
        .list_shadow_rule_targets("ws-1", Some("openai/gpt-5"))
        .await
        .unwrap();
    assert_eq!(targets.endpoints.len(), 1);
    assert_eq!(targets.byok_keys.len(), 1);
    assert!(check().is_none());

    let (client, check) = capture(
        json!({"data": rule_json}),
        "GET /api/v1/routing/shadow-rules/rule%2F1",
        MANAGEMENT,
    );
    let fetched = client.management().get_shadow_rule("rule/1").await.unwrap();
    assert_eq!(fetched.workspace_id, "ws-1");
    assert!(check().is_none());

    let (client, check) = capture(
        json!({"data": rule_json}),
        "PATCH /api/v1/routing/shadow-rules/rule-1",
        MANAGEMENT,
    );
    let patch_req = UpdateShadowRuleRequest::builder()
        .enabled(false)
        .clear_sample_percent()
        .target_byok_key_id("byok-1")
        .clear_target_endpoint_id()
        .build()
        .unwrap();
    client
        .management()
        .update_shadow_rule("rule-1", &patch_req)
        .await
        .unwrap();
    let sent = check().unwrap();
    assert_eq!(sent["enabled"], false);
    assert_eq!(sent["sample_percent"], Value::Null);
    assert_eq!(sent["target_byok_key_id"], "byok-1");
    assert_eq!(sent["target_endpoint_id"], Value::Null);

    let (client, check) = capture(
        json!({"deleted": true}),
        "DELETE /api/v1/routing/shadow-rules/rule-1",
        MANAGEMENT,
    );
    let deleted = client
        .management()
        .delete_shadow_rule("rule-1")
        .await
        .unwrap();
    assert!(deleted.deleted);
    assert!(check().is_none());
}

#[tokio::test]
async fn product_feedback_supports_authenticated_and_anonymous_calls() {
    let feedback_req = ProductFeedbackRequest::builder()
        .feedback_type("friction")
        .impact("worked_around")
        .summary("Missing filter")
        .details("Expected a filter in settings.")
        .topic("ori")
        .build()
        .unwrap();

    let (client, check) = capture(
        json!({
            "data": {
                "success": true,
                "review_required": true,
                "feedback_item_id": "9773cfad-42de-446b-b1b0-f3370d5e18e3"
            }
        }),
        "POST /api/v1/feedback",
        API,
    );
    let receipt = client
        .management()
        .submit_product_feedback(&feedback_req)
        .await
        .unwrap();
    assert!(receipt.success);
    assert!(receipt.review_required);
    assert_eq!(
        receipt.feedback_item_id,
        "9773cfad-42de-446b-b1b0-f3370d5e18e3"
    );
    let sent = check().unwrap();
    assert_eq!(sent["type"], "friction");
    assert_eq!(sent["topic"], "ori");

    let (base_url, rx, server) = spawn_raw_server(
        "200 OK",
        "Content-Type: application/json\r\n",
        json!({
            "data": {
                "success": true,
                "review_required": true,
                "feedback_item_id": "anon-1"
            }
        })
        .to_string()
        .into_bytes(),
    );
    let anon_client = OpenRouterClient::builder()
        .base_url(base_url)
        .build()
        .unwrap();
    let anon_receipt = anon_client
        .management()
        .submit_product_feedback(&feedback_req)
        .await
        .unwrap();
    assert_eq!(anon_receipt.feedback_item_id, "anon-1");
    let raw = rx.recv().unwrap();
    server.join().unwrap();
    assert_eq!(raw.request_line, "POST /api/v1/feedback HTTP/1.1");
    assert!(
        !raw.request_text
            .to_ascii_lowercase()
            .contains("authorization:")
    );
}

#[test]
fn stable_december_drift_fields_round_trip() {
    let credits: CreditsData = serde_json::from_value(json!({
        "total_credits": 100.0,
        "total_usage": 25.0,
        "grant_credits": 10.0,
        "grant_usage": 2.5
    }))
    .unwrap();
    assert_eq!(credits.grant_credits, Some(10.0));
    assert_eq!(credits.grant_usage, Some(2.5));

    let key_details: ApiKeyDetails = serde_json::from_value(json!({
        "label": "sk-or-v1-test",
        "usage": 0.0,
        "is_free_tier": false,
        "rate_limit": {"requests": 100.0, "interval": "10s"},
        "limit": null,
        "limit_remaining": null,
        "data_policy": {
            "free_model_training_disabled": true,
            "paid_model_training_disabled": true,
            "zdr_required": {
                "anthropic": true,
                "google": false,
                "openai": true,
                "other": false,
                "xai": false
            }
        }
    }))
    .unwrap();
    let policy = key_details.data_policy.unwrap();
    assert!(policy.free_model_training_disabled);
    assert!(policy.zdr_required.anthropic);

    let guardrail: Guardrail = serde_json::from_value(json!({
        "id": "gr-1",
        "name": "strict",
        "enforce_verified_zdr": true,
        "created_at": "2026-12-20T00:00:00Z"
    }))
    .unwrap();
    assert_eq!(guardrail.enforce_verified_zdr, Some(true));

    let create_gr = CreateGuardrailRequest::builder()
        .name("strict")
        .enforce_verified_zdr(true)
        .build()
        .unwrap();
    assert_eq!(
        serde_json::to_value(&create_gr).unwrap()["enforce_verified_zdr"],
        true
    );

    let update_gr = UpdateGuardrailRequest::builder()
        .enforce_verified_zdr(false)
        .build()
        .unwrap();
    assert_eq!(
        serde_json::to_value(&update_gr).unwrap()["enforce_verified_zdr"],
        false
    );

    let avail = GuardrailModelAvailabilityPolicyConfig::builder()
        .enforce_verified_zdr(true)
        .build()
        .unwrap();
    assert_eq!(avail.enforce_verified_zdr, Some(true));

    let tag_policy = ApiKeyTagPolicy::builder()
        .is_tags_required_on_new_keys(true)
        .required_tag_keys(["team"])
        .is_admin_defined_keys_only(false)
        .build()
        .unwrap();
    let org_settings: OrganizationSettings = serde_json::from_value(json!({
        "id": "org-1",
        "is_filtered_model_catalog_enabled": true,
        "api_key_tag_policy": tag_policy
    }))
    .unwrap();
    assert!(org_settings.api_key_tag_policy.is_some());

    let org_patch = UpdateOrganizationSettingsRequest::builder()
        .api_key_tag_policy(tag_policy.clone())
        .build()
        .unwrap();
    let org_patch_json = serde_json::to_value(&org_patch).unwrap();
    assert!(
        org_patch_json
            .get("is_filtered_model_catalog_enabled")
            .is_none()
    );
    assert_eq!(
        org_patch_json["api_key_tag_policy"]["required_tag_keys"][0],
        "team"
    );

    let workspace: Workspace = serde_json::from_value(json!({
        "id": "ws-1",
        "name": "Core",
        "slug": "core",
        "created_at": "2026-12-20T00:00:00Z",
        "shadow_api_key_hash": "a".repeat(64),
        "api_key_tag_policy": {
            "is_tags_required_on_new_keys": true,
            "required_tag_keys": ["env"],
            "effective_required_tag_keys": ["env", "team"],
            "is_admin_defined_keys_only": true
        }
    }))
    .unwrap();
    assert_eq!(
        workspace.shadow_api_key_hash.as_deref().map(str::len),
        Some(64)
    );
    assert_eq!(
        workspace
            .api_key_tag_policy
            .unwrap()
            .effective_required_tag_keys,
        vec!["env", "team"]
    );

    let ws_patch = UpdateWorkspaceRequest::builder()
        .api_key_tag_policy(tag_policy)
        .clear_shadow_api_key_hash()
        .build()
        .unwrap();
    let ws_patch_json = serde_json::to_value(&ws_patch).unwrap();
    assert_eq!(ws_patch_json["shadow_api_key_hash"], Value::Null);

    let generation: GenerationData = serde_json::from_value(json!({
        "id": "gen-1",
        "total_cost": 0.01,
        "created_at": "2026-12-20T00:00:00Z",
        "model": "openai/gpt-5",
        "origin": "api",
        "usage": 0.01,
        "is_byok": false,
        "metadata": {"env": "prod"}
    }))
    .unwrap();
    assert_eq!(
        generation.metadata.unwrap().get("env").map(String::as_str),
        Some("prod")
    );

    let aa: AABenchmarkEntry = serde_json::from_value(json!({
        "intelligence_index": 70.0,
        "coding_index": 65.0,
        "coding_agent_index": 82.5,
        "agentic_index": 80.0
    }))
    .unwrap();
    assert_eq!(aa.coding_agent_index, Some(82.5));

    let unified_aa: UnifiedBenchmarksAAItem = serde_json::from_value(json!({
        "source": "artificial-analysis",
        "model_permaslug": "openai/gpt-5",
        "display_name": "GPT-5",
        "intelligence_index": 70.0,
        "coding_index": 65.0,
        "coding_agent_index": 82.5,
        "coding_agent_name": "swe-bench",
        "agentic_index": 80.0,
        "pricing": null
    }))
    .unwrap();
    assert_eq!(unified_aa.coding_agent_name.as_deref(), Some("swe-bench"));

    let reasoning: ModelReasoning = serde_json::from_value(json!({
        "mandatory": false,
        "persistent": true
    }))
    .unwrap();
    assert_eq!(reasoning.persistent, Some(true));

    let endpoint: Endpoint = serde_json::from_value(json!({
        "name": "OpenAI",
        "context_length": 128000.0,
        "pricing": {"prompt": "0.00001", "completion": "0.00003"},
        "provider_name": "OpenAI",
        "supported_parameters": [],
        "realtime": {
            "request_count": 42,
            "latency": {"p50": 100.0, "p75": 150.0, "p90": 200.0, "p99": 300.0}
        }
    }))
    .unwrap();
    assert_eq!(endpoint.realtime.unwrap().request_count, Some(42));

    let zdr: PublicEndpoint = serde_json::from_value(json!({
        "name": "Anthropic",
        "model_id": "anthropic/claude-sonnet-4.5",
        "model_name": "Claude",
        "context_length": 200000.0,
        "pricing": {"prompt": "0.00001", "completion": "0.00003"},
        "provider_name": "Anthropic",
        "tag": "anthropic",
        "supports_implicit_caching": false,
        "realtime": {"request_count": 12}
    }))
    .unwrap();
    assert_eq!(zdr.realtime.unwrap().request_count, Some(12));

    let video = VideoUrl::new("https://example.com/clip.mp4")
        .start_offset("1.5s")
        .end_offset("10s")
        .fps(2.0);
    let video_json = serde_json::to_value(&video).unwrap();
    assert_eq!(video_json["start_offset"], "1.5s");
    assert_eq!(video_json["end_offset"], "10s");
    assert_eq!(video_json["fps"], 2.0);

    let img_req = ImageGenerationRequest::builder()
        .model("google/imagen-4")
        .prompt("edit")
        .image_edit_details(vec![
            ImageEditDetail::encrypted("google-gemini-v1", "opaque").id("edit-1"),
        ])
        .build()
        .unwrap();
    let img_json = serde_json::to_value(&img_req).unwrap();
    assert_eq!(
        img_json["image_edit_details"][0]["type"],
        "image_edit.encrypted"
    );
    assert_eq!(img_json["image_edit_details"][0]["id"], "edit-1");

    let prompt_details: PromptTokensDetails = serde_json::from_value(json!({
        "cached_tokens": 100,
        "cache_write_tokens": 50,
        "cache_write_tokens_details": {
            "ttl_30m_tokens": 20,
            "ttl_12h_tokens": 30
        }
    }))
    .unwrap();
    let cw = prompt_details.cache_write_tokens_details.unwrap();
    assert_eq!(cw.ttl_30m_tokens, Some(20));
    assert_eq!(cw.ttl_12h_tokens, Some(30));

    let conn: VaultInternConnection = serde_json::from_value(json!({
        "key": "github",
        "can_suggest_link": true
    }))
    .unwrap();
    assert_eq!(conn.can_suggest_link, Some(true));
}
