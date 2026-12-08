//! Asynchronous batches for chat, Responses, Messages, embeddings, audio speech, and image generation.
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use urlencoding::encode;

use crate::transport::RequestContext;
use crate::{
    error::OpenRouterError,
    transport::{request, response},
};

#[derive(Serialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct CreateBatchRequest {
    #[builder(setter(into))]
    pub endpoint: String,
    #[builder(setter(into))]
    pub model: String,
    /// Callback URL notified when the batch reaches a terminal state.
    ///
    /// Upstream requires this property to appear before `requests` in the
    /// request body, so declaration order is significant here.
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_url: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion_window: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<BatchProviderPreferences>,
    /// Upstream requires inline requests to be the last field on the wire.
    #[serde(flatten)]
    pub source: BatchSource,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BatchSource {
    Requests(Vec<BatchRequest>),
    Input(BatchStorageReference),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct BatchStorageReference {
    pub uri: String,
}

impl CreateBatchRequestBuilder {
    pub fn requests(&mut self, requests: Vec<BatchRequest>) -> &mut Self {
        self.source(BatchSource::Requests(requests))
    }

    pub fn input(&mut self, uri: impl Into<String>) -> &mut Self {
        self.source(BatchSource::Input(BatchStorageReference {
            uri: uri.into(),
        }))
    }
}

impl CreateBatchRequest {
    pub fn builder() -> CreateBatchRequestBuilder {
        CreateBatchRequestBuilder::default()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct BatchRequest {
    pub custom_id: String,
    pub body: serde_json::Map<String, Value>,
}

impl BatchRequest {
    pub fn new(custom_id: impl Into<String>, body: serde_json::Map<String, Value>) -> Self {
        Self {
            custom_id: custom_id.into(),
            body,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[non_exhaustive]
pub struct BatchProviderPreferences {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_fallbacks: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct ListBatchesParams {
    #[builder(setter(strip_option), default)]
    pub limit: Option<u32>,
    #[builder(setter(into, strip_option), default)]
    pub after: Option<String>,
    #[builder(setter(custom), default)]
    pub status: Option<Vec<String>>,
    #[builder(setter(into, strip_option), default)]
    pub created_after: Option<String>,
    #[builder(setter(into, strip_option), default)]
    pub created_before: Option<String>,
}

impl ListBatchesParams {
    pub fn builder() -> ListBatchesParamsBuilder {
        ListBatchesParamsBuilder::default()
    }
}

impl ListBatchesParamsBuilder {
    pub fn status<I, S>(&mut self, values: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.status = Some(Some(values.into_iter().map(Into::into).collect()));
        self
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Batch {
    pub id: String,
    pub object: String,
    pub endpoint: String,
    pub model: String,
    pub completion_window: String,
    pub status: String,
    pub created_at: i64,
    /// Unix timestamp after which the assigned provider stops finishing requests.
    pub expires_at: Option<i64>,
    pub finalized_at: Option<i64>,
    /// Provider OpenRouter assigned to run the batch.
    pub provider: Option<String>,
    pub request_counts: BatchRequestCounts,
    pub usage: Option<Value>,
    pub results: Option<Vec<BatchResult>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<BatchStorageReference>,
    pub error: Option<BatchError>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct BatchRequestCounts {
    pub total: i64,
    pub completed: i64,
    pub failed: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct BatchError {
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct BatchResult {
    pub id: String,
    pub custom_id: String,
    pub response: Option<BatchResultResponse>,
    pub error: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct BatchResultResponse {
    pub status_code: i64,
    pub request_id: Option<String>,
    pub body: Value,
}

#[derive(Debug, Clone, Default, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct BatchResultsParams {
    #[builder(setter(strip_option), default)]
    pub limit: Option<u32>,
    #[builder(setter(into, strip_option), default)]
    pub cursor: Option<String>,
}

impl BatchResultsParams {
    pub fn builder() -> BatchResultsParamsBuilder {
        BatchResultsParamsBuilder::default()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct BatchResultsPageResponse {
    pub object: String,
    pub data: Vec<BatchResult>,
    pub has_more: bool,
    pub next_cursor: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ListBatchesResponse {
    pub object: String,
    pub data: Vec<Batch>,
    pub first_id: Option<String>,
    pub last_id: Option<String>,
    pub has_more: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct DeleteBatchResponse {
    pub id: String,
    pub object: String,
    pub deletion: BatchDeletionTargets,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct BatchDeletionTargets {
    pub openrouter: String,
    pub upstream: Option<BatchUpstreamDeletion>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct BatchUpstreamDeletion {
    pub provider: String,
    pub status: String,
}

pub(crate) async fn list_with_client(
    ctx: &RequestContext<'_>,
    params: &ListBatchesParams,
) -> Result<ListBatchesResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let mut query = Vec::new();
    if let Some(limit) = params.limit {
        query.push(("limit", limit.to_string()));
    }
    for (key, value) in [
        ("after", &params.after),
        ("created_after", &params.created_after),
        ("created_before", &params.created_before),
    ] {
        if let Some(value) = value {
            query.push((key, value.clone()));
        }
    }
    if let Some(statuses) = &params.status {
        query.extend(statuses.iter().map(|status| ("status", status.clone())));
    }
    parse(
        request::with_client_request_headers(
            request::get(http_client, &format!("{base_url}/batches")),
            api_key,
            x_title,
            http_referer,
            app_categories,
        )?
        .query(&query)
        .send()
        .await?,
    )
    .await
}

pub(crate) async fn create_with_client(
    ctx: &RequestContext<'_>,
    body: &CreateBatchRequest,
) -> Result<Batch, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    parse(
        request::with_client_request_headers(
            request::post(http_client, &format!("{base_url}/batches")),
            api_key,
            x_title,
            http_referer,
            app_categories,
        )?
        .json(body)
        .send()
        .await?,
    )
    .await
}

pub(crate) async fn get_with_client(
    ctx: &RequestContext<'_>,
    batch_id: &str,
) -> Result<Batch, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let url = format!("{base_url}/batches/{}", encode(batch_id));
    parse(
        request::with_client_request_headers(
            request::get(http_client, &url),
            api_key,
            x_title,
            http_referer,
            app_categories,
        )?
        .send()
        .await?,
    )
    .await
}

pub(crate) async fn cancel_with_client(
    ctx: &RequestContext<'_>,
    batch_id: &str,
) -> Result<Batch, OpenRouterError> {
    let id = crate::utils::encoded_path_segment(batch_id)?;
    let url = format!("{}/batches/{id}/cancel", ctx.base_url);
    let req = request::with_client_request_headers(
        request::post(ctx.http_client, &url),
        ctx.credential,
        ctx.x_title,
        ctx.http_referer,
        ctx.app_categories,
    )?;
    parse(req.send().await?).await
}

pub(crate) async fn get_results_with_client(
    ctx: &RequestContext<'_>,
    batch_id: &str,
    params: Option<&BatchResultsParams>,
) -> Result<BatchResultsPageResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let url = format!("{base_url}/batches/{}/results", encode(batch_id));
    let mut query: Vec<(&str, String)> = Vec::new();
    if let Some(params) = params {
        if let Some(limit) = params.limit {
            query.push(("limit", limit.to_string()));
        }
        if let Some(cursor) = &params.cursor {
            query.push(("cursor", cursor.clone()));
        }
    }
    let req = request::with_client_request_headers(
        request::get(http_client, &url),
        api_key,
        x_title,
        http_referer,
        app_categories,
    )?;
    let req = if query.is_empty() {
        req
    } else {
        req.query(&query)
    };
    parse(req.send().await?).await
}

pub(crate) async fn delete_with_client(
    ctx: &RequestContext<'_>,
    batch_id: &str,
) -> Result<DeleteBatchResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let url = format!("{base_url}/batches/{}", encode(batch_id));
    parse(
        request::with_client_request_headers(
            request::delete(http_client, &url),
            api_key,
            x_title,
            http_referer,
            app_categories,
        )?
        .send()
        .await?,
    )
    .await
}

async fn parse<T: serde::de::DeserializeOwned>(
    res: crate::transport::Response,
) -> Result<T, OpenRouterError> {
    response::parse_or_error(res, "batch").await
}
