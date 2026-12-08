use derive_builder::Builder;
use serde::{Deserialize, Serialize};

use crate::transport::RequestContext;
use crate::{
    api::chat::TraceOptions,
    error::OpenRouterError,
    transport::{request as transport_request, response as transport_response},
    types::ProviderPreferences,
};

/// One document input accepted by rerank requests.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
#[non_exhaustive]
pub enum RerankDocumentInput {
    Text(String),
    Multimodal {
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        image: Option<String>,
    },
}

impl RerankDocumentInput {
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    pub fn multimodal<T, U>(text: Option<T>, image: Option<U>) -> Self
    where
        T: Into<String>,
        U: Into<String>,
    {
        Self::Multimodal {
            text: text.map(Into::into),
            image: image.map(Into::into),
        }
    }
}

impl From<String> for RerankDocumentInput {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for RerankDocumentInput {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

/// Request payload for `POST /rerank`.
#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct RerankRequest {
    #[builder(setter(into))]
    pub model: String,
    #[builder(setter(into))]
    pub query: String,
    #[builder(setter(custom))]
    pub documents: Vec<RerankDocumentInput>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_n: Option<u32>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<ProviderPreferences>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace: Option<TraceOptions>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

impl RerankRequest {
    pub fn builder() -> RerankRequestBuilder {
        RerankRequestBuilder::default()
    }
}

impl RerankRequestBuilder {
    pub fn documents<T, S>(&mut self, items: T) -> &mut Self
    where
        T: IntoIterator<Item = S>,
        S: Into<RerankDocumentInput>,
    {
        self.documents = Some(items.into_iter().map(Into::into).collect());
        self
    }
}

/// The original document returned in a rerank result.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct RerankDocument {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

/// One scored rerank result.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct RerankResult {
    pub index: u64,
    pub relevance_score: f64,
    pub document: RerankDocument,
}

/// Usage statistics returned by rerank providers.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct RerankUsage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_units: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_tokens: Option<u64>,
}

/// Response payload for `POST /rerank`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct RerankResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    pub results: Vec<RerankResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<RerankUsage>,
}

pub(crate) async fn create_rerank_with_client(
    ctx: &RequestContext<'_>,
    request: &RerankRequest,
) -> Result<RerankResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let url = format!("{base_url}/rerank");
    let req = transport_request::with_client_request_headers(
        transport_request::post(http_client, &url),
        api_key,
        x_title,
        http_referer,
        app_categories,
    )?
    .json(request);
    transport_response::send_json(req, "rerank").await
}

pub(crate) async fn list_models_with_client(
    ctx: &RequestContext<'_>,
    pagination: Option<crate::types::PaginationOptions>,
) -> Result<Vec<super::models::Model>, OpenRouterError> {
    let url = format!("{}/rerank/models", ctx.base_url);
    let mut req = transport_request::with_request_metadata(
        transport_request::get(ctx.http_client, &url),
        ctx.x_title,
        ctx.http_referer,
        ctx.app_categories,
    )?;
    if !ctx.credential.is_empty() {
        req = transport_request::with_bearer_auth(req, ctx.credential);
    }
    if let Some(pagination) = pagination {
        req = req.query(&pagination);
    }
    let response: crate::types::ApiResponse<Vec<super::models::Model>> =
        transport_response::send_json(req, "rerank model list").await?;
    Ok(response.data)
}
