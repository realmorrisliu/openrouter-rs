use std::collections::HashMap;

use derive_builder::Builder;
use url::Url;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::transport::RequestContext;
use crate::{
    api::chat::TraceOptions,
    error::OpenRouterError,
    transport::{request as transport_request, response as transport_response},
    types::ProviderPreferences,
};

#[derive(Serialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct DecisionsRequest {
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_date: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets: Option<HashMap<String, Value>>,
    #[builder(setter(into))]
    pub model: String,
    #[builder(setter(into), default)]
    #[serde(skip_serializing_if = "Value::is_null")]
    pub state: Value,
    #[builder(setter(custom))]
    pub questions: HashMap<String, Value>,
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

impl DecisionsRequest {
    pub fn builder() -> DecisionsRequestBuilder {
        DecisionsRequestBuilder::default()
    }
}

impl DecisionsRequestBuilder {
    pub fn questions<I, K, V>(&mut self, questions: I) -> &mut Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<Value>,
    {
        self.questions = Some(
            questions
                .into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .collect(),
        );
        self
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct DecisionsUsage {
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
    pub input_tokens: u64,
    pub output_tokens: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct DecisionsResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annotations: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    pub answers: HashMap<String, Value>,
    pub usage: DecisionsUsage,
}

pub(crate) async fn create_with_client(
    ctx: &RequestContext<'_>,
    request: &DecisionsRequest,
) -> Result<DecisionsResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let mut url = Url::parse(base_url)
        .map_err(|error| OpenRouterError::ConfigError(format!("invalid base URL: {error}")))?;
    url.set_path("/api/alpha/decisions");
    url.set_query(None);
    url.set_fragment(None);
    let request_builder = transport_request::with_client_request_headers(
        transport_request::post(http_client, url.as_str()),
        api_key,
        x_title,
        http_referer,
        app_categories,
    )?;
    let response = request_builder.json(request).send().await?;
    transport_response::parse_or_error(response, "decisions").await
}

pub(crate) async fn create_system_one_with_client(
    ctx: &RequestContext<'_>,
    request: &DecisionsRequest,
) -> Result<DecisionsResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let request_builder = transport_request::with_client_request_headers(
        transport_request::post(http_client, &format!("{base_url}/systemone")),
        api_key,
        x_title,
        http_referer,
        app_categories,
    )?;
    let response = request_builder.json(request).send().await?;
    transport_response::parse_or_error(response, "system one").await
}

pub(crate) async fn create_v1(
    ctx: &RequestContext<'_>,
    request: &DecisionsRequest,
) -> Result<DecisionsResponse, OpenRouterError> {
    let url = format!("{}/decisions", ctx.base_url);
    let req = transport_request::with_client_request_headers(
        transport_request::post(ctx.http_client, &url),
        ctx.credential,
        ctx.x_title,
        ctx.http_referer,
        ctx.app_categories,
    )?
    .json(request);
    transport_response::send_json(req, "decisions").await
}
