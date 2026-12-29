use std::collections::HashMap;

use derive_builder::Builder;
use futures_util::{
    StreamExt,
    stream::{self, BoxStream},
};
use http::header::CONTENT_TYPE;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use urlencoding::encode;

use crate::transport::RequestContext;
use crate::{
    api::chat::TraceOptions,
    error::OpenRouterError,
    strip_option_vec_setter,
    transport::{
        request as transport_request, response as transport_response, sse::response_lines,
    },
    types::AnthropicCacheCreation,
    utils::parse_sse_frames,
};

/// One image URL payload used as an image generation reference.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageUrl {
    pub url: String,
}

impl ImageUrl {
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }
}

/// Reference image used to guide image generation.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageInputReference {
    #[serde(rename = "type")]
    pub content_type: String,
    pub image_url: ImageUrl,
}

impl ImageInputReference {
    pub fn new(url: impl Into<String>) -> Self {
        Self::image_url(url)
    }

    pub fn image_url(url: impl Into<String>) -> Self {
        Self {
            content_type: "image_url".to_string(),
            image_url: ImageUrl::new(url),
        }
    }
}

/// Provider-specific passthrough options for image generation.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[non_exhaustive]
pub struct ImageProviderOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_fallbacks: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<HashMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_collection: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zdr: Option<bool>,
}

impl ImageProviderOptions {
    pub fn new(options: HashMap<String, Value>) -> Self {
        Self {
            options: Some(options),
            ..Self::default()
        }
    }

    pub fn allow_fallbacks(mut self, allow_fallbacks: bool) -> Self {
        self.allow_fallbacks = Some(allow_fallbacks);
        self
    }

    /// Provider data-retention policy (`allow` or `deny`); unknown future
    /// policies remain representable as strings.
    pub fn data_collection(mut self, policy: impl Into<String>) -> Self {
        self.data_collection = Some(policy.into());
        self
    }

    /// Restrict routing to ZDR (zero data retention) endpoints.
    pub fn zdr(mut self, zdr: bool) -> Self {
        self.zdr = Some(zdr);
        self
    }

    pub fn ignore<T, S>(mut self, providers: T) -> Self
    where
        T: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.ignore = Some(providers.into_iter().map(Into::into).collect());
        self
    }

    pub fn only<T, S>(mut self, providers: T) -> Self
    where
        T: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.only = Some(providers.into_iter().map(Into::into).collect());
        self
    }

    pub fn order<T, S>(mut self, providers: T) -> Self
    where
        T: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.order = Some(providers.into_iter().map(Into::into).collect());
        self
    }

    pub fn sort(mut self, sort: impl Into<Value>) -> Self {
        self.sort = Some(sort.into());
        self
    }
}

/// Request payload for `POST /images`.
/// Encrypted image edit state passed back to continue editing a generated image.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ImageEditDetail {
    #[serde(rename = "type")]
    pub detail_type: String,
    pub format: String,
    pub data: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

