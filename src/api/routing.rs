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
