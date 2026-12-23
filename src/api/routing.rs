//! Enterprise provider routing (management key, private beta).
use crate::{
    error::OpenRouterError,
    transport::{RequestContext, request, response},
    types::ApiResponse,
    utils::encoded_path_segment,
};
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct ProviderRoutingConfig {
    pub id: String,
    pub workspace_id: String,
    pub default: Option<Vec<Value>>,
    pub models: HashMap<String, Vec<Value>>,
    pub request_overrides: Option<Value>,
    pub created_at: String,
    pub updated_at: String,
    /// Catalog warnings are returned only by single-workspace operations.
    pub problems: Option<Vec<Value>>,
    pub problems_truncated: Option<bool>,
}

/// Omit a field to preserve it or pass JSON null to clear it.
#[derive(Debug, Clone, Serialize, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct UpdateProviderRoutingConfigRequest {
    #[builder(default, setter(strip_option, name = "default_routes"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    #[builder(default, setter(strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models: Option<Value>,
    #[builder(default, setter(strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_overrides: Option<Value>,
    #[builder(default, setter(strip_option, into))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

impl UpdateProviderRoutingConfigRequest {
    pub fn builder() -> UpdateProviderRoutingConfigRequestBuilder {
        UpdateProviderRoutingConfigRequestBuilder::default()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct DeleteProviderRoutingConfigResponse {
    pub deleted: bool,
    pub id: String,
}

fn url(ctx: &RequestContext<'_>, workspace_id: &str) -> Result<String, OpenRouterError> {
    Ok(format!(
        "{}/routing/provider-configs/{}",
        ctx.base_url,
        encoded_path_segment(workspace_id)?
    ))
}

pub(crate) async fn list(
    ctx: &RequestContext<'_>,
) -> Result<Vec<ProviderRoutingConfig>, OpenRouterError> {
    let url = format!("{}/routing/provider-configs", ctx.base_url);
    let req = request::with_bearer_auth(request::get(ctx.http_client, &url), ctx.credential);
    let result: ApiResponse<_> = response::send_json(req, "list provider routing configs").await?;
    Ok(result.data)
}

pub(crate) async fn get(
    ctx: &RequestContext<'_>,
    workspace_id: &str,
) -> Result<ProviderRoutingConfig, OpenRouterError> {
    let req = request::with_bearer_auth(
        request::get(ctx.http_client, &url(ctx, workspace_id)?),
        ctx.credential,
    );
    let result: ApiResponse<_> = response::send_json(req, "get provider routing config").await?;
    Ok(result.data)
}

pub(crate) async fn update(
    ctx: &RequestContext<'_>,
    workspace_id: &str,
    patch: &UpdateProviderRoutingConfigRequest,
) -> Result<ProviderRoutingConfig, OpenRouterError> {
    let req = request::with_bearer_auth(
        request::patch(ctx.http_client, &url(ctx, workspace_id)?),
        ctx.credential,
    )
    .json(patch);
    let result: ApiResponse<_> = response::send_json(req, "update provider routing config").await?;
    Ok(result.data)
}

pub(crate) async fn delete(
    ctx: &RequestContext<'_>,
    workspace_id: &str,
    updated_at: Option<&str>,
) -> Result<DeleteProviderRoutingConfigResponse, OpenRouterError> {
    let mut req = request::with_bearer_auth(
        request::delete(ctx.http_client, &url(ctx, workspace_id)?),
        ctx.credential,
    );
    if let Some(time) = updated_at {
        req = req.query(&[("updated_at", time)]);
    }
    response::send_json(req, "delete provider routing config").await
}

/// Workspace shadow routing rule (`GET/POST/PATCH /routing/shadow-rules`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct ShadowRule {
    pub id: String,
    pub workspace_id: String,
    pub source_model: String,
    pub target_endpoint_id: Option<String>,
    pub target_byok_key_id: Option<String>,
    pub target_model: Option<String>,
    pub sample_percent: Option<u32>,
    pub enabled: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Request body for `POST /routing/shadow-rules`.
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct CreateShadowRuleRequest {
    #[builder(setter(into))]
    pub workspace_id: String,
    #[builder(setter(into))]
    pub source_model: String,
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_endpoint_id: Option<String>,
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_byok_key_id: Option<String>,
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_model: Option<String>,
    #[builder(default, setter(strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_percent: Option<u32>,
    #[builder(default, setter(strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl CreateShadowRuleRequest {
    pub fn builder() -> CreateShadowRuleRequestBuilder {
        CreateShadowRuleRequestBuilder::default()
    }
}

/// Request body for `PATCH /routing/shadow-rules/{id}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct UpdateShadowRuleRequest {
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_model: Option<String>,
    #[builder(default, setter(strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[builder(default, setter(custom))]
    #[serde(
        default,
        deserialize_with = "crate::utils::deserialize_nullable_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub sample_percent: Option<Option<u32>>,
    #[builder(default, setter(custom))]
    #[serde(
        default,
        deserialize_with = "crate::utils::deserialize_nullable_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_endpoint_id: Option<Option<String>>,
    #[builder(default, setter(custom))]
    #[serde(
        default,
        deserialize_with = "crate::utils::deserialize_nullable_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_byok_key_id: Option<Option<String>>,
    #[builder(default, setter(custom))]
    #[serde(
        default,
        deserialize_with = "crate::utils::deserialize_nullable_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_model: Option<Option<String>>,
}

impl UpdateShadowRuleRequest {
    pub fn builder() -> UpdateShadowRuleRequestBuilder {
        UpdateShadowRuleRequestBuilder::default()
    }
}

impl UpdateShadowRuleRequestBuilder {
    pub fn sample_percent(&mut self, value: u32) -> &mut Self {
        self.sample_percent = Some(Some(Some(value)));
        self
    }