impl ImageEditDetail {
    pub fn encrypted(format: impl Into<String>, data: impl Into<String>) -> Self {
        Self {
            detail_type: "image_edit.encrypted".to_string(),
            format: format.into(),
            data: data.into(),
            id: None,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct ImageGenerationRequest {
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[builder(setter(into))]
    pub model: String,
    #[builder(setter(into), default)]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub prompt: String,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_references: Option<Vec<ImageInputReference>>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_compression: Option<u32>,
    /// Frames to generate, for animated output formats.
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_count: Option<u32>,
    /// Per-frame duration in milliseconds, for animated output formats.
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_duration_ms: Option<u32>,
    /// Encrypted image edit state carried from a prior image generation response.
    #[builder(setter(strip_option), default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_edit_details: Option<Vec<ImageEditDetail>>,
    /// Overlay image drawn onto the generation; the upstream shape is still
    /// moving, so the raw payload is kept.
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub markup: Option<Value>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<ImageProviderOptions>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    #[builder(setter(skip), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<bool>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace: Option<TraceOptions>,
}

impl ImageGenerationRequestBuilder {
    strip_option_vec_setter!(input_references, ImageInputReference);
}

impl ImageGenerationRequest {
    pub fn builder() -> ImageGenerationRequestBuilder {
        ImageGenerationRequestBuilder::default()
    }

    pub(crate) fn stream(&self, stream: bool) -> Self {
        let mut req = self.clone();
        req.stream = Some(stream);
        req
    }
}

/// One generated image returned by `POST /images`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct GeneratedImage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b64_json: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Token and cost usage returned by image generation responses.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageGenerationUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_byok: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_creation: Option<AnthropicCacheCreation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_tool_use: Option<crate::types::completion::ServerToolUseDetails>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Non-streaming response returned by `POST /images`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageGenerationResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    pub created: u64,
    pub data: Vec<GeneratedImage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<ImageGenerationUsage>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Descriptor for one supported image-generation request parameter.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageCapabilityDescriptor {
    #[serde(rename = "type")]
    pub capability_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// Smallest accepted shorter side of each reference image, in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_edge: Option<u64>,
    /// Largest accepted longer side of each reference image, in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_edge: Option<u64>,
    /// Largest accepted pixel count (`width * height`) of each reference image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_pixels: Option<u64>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Architecture metadata returned by image model discovery endpoints.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageModelArchitecture {
    pub input_modalities: Vec<String>,
    pub output_modalities: Vec<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Image model metadata returned by `GET /images/models`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageModel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_modalities: Option<Vec<super::models::ModelModality>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_modalities: Option<Vec<super::models::ModelModality>>,
    pub id: String,
    pub name: String,
    pub description: String,
    pub created: u64,
    pub architecture: ImageModelArchitecture,
    pub supported_parameters: HashMap<String, ImageCapabilityDescriptor>,
    pub supports_streaming: bool,
    pub endpoints: String,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// One billable pricing line for an image provider.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImagePricingEntry {
    pub billable: String,
    pub unit: String,
    pub cost_usd: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Endpoint metadata for one image generation provider.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageEndpoint {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_image_role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_modalities: Option<Vec<super::models::ModelModality>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_modalities: Option<Vec<super::models::ModelModality>>,
    pub provider_name: String,
    pub provider_slug: String,
    pub provider_tag: Option<String>,
    pub supported_parameters: HashMap<String, ImageCapabilityDescriptor>,
    #[serde(default)]
    pub allowed_passthrough_parameters: Vec<String>,
    pub supports_streaming: bool,
    pub pricing: Vec<ImagePricingEntry>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Response returned by `GET /images/models/{author}/{slug}/endpoints`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageModelEndpointsResponse {
    pub id: String,
    pub endpoints: Vec<ImageEndpoint>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Partial-image event emitted by streaming image generation.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImagePartialImageEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub partial_image_index: u32,
    pub b64_json: String,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

fn completed_event_type<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    let kind = String::deserialize(deserializer)?;
    if kind == "image_generation.completed" {
        Ok(kind)
    } else {
        Err(serde::de::Error::custom(
            "expected image_generation.completed",
        ))
    }
}

/// Completion event emitted by streaming image generation.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageCompletedEvent {
    #[serde(rename = "type", deserialize_with = "completed_event_type")]
    pub event_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b64_json: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<Value>,
    pub created: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<ImageGenerationUsage>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageTextChunkEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub phase: String,
    pub text: String,
}

/// Error details emitted by streaming image generation.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageStreamError {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub error_type: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Error event emitted by streaming image generation.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageStreamErrorEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub error: ImageStreamError,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Streaming image generation event payload.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ImageStreamEvent {
    PartialImage(ImagePartialImageEvent),
    Completed(ImageCompletedEvent),
    TextChunk(ImageTextChunkEvent),
    Error(ImageStreamErrorEvent),
    Other(Value),
}

/// SSE data wrapper returned by `POST /images` when `stream=true`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ImageStreamingResponse {
    pub data: ImageStreamEvent,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

pub(crate) async fn create_image_generation_with_client(
    ctx: &RequestContext<'_>,
    request: &ImageGenerationRequest,
) -> Result<ImageGenerationResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let url = format!("{base_url}/images");
    let request = request.stream(false);
    let req = transport_request::with_client_request_headers(
        transport_request::post(http_client, &url),
        api_key,
        x_title,
        http_referer,
        app_categories,
    )?
    .json(&request);
    transport_response::send_json(req, "image generation").await
}

pub(crate) async fn stream_image_generation_with_client(
    ctx: &RequestContext<'_>,
    request: &ImageGenerationRequest,
) -> Result<BoxStream<'static, Result<ImageStreamingResponse, OpenRouterError>>, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let url = format!("{base_url}/images");
    let request = request.stream(true);
    let response = transport_request::with_client_request_headers(
        transport_request::post(http_client, &url),
        api_key,
        x_title,
        http_referer,
        app_categories,
    )?
    .json(&request)
    .send()
    .await?;

    if response.status().is_success() {
        if is_sse_response(&response) {
            let lines = parse_sse_frames(response_lines(response))
                .map(|frame| {
                    Ok(serde_json::from_str::<ImageStreamingResponse>(
                        &frame?.data,
                    )?)
                })
                .boxed();

            Ok(lines)
        } else {
            let response: ImageGenerationResponse =
                transport_response::parse_json_response(response, "image generation").await?;
            Ok(buffered_image_response_stream(response))
        }
    } else {
        Err(transport_response::error_from_response(response).await)
    }
}

fn is_sse_response(response: &crate::transport::Response) -> bool {
    response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(|value| {
            value
                .split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .eq_ignore_ascii_case("text/event-stream")
        })
        .unwrap_or(false)
}

fn buffered_image_response_stream(
    response: ImageGenerationResponse,
) -> BoxStream<'static, Result<ImageStreamingResponse, OpenRouterError>> {
    let created = response.created;
    let data = response.data;
    let mut usage = response.usage;
    let mut response_extra = response.extra;
    if let Some(expiry) = response.expires_at {
        response_extra.insert("expires_at".into(), expiry.into());
    }

