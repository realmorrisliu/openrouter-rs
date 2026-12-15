use std::collections::HashMap;

use derive_builder::Builder;
use futures_util::{StreamExt, stream::BoxStream};
use http::StatusCode;

use crate::transport::HttpClient;
use serde::{Deserialize, Serialize};

use crate::transport::RequestContext;
use crate::{
    api::chat::TraceOptions,
    error::OpenRouterError,
    strip_option_vec_setter,
    transport::{
        request as transport_request, response as transport_response, sse::response_lines,
    },
    utils::parse_sse_frames,
};

const OFFICIAL_SPEECH_PATH: &str = "/audio/speech";
pub(crate) const TRANSCRIPTIONS_PATH: &str = "/audio/transcriptions";
const LEGACY_TTS_PATH: &str = "/tts";

/// Speech model capabilities, aggregated across its serving endpoints.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpeechModel {
    pub id: String,
    pub name: String,
    pub description: String,
    pub created: u64,
    pub input_modalities: Vec<SpeechModality>,
    pub output_modalities: Vec<SpeechModality>,
    pub endpoints: Vec<SpeechModelEndpoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpeechModelEndpoint {
    pub provider_name: String,
    pub provider_slug: String,
    pub input_modalities: Vec<SpeechModality>,
    pub output_modalities: Vec<SpeechModality>,
}

/// A modality and its provider-specific input or output parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpeechModality {
    #[serde(rename = "type")]
    pub modality_type: String,
    #[serde(flatten)]
    pub capabilities: HashMap<String, serde_json::Value>,
}

pub(crate) async fn list_speech_models(
    ctx: &RequestContext<'_>,
) -> Result<Vec<SpeechModel>, OpenRouterError> {
    list_audio_models(ctx, OFFICIAL_SPEECH_PATH).await
}

pub(crate) async fn list_audio_models(
    ctx: &RequestContext<'_>,
    path: &str,
) -> Result<Vec<SpeechModel>, OpenRouterError> {
    let url = format!("{}{path}/models", ctx.base_url);
    let models: crate::types::ApiResponse<Vec<SpeechModel>> = transport_response::send_json(
        transport_request::get(ctx.http_client, &url),
        "audio model list",
    )
    .await?;
    Ok(models.data)
}

pub(crate) async fn get_speech_model(
    ctx: &RequestContext<'_>,
    author: &str,
    slug: &str,
) -> Result<SpeechModel, OpenRouterError> {
    get_audio_model(ctx, OFFICIAL_SPEECH_PATH, author, slug).await
}

pub(crate) async fn get_audio_model(
    ctx: &RequestContext<'_>,
    path: &str,
    author: &str,
    slug: &str,
) -> Result<SpeechModel, OpenRouterError> {
    let author = crate::utils::encoded_path_segment(author)?;
    let slug = crate::utils::encoded_path_segment(slug)?;
    let url = format!("{}{path}/models/{author}/{slug}", ctx.base_url);
    transport_response::send_json(transport_request::get(ctx.http_client, &url), "audio model")
        .await
}

/// A model in the public transcription catalog.
pub type TranscriptionModel = SpeechModel;

/// Supported audio output formats for `POST /audio/speech`.
#[non_exhaustive]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SpeechResponseFormat {
    Mp3,
    Pcm,
    Wav,
}

/// Output delivery mode for `POST /audio/speech`.
#[non_exhaustive]
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SpeechOutputDelivery {
    Stream,
    Url,
}

/// Inline framing for speech audio.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum SpeechStreamFormat {
    Audio,
    Sse,
}

/// Granularity of timestamps returned with synthesized speech.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum SpeechTimestampGranularity {
    Word,
    Character,
}

/// One timed unit of synthesized speech.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SpeechTimestamp {
    pub text: String,
    pub start: f64,
    pub end: f64,
}

/// Inline audio and alignment returned when timestamps are requested.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SpeechTimedAudio {
    pub audio: String,
    pub media_type: String,
    pub words: Option<Vec<SpeechTimestamp>>,
    pub characters: Option<Vec<SpeechTimestamp>>,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SpeechSeparatedTracks {
    pub tracks: Vec<SpeechAudioTrack>,
}