    pub fn clear_sample_percent(&mut self) -> &mut Self {
        self.sample_percent = Some(Some(None));
        self
    }

    pub fn target_endpoint_id(&mut self, value: impl Into<String>) -> &mut Self {
        self.target_endpoint_id = Some(Some(Some(value.into())));
        self
    }

    pub fn clear_target_endpoint_id(&mut self) -> &mut Self {
        self.target_endpoint_id = Some(Some(None));
        self
    }

    pub fn target_byok_key_id(&mut self, value: impl Into<String>) -> &mut Self {
        self.target_byok_key_id = Some(Some(Some(value.into())));
        self
    }

    pub fn clear_target_byok_key_id(&mut self) -> &mut Self {
        self.target_byok_key_id = Some(Some(None));
        self
    }

    pub fn target_model(&mut self, value: impl Into<String>) -> &mut Self {
        self.target_model = Some(Some(Some(value.into())));
        self
    }

    pub fn clear_target_model(&mut self) -> &mut Self {
        self.target_model = Some(Some(None));
        self
    }
}

/// Response payload for `DELETE /routing/shadow-rules/{id}`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeleteShadowRuleResponse {
    pub deleted: bool,
}

/// Candidate endpoint target returned by `GET /routing/shadow-rules/targets`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct ShadowRuleEndpointTarget {
    pub id: String,
    pub model: String,
    pub provider_name: String,
    pub is_private: bool,
    pub is_draft: bool,
    pub quantization: Option<String>,
    pub service_tier: Option<String>,
    pub provider_region: Option<String>,
    pub ineligibility_reasons: Option<Vec<String>>,
}

/// Candidate BYOK key target returned by `GET /routing/shadow-rules/targets`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct ShadowRuleByokKeyTarget {
    pub id: String,
    pub name: String,
    pub allowed_models: Option<Vec<String>>,
}

/// Target discovery response for `GET /routing/shadow-rules/targets`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct ShadowRuleTargets {
    pub endpoints: Vec<ShadowRuleEndpointTarget>,
    pub byok_keys: Vec<ShadowRuleByokKeyTarget>,
}

fn shadow_rule_url(ctx: &RequestContext<'_>, id: &str) -> Result<String, OpenRouterError> {
    Ok(format!(
        "{}/routing/shadow-rules/{}",
        ctx.base_url,
        encoded_path_segment(id)?
    ))
}

pub(crate) async fn list_shadow_rules(
    ctx: &RequestContext<'_>,
    workspace_id: &str,
) -> Result<Vec<ShadowRule>, OpenRouterError> {
    let url = format!("{}/routing/shadow-rules", ctx.base_url);
    let req = request::with_bearer_auth(request::get(ctx.http_client, &url), ctx.credential)
        .query(&[("workspace_id", workspace_id)]);
    let result: ApiResponse<Vec<ShadowRule>> =
        response::send_json(req, "list shadow rules").await?;
    Ok(result.data)
}

pub(crate) async fn create_shadow_rule(
    ctx: &RequestContext<'_>,
    body: &CreateShadowRuleRequest,
) -> Result<ShadowRule, OpenRouterError> {
    let url = format!("{}/routing/shadow-rules", ctx.base_url);
    let req =
        request::with_bearer_auth(request::post(ctx.http_client, &url), ctx.credential).json(body);
    let result: ApiResponse<ShadowRule> = response::send_json(req, "create shadow rule").await?;
    Ok(result.data)
}

pub(crate) async fn list_shadow_rule_targets(
    ctx: &RequestContext<'_>,
    workspace_id: &str,
    model: Option<&str>,
) -> Result<ShadowRuleTargets, OpenRouterError> {
    let url = format!("{}/routing/shadow-rules/targets", ctx.base_url);
    let mut query = vec![("workspace_id", workspace_id)];
    if let Some(model) = model {
        query.push(("model", model));
    }
    let req = request::with_bearer_auth(request::get(ctx.http_client, &url), ctx.credential)
        .query(&query);
    let result: ApiResponse<ShadowRuleTargets> =
        response::send_json(req, "list shadow rule targets").await?;
    Ok(result.data)
}

pub(crate) async fn get_shadow_rule(
    ctx: &RequestContext<'_>,
    id: &str,
) -> Result<ShadowRule, OpenRouterError> {
    let req = request::with_bearer_auth(
        request::get(ctx.http_client, &shadow_rule_url(ctx, id)?),
        ctx.credential,
    );
    let result: ApiResponse<ShadowRule> = response::send_json(req, "get shadow rule").await?;
    Ok(result.data)
}

pub(crate) async fn update_shadow_rule(
    ctx: &RequestContext<'_>,
    id: &str,
    patch: &UpdateShadowRuleRequest,
) -> Result<ShadowRule, OpenRouterError> {
    let req = request::with_bearer_auth(
        request::patch(ctx.http_client, &shadow_rule_url(ctx, id)?),
        ctx.credential,
    )
    .json(patch);
    let result: ApiResponse<ShadowRule> = response::send_json(req, "update shadow rule").await?;
    Ok(result.data)
}

pub(crate) async fn delete_shadow_rule(
    ctx: &RequestContext<'_>,
    id: &str,
) -> Result<DeleteShadowRuleResponse, OpenRouterError> {
    let req = request::with_bearer_auth(
        request::delete(ctx.http_client, &shadow_rule_url(ctx, id)?),
        ctx.credential,
    );
    response::send_json(req, "delete shadow rule").await
}
