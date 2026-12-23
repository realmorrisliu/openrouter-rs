//! Organization-wide API key tag key definitions (`/api-key-tags`, management key).

use derive_builder::Builder;
use serde::{Deserialize, Serialize};

use crate::{
    error::OpenRouterError,
    transport::{RequestContext, request, response},
    types::ApiResponse,
    utils::encoded_path_segment,
};

/// Organization-wide API key tag key definition.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApiKeyTagDefinition {
    /// Tag key as carried on API keys (matched case-insensitively).
    pub key: String,
    /// When true, members may assign only values listed in `allowed_values`.
    pub is_values_locked: bool,
    /// Approved values for the key, sorted.
    pub allowed_values: Vec<String>,
}

/// Request body for `POST /api-key-tags`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct CreateApiKeyTagRequest {
    #[builder(setter(into))]
    pub key: String,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_values_locked: Option<bool>,
    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_values: Option<Vec<String>>,
}

impl CreateApiKeyTagRequest {
    pub fn builder() -> CreateApiKeyTagRequestBuilder {
        CreateApiKeyTagRequestBuilder::default()
    }
}

impl CreateApiKeyTagRequestBuilder {
    pub fn allowed_values<T, S>(&mut self, values: T) -> &mut Self
    where
        T: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.allowed_values = Some(Some(values.into_iter().map(Into::into).collect()));
        self
    }
}

/// Request body for `PATCH /api-key-tags/{key}`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct UpdateApiKeyTagRequest {
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_values_locked: Option<bool>,
    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_values: Option<Vec<String>>,
}

impl UpdateApiKeyTagRequest {
    pub fn builder() -> UpdateApiKeyTagRequestBuilder {
        UpdateApiKeyTagRequestBuilder::default()
    }
}

impl UpdateApiKeyTagRequestBuilder {
    pub fn allowed_values<T, S>(&mut self, values: T) -> &mut Self
    where
        T: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.allowed_values = Some(Some(values.into_iter().map(Into::into).collect()));
        self
    }
}

/// Response payload for `DELETE /api-key-tags/{key}`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeleteApiKeyTagResponse {
    pub deleted: bool,
    pub removed_from_key_count: u64,
}

fn tag_url(ctx: &RequestContext<'_>, key: &str) -> Result<String, OpenRouterError> {
    Ok(format!(
        "{}/api-key-tags/{}",
        ctx.base_url,
        encoded_path_segment(key)?
    ))
}

pub(crate) async fn list(
    ctx: &RequestContext<'_>,
) -> Result<Vec<ApiKeyTagDefinition>, OpenRouterError> {
    let url = format!("{}/api-key-tags", ctx.base_url);
    let req = request::with_bearer_auth(request::get(ctx.http_client, &url), ctx.credential);
    let result: ApiResponse<Vec<ApiKeyTagDefinition>> =
        response::send_json(req, "list api key tags").await?;
    Ok(result.data)
}

pub(crate) async fn create(
    ctx: &RequestContext<'_>,
    body: &CreateApiKeyTagRequest,
) -> Result<ApiKeyTagDefinition, OpenRouterError> {
    let url = format!("{}/api-key-tags", ctx.base_url);
    let req =
        request::with_bearer_auth(request::post(ctx.http_client, &url), ctx.credential).json(body);
    let result: ApiResponse<ApiKeyTagDefinition> =
        response::send_json(req, "create api key tag").await?;
    Ok(result.data)
}

pub(crate) async fn get(
    ctx: &RequestContext<'_>,
    key: &str,
) -> Result<ApiKeyTagDefinition, OpenRouterError> {
    let req = request::with_bearer_auth(
        request::get(ctx.http_client, &tag_url(ctx, key)?),
        ctx.credential,
    );
    let result: ApiResponse<ApiKeyTagDefinition> =
        response::send_json(req, "get api key tag").await?;
    Ok(result.data)
}

pub(crate) async fn update(
    ctx: &RequestContext<'_>,
    key: &str,
    body: &UpdateApiKeyTagRequest,
) -> Result<ApiKeyTagDefinition, OpenRouterError> {
    let req = request::with_bearer_auth(
        request::patch(ctx.http_client, &tag_url(ctx, key)?),
        ctx.credential,
    )
    .json(body);
    let result: ApiResponse<ApiKeyTagDefinition> =
        response::send_json(req, "update api key tag").await?;
    Ok(result.data)
}

pub(crate) async fn delete(
    ctx: &RequestContext<'_>,
    key: &str,
) -> Result<DeleteApiKeyTagResponse, OpenRouterError> {
    let req = request::with_bearer_auth(
        request::delete(ctx.http_client, &tag_url(ctx, key)?),
        ctx.credential,
    );
    response::send_json(req, "delete api key tag").await
}