/// One separated track, with either base64 audio or a signed URL.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SpeechAudioTrack {
    #[serde(rename = "type")]
    pub track_type: String,
    pub description: Option<String>,
    pub media_type: String,
    pub audio: Option<String>,
    pub url: Option<String>,
    pub expires_at: Option<u64>,
}

/// A raw speech SSE event, including any mid-stream error event from the server.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SpeechStreamEvent {
    pub event: Option<String>,
    pub data: serde_json::Value,
}

/// Speech SSE events and the effective media type of the audio deltas.
#[non_exhaustive]
pub struct SpeechEventStream {
    pub audio_media_type: Option<String>,
    pub events: BoxStream<'static, Result<SpeechStreamEvent, OpenRouterError>>,
}

/// Signed URL payload returned by `POST /audio/speech` when `output_delivery` is `"url"`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SpeechUrlResponse {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Response returned by delivery-aware speech generation (`POST /audio/speech`).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum SpeechOutput {
    Bytes {
        data: Vec<u8>,
        content_type: Option<String>,
    },
    Url(SpeechUrlResponse),
    TimedAudio(SpeechTimedAudio),
    SeparatedTracks(SpeechSeparatedTracks),
}

/// Provider-specific passthrough options for speech requests.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[non_exhaustive]
pub struct SpeechProviderOptions {
    /// Provider data retention policy; unknown future policies remain representable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_collection: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zdr: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<HashMap<String, serde_json::Value>>,
}

impl SpeechProviderOptions {
    pub fn new(options: HashMap<String, serde_json::Value>) -> Self {
        Self {
            options: Some(options),
            ..Self::default()
        }
    }
}

/// Text or ordered speaker turns for speech generation.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
#[serde(untagged)]
pub enum SpeechInput {
    Text(String),
    Turns(Vec<SpeechTurn>),
}