    stream::iter(data.into_iter().map(move |image| {
        Ok(ImageStreamingResponse {
            data: ImageStreamEvent::Completed(ImageCompletedEvent {
                event_type: "image_generation.completed".to_string(),
                b64_json: image.b64_json,
                url: image.url,
                layer: image.layer,
                created,
                media_type: image.media_type,
                usage: usage.take(),
                extra: image.extra,
            }),
            extra: response_extra.clone(),
        })
    }))
    .boxed()
}

pub(crate) async fn list_image_models_with_client(
    ctx: &RequestContext<'_>,
) -> Result<Vec<ImageModel>, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/images/models");
    let req =
        transport_request::with_bearer_auth(transport_request::get(http_client, &url), api_key);
    let payload: crate::types::ApiResponse<Vec<ImageModel>> =
        transport_response::send_json(req, "image models").await?;
    Ok(payload.data)
}

pub(crate) async fn list_image_model_endpoints_with_client(
    ctx: &RequestContext<'_>,
    author: &str,
    slug: &str,
) -> Result<ImageModelEndpointsResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        ..
    } = *ctx;
    let encoded_author = encode(author);
    let encoded_slug = encode(slug);
    let url = format!("{base_url}/images/models/{encoded_author}/{encoded_slug}/endpoints");
    let req =
        transport_request::with_bearer_auth(transport_request::get(http_client, &url), api_key);
    transport_response::send_json(req, "image model endpoints").await
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImageGenerationJobResponse {
    pub id: String,
    pub polling_url: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urls: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<ImageGenerationUsage>,
}