impl From<String> for SpeechInput {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<&str> for SpeechInput {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<Vec<SpeechTurn>> for SpeechInput {
    fn from(turns: Vec<SpeechTurn>) -> Self {
        Self::Turns(turns)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct SpeechTurn {
    #[builder(setter(into))]
    pub text: String,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}

impl SpeechTurn {
    pub fn builder() -> SpeechTurnBuilder {
        SpeechTurnBuilder::default()
    }
}

/// Request payload for `POST /audio/speech`.
#[non_exhaustive]
#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
pub struct SpeechRequest {
    #[builder(setter(into))]
    pub input: SpeechInput,
    #[builder(setter(into))]
    pub model: String,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[builder(setter(into), default)]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub voice: String,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<SpeechProviderOptions>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<SpeechResponseFormat>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_delivery: Option<SpeechOutputDelivery>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_format: Option<SpeechStreamFormat>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub separate_tracks: Option<bool>,
    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_granularities: Option<Vec<SpeechTimestampGranularity>>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// Audio, transcript, or image references for voice cloning/design.
    /// Provider reference limits and capabilities are validated by the server.
    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_references: Option<Vec<SpeechInputReference>>,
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

impl SpeechRequest {
    pub fn builder() -> SpeechRequestBuilder {
        SpeechRequestBuilder::default()
    }
}

impl SpeechRequestBuilder {
    strip_option_vec_setter!(input_references, SpeechInputReference);
    strip_option_vec_setter!(timestamp_granularities, SpeechTimestampGranularity);
}

/// Base64-encoded reference audio for stateless voice cloning.
#[non_exhaustive]
#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError", validate = "Self::validate"))]
pub struct SpeechInputAudio {
    /// Base64-encoded audio data (a `data:` URL is also accepted).
    #[builder(setter(into), default)]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub data: String,
    /// Public audio URL. Supply exactly one of `data` or `url`.
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Audio format of the sample (e.g. `wav`, `mp3`), when known.
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

impl SpeechInputAudio {
    pub fn builder() -> SpeechInputAudioBuilder {
        SpeechInputAudioBuilder::default()
    }
}

/// Reference content part for stateless voice cloning (`POST /audio/speech`).
#[non_exhaustive]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum SpeechInputReference {
    /// Voice sample audio part.
    #[serde(rename = "input_audio")]
    InputAudio { input_audio: SpeechInputAudio },
    /// Image reference for voice design.
    #[serde(rename = "image_url")]
    ImageUrl { image_url: SpeechInputImage },
    /// Video reference for audio generation.
    #[serde(rename = "video_url")]
    VideoUrl { video_url: SpeechInputVideo },
    /// Transcript of the voice sample.
    #[serde(rename = "text")]
    Text { text: String },
}

impl SpeechInputReference {
    /// Build an `input_audio` reference part from base64-encoded audio data.
    pub fn audio(data: impl Into<String>) -> Self {
        Self::InputAudio {
            input_audio: SpeechInputAudio {
                data: data.into(),
                url: None,
                format: None,
            },
        }
    }

    pub fn audio_url(url: impl Into<String>) -> Self {
        Self::InputAudio {
            input_audio: SpeechInputAudio {
                data: String::new(),
                url: Some(url.into()),
                format: None,
            },
        }
    }

    pub fn image(url: impl Into<String>) -> Self {
        Self::ImageUrl {
            image_url: SpeechInputImage { url: url.into() },
        }
    }

    pub fn video(url: impl Into<String>) -> Self {
        Self::VideoUrl {
            video_url: SpeechInputVideo { url: url.into() },
        }
    }

    /// Build a `text` transcript reference part.
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text { text: text.into() }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct SpeechInputImage {
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct SpeechInputVideo {
    pub url: String,
}

/// Base64 or URL audio input for `POST /audio/transcriptions`.
/// For base64, `format` is required. For URL input it may be omitted.
#[non_exhaustive]
#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError", validate = "Self::validate"))]
pub struct TranscriptionInputAudio {
    #[builder(setter(into), default)]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub data: String,
    /// Public audio URL. Supply exactly one of `data` or `url`.
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[builder(setter(into), default)]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub format: String,
}

impl TranscriptionInputAudio {
    pub fn from_url(url: impl Into<String>) -> Self {
        Self {
            data: String::new(),
            url: Some(url.into()),
            format: String::new(),
        }
    }
    pub fn builder() -> TranscriptionInputAudioBuilder {
        TranscriptionInputAudioBuilder::default()
    }

    pub fn new(data: impl Into<String>, format: impl Into<String>) -> Self {
        Self {
            data: data.into(),
            url: None,
            format: format.into(),
        }
    }
}

/// Provider-specific passthrough options for transcription requests.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[non_exhaustive]
pub struct TranscriptionProviderOptions {
    /// Provider data retention policy; unknown future policies remain representable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_collection: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zdr: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<HashMap<String, serde_json::Value>>,
}

impl TranscriptionProviderOptions {
    pub fn new(options: HashMap<String, serde_json::Value>) -> Self {
        Self {
            options: Some(options),
            ..Self::default()
        }
    }
}

/// Request payload for `POST /audio/transcriptions`.
#[non_exhaustive]
#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
pub struct TranscriptionRequest {
    #[builder(setter(into))]
    pub model: String,
    pub input_audio: TranscriptionInputAudio,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diarize: Option<bool>,
    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyterms: Option<Vec<String>>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<TranscriptionProviderOptions>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<String>,
    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_granularities: Option<Vec<String>>,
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

impl TranscriptionRequestBuilder {
    strip_option_vec_setter!(keyterms, String);
    pub fn timestamp_granularities<T, S>(&mut self, items: T) -> &mut Self
    where
        T: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.timestamp_granularities = Some(Some(items.into_iter().map(Into::into).collect()));
        self
    }
}

impl TranscriptionRequest {
    pub fn builder() -> TranscriptionRequestBuilder {
        TranscriptionRequestBuilder::default()
    }
}

/// Response payload from `POST /audio/transcriptions`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct TranscriptionResponse {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_confidence: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<TranscriptionEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<TranscriptionSegment>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<Vec<TranscriptionWord>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<TranscriptionUsage>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct TranscriptionSegment {
    pub id: i64,
    pub start: f64,
    pub end: f64,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speaker: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speaker_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tokens: Vec<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seek: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_logprob: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compression_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_speech_prob: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct TranscriptionWord {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub word_type: Option<String>,
    pub word: String,
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speaker: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speaker_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<i64>,
}

/// Usage metadata for audio transcription requests.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[non_exhaustive]
pub struct TranscriptionUsage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_tokens: Option<u64>,
}

pub(crate) async fn create_speech_with_client(
    ctx: &RequestContext<'_>,
    request: &SpeechRequest,
) -> Result<Vec<u8>, OpenRouterError> {
    Ok(send_speech_with_legacy_fallback(ctx, request)
        .await?
        .into_vec()
        .await?)
}

pub(crate) async fn create_speech_with_delivery_with_client(
    ctx: &RequestContext<'_>,
    request: &SpeechRequest,
) -> Result<SpeechOutput, OpenRouterError> {
    let response = send_speech_with_legacy_fallback(ctx, request).await?;
    let content_type = response
        .headers()
        .get(http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let is_json = content_type.as_deref().is_some_and(|value| {
        value
            .split(';')
            .next()
            .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("application/json"))
    });
    if is_json {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum SpeechJson {
            Tracks(SpeechSeparatedTracks),
            Timed(SpeechTimedAudio),
            Url(SpeechUrlResponse),
        }

        let payload =
            transport_response::parse_json_response(response, "speech JSON output").await?;
        Ok(match payload {
            SpeechJson::Tracks(tracks) => SpeechOutput::SeparatedTracks(tracks),
            SpeechJson::Timed(timed) => SpeechOutput::TimedAudio(timed),
            SpeechJson::Url(url) => SpeechOutput::Url(url),
        })
    } else {
        let data = response.into_vec().await?;
        Ok(SpeechOutput::Bytes { data, content_type })
    }
}

pub(crate) async fn stream_speech_with_client(
    ctx: &RequestContext<'_>,
    request: &SpeechRequest,
) -> Result<SpeechEventStream, OpenRouterError> {
    let mut request = request.clone();
    request.stream_format = Some(SpeechStreamFormat::Sse);
    let response = send_speech_with_legacy_fallback(ctx, &request).await?;
    let is_sse = response
        .headers()
        .get(http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("text/event-stream"));
    if !is_sse {
        return Err(OpenRouterError::ConfigError(
            "speech stream expected a text/event-stream response".to_string(),
        ));
    }

    let audio_media_type = response
        .headers()
        .get("x-audio-media-type")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let events = parse_sse_frames(response_lines(response))
        .map(|frame| {
            let frame = frame?;
            Ok(SpeechStreamEvent {
                event: frame.event,
                data: serde_json::from_str(&frame.data)?,
            })
        })
        .boxed();
    Ok(SpeechEventStream {
        audio_media_type,
        events,
    })
}

async fn send_speech_with_legacy_fallback(
    ctx: &RequestContext<'_>,
    request: &SpeechRequest,
) -> Result<crate::transport::Response, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let request_metadata = (x_title, http_referer, app_categories);
    let official_response = send_speech_request(
        http_client,
        base_url,
        api_key,
        request_metadata,
        request,
        OFFICIAL_SPEECH_PATH,
    )
    .await?;

    if official_response.status().is_success() {
        return Ok(official_response);
    }

    let official_error = transport_response::error_from_response(official_response).await;

    // Keep a narrow legacy fallback while upstream finishes the `/tts` -> `/audio/speech`
    // transition without masking request-level failures from the official route.
    if request.stream_format != Some(SpeechStreamFormat::Sse)
        && request.separate_tracks != Some(true)
        && request
            .timestamp_granularities
            .as_ref()
            .is_none_or(Vec::is_empty)
        && should_retry_legacy_tts(&official_error)
    {
        let legacy_response = send_speech_request(
            http_client,
            base_url,
            api_key,
            request_metadata,
            request,
            LEGACY_TTS_PATH,
        )
        .await?;

        if legacy_response.status().is_success() {
            return Ok(legacy_response);
        }

        return Err(transport_response::error_from_response(legacy_response).await);
    }

    Err(official_error)
}

pub(crate) async fn create_transcription_with_client(
    ctx: &RequestContext<'_>,
    request: &TranscriptionRequest,
) -> Result<TranscriptionResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let url = format!("{base_url}{TRANSCRIPTIONS_PATH}");
    let req = transport_request::with_client_request_headers(
        transport_request::post(http_client, &url),
        api_key,
        x_title,
        http_referer,
        app_categories,
    )?
    .json(request);
    transport_response::send_json(req, "audio transcription").await
}

async fn send_speech_request(
    http_client: &HttpClient,
    base_url: &str,
    api_key: &str,
    request_metadata: (&Option<String>, &Option<String>, &Option<Vec<String>>),
    request: &SpeechRequest,
    endpoint_path: &str,
) -> Result<crate::transport::Response, OpenRouterError> {
    let url = format!("{base_url}{endpoint_path}");
    Ok(transport_request::with_client_request_headers(
        transport_request::post(http_client, &url),
        api_key,
        request_metadata.0,
        request_metadata.1,
        request_metadata.2,
    )?
    .json(request)
    .send()
    .await?)
}

fn should_retry_legacy_tts(error: &OpenRouterError) -> bool {
    let OpenRouterError::Api(api_error) = error else {
        return false;
    };

    let message = api_error.message.trim().to_ascii_lowercase();
    match api_error.status {
        StatusCode::NOT_FOUND => {
            is_generic_status_page(&message, "404", "not found")
                || is_path_specific_route_error(&message)
        }
        StatusCode::METHOD_NOT_ALLOWED => {
            is_generic_status_page(&message, "405", "method not allowed")
                || is_path_specific_route_error(&message)
        }
        _ => false,
    }
}

fn is_generic_status_page(message: &str, code: &str, reason_phrase: &str) -> bool {
    let message = message.trim_end_matches(['.', '!', '?', ';']);
    let bare_reason_phrase = matches!(message, "not found" | "method not allowed");
    let exact_status_page = message == format!("{code} page {reason_phrase}")
        || message == format!("{code} {reason_phrase}")
        || message == format!("http/1.1 {code} {reason_phrase}")
        || message == format!("http/2 {code} {reason_phrase}");

    bare_reason_phrase || exact_status_page
}

fn is_path_specific_route_error(message: &str) -> bool {
    let route_unavailable_signal = message.contains("cannot post")
        || message.contains("cannot get")
        || message.contains("route")
        || message.contains("endpoint")
        || message.contains("path")
        || message.contains("method not allowed");

    route_unavailable_signal && message.contains(OFFICIAL_SPEECH_PATH)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct TranscriptionEntity {
    pub text: String,
    #[serde(rename = "type")]
    pub entity_type: String,
    pub start_char: i64,
    pub end_char: i64,
}

impl SpeechInputAudioBuilder {
    fn validate(&self) -> Result<(), OpenRouterError> {
        let has_data = self.data.as_ref().is_some_and(|value| !value.is_empty());
        let url = self.url.as_ref().and_then(Option::as_ref);
        if has_data == url.is_some() || url.is_some_and(String::is_empty) {
            return Err(OpenRouterError::ConfigError(
                "Supply exactly one of audio data or URL".into(),
            ));
        }
        Ok(())
    }
}

impl TranscriptionInputAudioBuilder {
    fn validate(&self) -> Result<(), OpenRouterError> {
        let has_data = self.data.as_ref().is_some_and(|value| !value.is_empty());
        let url = self.url.as_ref().and_then(Option::as_ref);
        if has_data == url.is_some() || url.is_some_and(String::is_empty) {
            return Err(OpenRouterError::ConfigError(
                "Supply exactly one of audio data or URL".into(),
            ));
        }
        if has_data && self.format.as_ref().is_none_or(|value| value.is_empty()) {
            return Err(OpenRouterError::ConfigError(
                "Base64 transcription audio requires a format".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpeechGenerationUsage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_characters: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_byok: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpeechGenerationJobResponse {
    pub id: String,
    pub polling_url: String,
    pub status: String,
    pub generation_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<SpeechGenerationUsage>,
}
