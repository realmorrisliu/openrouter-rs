use std::collections::HashMap;

use derive_builder::Builder;
use futures_util::{StreamExt, stream::BoxStream};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};
use serde_json::{Map, Value, json};

use crate::transport::RequestContext;
use crate::{
    api::chat::{CacheControl, DebugOptions, Plugin, TraceOptions},
    error::OpenRouterError,
    strip_option_map_setter, strip_option_vec_setter,
    transport::{
        request as transport_request, response as transport_response, sse::response_lines,
    },
    types::{OpenRouterExperimentalMetadata, ProviderPreferences, completion::ErrorCode},
    utils::parse_sse_frames,
};

/// OpenAI access programs a request asks to run under.
///
/// A program other than `standard` is only accepted on BYOK requests running on
/// your own OpenAI key, and requests on OpenRouter's OpenAI credentials always
/// run `standard`.
#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct AccessPrograms {
    /// Cyber access program: `standard`, `daybreak_blue`, or `daybreak_red`.
    #[builder(setter(into))]
    pub cyber: String,
}

impl AccessPrograms {
    pub fn builder() -> AccessProgramsBuilder {
        AccessProgramsBuilder::default()
    }
}

/// Server-side context management entry for `POST /responses`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct ResponsesContextManagement {
    #[serde(rename = "type")]
    #[builder(setter(into))]
    pub strategy_type: String,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact_threshold: Option<u64>,
    #[builder(setter(custom), default)]
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

impl ResponsesContextManagement {
    pub fn builder() -> ResponsesContextManagementBuilder {
        ResponsesContextManagementBuilder::default()
    }

    pub fn compaction(compact_threshold: Option<u64>) -> Self {
        Self {
            strategy_type: "compaction".to_string(),
            compact_threshold,
            extra: HashMap::new(),
        }
    }
}

impl ResponsesContextManagementBuilder {
    pub fn extra(&mut self, extra: HashMap<String, Value>) -> &mut Self {
        self.extra = Some(extra);
        self
    }

    pub fn option(&mut self, key: impl Into<String>, value: Value) -> &mut Self {
        self.extra
            .get_or_insert_with(HashMap::new)
            .insert(key.into(), value);
        self
    }
}

/// Request body for the OpenRouter Responses API (`POST /responses`).
#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct ResponsesRequest {
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    input: Option<Value>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    deferred_tools: Option<Value>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    instructions: Option<String>,

    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata: Option<HashMap<String, String>>,

    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<Value>>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_choice: Option<Value>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    parallel_tool_calls: Option<bool>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,

    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    models: Option<Vec<String>>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<Value>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning: Option<Value>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    max_output_tokens: Option<u32>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f64>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    top_logprobs: Option<u32>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tool_calls: Option<u32>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    presence_penalty: Option<f64>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    frequency_penalty: Option<f64>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    top_k: Option<f64>,

    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    image_config: Option<HashMap<String, Value>>,

    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    modalities: Option<Vec<String>>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    prompt_cache_key: Option<String>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    previous_response_id: Option<String>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    prompt: Option<Value>,

    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    include: Option<Vec<String>>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    background: Option<bool>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    safety_identifier: Option<String>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    store: Option<bool>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    service_tier: Option<String>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    truncation: Option<String>,

    /// Up to four stop sequences, or a single string; `Value` keeps both wire forms.
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    stop: Option<Value>,

    #[builder(setter(skip), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<bool>,

    #[builder(setter(strip_option), default)]
    #[serde(skip)]
    experimental_metadata: Option<OpenRouterExperimentalMetadata>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    provider: Option<ProviderPreferences>,

    /// OpenAI access programs for this request; only set it when your own
    /// OpenAI key is enrolled in a Daybreak program.
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    access_programs: Option<AccessPrograms>,

    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    plugins: Option<Vec<Plugin>>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    route: Option<String>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    user: Option<String>,

    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    session_id: Option<String>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_control: Option<CacheControl>,

    #[builder(setter(custom), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    context_management: Option<Vec<ResponsesContextManagement>>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    trace: Option<TraceOptions>,

    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    debug: Option<DebugOptions>,
}

impl ResponsesRequestBuilder {
    strip_option_map_setter!(metadata, String, String);
    strip_option_vec_setter!(tools, Value);
    strip_option_vec_setter!(models, String);
    strip_option_map_setter!(image_config, String, Value);
    strip_option_vec_setter!(modalities, String);
    strip_option_vec_setter!(include, String);
    strip_option_vec_setter!(plugins, Plugin);
    strip_option_vec_setter!(context_management, ResponsesContextManagement);

    /// Set the request input from typed [`ResponsesInputItem`] values.
    ///
    /// Replaces any previously configured `input` value with a JSON array of
    /// serialized items.
    pub fn input_items<T>(&mut self, items: T) -> &mut Self
    where
        T: IntoIterator<Item = ResponsesInputItem>,
    {
        let values = items.into_iter().map(Value::from).collect();
        self.input = Some(Some(Value::Array(values)));
        self
    }

    /// Append a single typed [`ResponsesInputItem`] to the request input array.
    ///
    /// If `input` is unset or not a JSON array, it is replaced with a single-item
    /// array containing `item`.
    pub fn input_item(&mut self, item: ResponsesInputItem) -> &mut Self {
        let value = Value::from(item);
        if let Some(Some(Value::Array(ref mut items))) = self.input {
            items.push(value);
        } else {
            self.input = Some(Some(Value::Array(vec![value])));
        }
        self
    }

    /// Add a single typed function tool definition to the request.
    pub fn function_tool(&mut self, tool: ResponsesFunctionTool) -> &mut Self {
        if let Some(Some(ref mut existing_tools)) = self.tools {
            existing_tools.push(Value::from(tool));
        } else {
            self.tools = Some(Some(vec![Value::from(tool)]));
        }
        self
    }

    /// Add multiple typed function tool definitions to the request.
    pub fn function_tools<T>(&mut self, tools: T) -> &mut Self
    where
        T: IntoIterator<Item = ResponsesFunctionTool>,
    {
        for tool in tools {
            self.function_tool(tool);
        }
        self
    }

    /// Add a single OpenRouter server tool to the request.
    pub fn server_tool(&mut self, tool: crate::types::ServerTool) -> &mut Self {
        if let Some(Some(ref mut existing_tools)) = self.tools {
            existing_tools.push(Value::from(tool));
        } else {
            self.tools = Some(Some(vec![Value::from(tool)]));
        }
        self
    }

    /// Add multiple OpenRouter server tools to the request.
    pub fn server_tools<T>(&mut self, tools: T) -> &mut Self
    where
        T: IntoIterator<Item = crate::types::ServerTool>,
    {
        for tool in tools {
            self.server_tool(tool);
        }
        self
    }

    /// Force the model to call a specific OpenRouter server tool.
    pub fn force_server_tool(&mut self, tool_type: impl Into<String>) -> &mut Self {
        self.tool_choice = Some(Some(responses_server_tool_choice(tool_type.into())));
        self
    }
}

fn responses_server_tool_choice(tool_type: String) -> Value {
    match tool_type.as_str() {
        "web_search_preview" | "web_search_preview_2025_03_11" | "apply_patch" | "shell" => {
            json!({"type": tool_type})
        }
        _ => json!({
            "type": "allowed_tools",
            "mode": "required",
            "tools": [{"type": tool_type}]
        }),
    }
}

impl ResponsesRequest {
    pub fn builder() -> ResponsesRequestBuilder {
        ResponsesRequestBuilder::default()
    }

    pub fn new(model: impl Into<String>, input: Value) -> Self {
        Self::builder()
            .model(model.into())
            .input(input)
            .build()
            .expect("Failed to build ResponsesRequest")
    }

    fn stream(&self, stream: bool) -> Self {
        let mut req = self.clone();
        req.stream = Some(stream);
        req
    }

    pub fn experimental_metadata(&self) -> Option<OpenRouterExperimentalMetadata> {
        self.experimental_metadata
    }

    pub(crate) fn requires_openrouter_files_tool_header(&self) -> bool {
        self.tools.as_deref().is_some_and(|tools| {
            tools
                .iter()
                .any(crate::types::ServerTool::is_files_tool_value)
        })
    }
}

/// Non-streaming response payload returned by `POST /responses`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ResponsesResponse {
    pub id: Option<String>,
    #[serde(rename = "object")]
    pub object_type: Option<String>,
    pub created_at: Option<u64>,
    pub model: Option<String>,
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<Value>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

impl ResponsesResponse {
    /// Parse `output` into typed [`ResponsesOutputItem`] values.
    ///
    /// Unknown or unrecognized item shapes fall back to
    /// [`ResponsesOutputItem::Unknown`] rather than failing.
    pub fn output_items(&self) -> Vec<ResponsesOutputItem> {
        self.output
            .as_deref()
            .unwrap_or_default()
            .iter()
            .cloned()
            .map(ResponsesOutputItem::from_value)
            .collect()
    }

    /// Parse `usage` into a typed [`ResponsesUsage`] structure, if present.
    pub fn typed_usage(&self) -> Result<Option<ResponsesUsage>, OpenRouterError> {
        self.usage
            .as_ref()
            .map(|value| serde_json::from_value::<ResponsesUsage>(value.clone()))
            .transpose()
            .map_err(OpenRouterError::from)
    }

    /// Concatenate all `output_text` parts from message items in `output`.
    pub fn output_text(&self) -> String {
        let mut combined = String::new();
        for item in self.output_items() {
            if let ResponsesOutputItem::Message(message) = item {
                combined.push_str(&message.text());
            }
        }
        combined
    }

    /// Error reported on a response whose `status` is `failed`, if present.
    ///
    /// Includes OpenRouter's top-level `error_type`, which is more precise than
    /// the native error code.
    pub fn typed_error(&self) -> Option<ResponsesError> {
        let error = self.extra.get("error").filter(|error| !error.is_null())?;
        let mut typed = serde_json::from_value(error.clone()).unwrap_or_else(|_| ResponsesError {
            extra: HashMap::from([("error".to_string(), error.clone())]),
            ..ResponsesError::default()
        });
        if typed.error_type.is_none() {
            typed.error_type = self
                .extra
                .get("error_type")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
        }
        Some(typed)
    }

    /// Why a response with `status` `incomplete` stopped early, such as
    /// `max_output_tokens` or `content_filter`.
    pub fn incomplete_reason(&self) -> Option<&str> {
        self.extra
            .get("incomplete_details")?
            .get("reason")?
            .as_str()
    }
}

/// Error reported by a failed response or a streamed `error` event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ResponsesError {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Canonical OpenRouter error category, such as `provider_overloaded`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_type: Option<String>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

impl std::fmt::Display for ResponsesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message.as_deref().unwrap_or("no error message"))?;
        if let Some(code) = &self.code {
            write!(f, " [code={code}]")?;
        }
        if let Some(error_type) = &self.error_type {
            write!(f, " [error_type={error_type}]")?;
        }
        Ok(())
    }
}

impl std::error::Error for ResponsesError {}

#[derive(Serialize)]
struct TaggedItem<'a, T> {
    #[serde(rename = "type")]
    item_type: &'static str,
    #[serde(flatten)]
    inner: &'a T,
}

fn strip_type_field(value: &Value) -> Value {
    let mut cloned = value.clone();
    if let Value::Object(ref mut map) = cloned {
        map.remove("type");
    }
    cloned
}

/// Typed function tool definition for `POST /responses`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct ResponsesFunctionTool {
    #[builder(setter(into))]
    pub name: String,
    #[builder(setter(into, strip_option), default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Value>,
    #[builder(setter(strip_option), default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[builder(setter(custom), default)]
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

impl ResponsesFunctionTool {
    pub fn builder() -> ResponsesFunctionToolBuilder {
        ResponsesFunctionToolBuilder::default()
    }

    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            parameters: None,
            strict: None,
            extra: HashMap::new(),
        }
    }
}

impl ResponsesFunctionToolBuilder {
    pub fn extra(&mut self, extra: HashMap<String, Value>) -> &mut Self {
        self.extra = Some(extra);
        self
    }

    pub fn option(&mut self, key: impl Into<String>, value: Value) -> &mut Self {
        self.extra
            .get_or_insert_with(HashMap::new)
            .insert(key.into(), value);
        self
    }
}

impl From<ResponsesFunctionTool> for Value {
    fn from(tool: ResponsesFunctionTool) -> Self {
        serde_json::to_value(TaggedItem {
            item_type: "function",
            inner: &tool,
        })
        .expect("ResponsesFunctionTool serialization should not fail")
    }
}

/// Typed input message item for `POST /responses`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResponsesInputMessage {
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub role: String,
    pub content: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Typed function call output item sent back to `POST /responses`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResponsesFunctionCallOutput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub call_id: String,
    pub output: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Typed `output_text` content part inside a [`ResponsesOutputMessage`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResponsesOutputText {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotations: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<Vec<Value>>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Typed `refusal` content part inside a [`ResponsesOutputMessage`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResponsesRefusal {
    pub refusal: String,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Content part inside a [`ResponsesOutputMessage`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ResponsesOutputContent {
    OutputText(ResponsesOutputText),
    Refusal(ResponsesRefusal),
    Unknown(Value),
}

impl ResponsesOutputContent {
    pub fn from_value(value: Value) -> Self {
        match value.get("type").and_then(Value::as_str) {
            Some("output_text") => serde_json::from_value(strip_type_field(&value))
                .map(Self::OutputText)
                .unwrap_or(Self::Unknown(value)),
            Some("refusal") => serde_json::from_value(strip_type_field(&value))
                .map(Self::Refusal)
                .unwrap_or(Self::Unknown(value)),
            _ => Self::Unknown(value),
        }
    }
}

impl Serialize for ResponsesOutputContent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::OutputText(part) => TaggedItem {
                item_type: "output_text",
                inner: part,
            }
            .serialize(serializer),
            Self::Refusal(part) => TaggedItem {
                item_type: "refusal",
                inner: part,
            }
            .serialize(serializer),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for ResponsesOutputContent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        Ok(Self::from_value(value))
    }
}

/// Typed `message` output item returned by `POST /responses`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResponsesOutputMessage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default)]
    pub content: Vec<ResponsesOutputContent>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

impl ResponsesOutputMessage {
    /// Concatenate all `output_text` parts in this message.
    pub fn text(&self) -> String {
        let mut combined = String::new();
        for part in &self.content {
            if let ResponsesOutputContent::OutputText(text_part) = part {
                combined.push_str(&text_part.text);
            }
        }
        combined
    }
}

/// Typed `function_call` item returned by `POST /responses` and replayable as input.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResponsesFunctionCall {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub call_id: String,
    pub name: String,
    pub arguments: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    #[serde(rename = "async", default, skip_serializing_if = "Option::is_none")]
    pub is_async: Option<bool>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Typed `reasoning` item returned by `POST /responses` and replayable as input.
///
/// Preserves `signature`, `encrypted_content`, and any unmodeled upstream fields
/// in `extra` for lossless multi-turn round-trips.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResponsesReasoningItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encrypted_content: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

impl ResponsesReasoningItem {
    /// Extract text entries from `summary` items that carry a string `text` field.
    pub fn summary_texts(&self) -> Vec<&str> {
        self.summary
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(|entry| entry.get("text").and_then(Value::as_str))
            .collect()
    }
}

/// Typed output item returned in [`ResponsesResponse::output`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ResponsesOutputItem {
    Message(ResponsesOutputMessage),
    FunctionCall(ResponsesFunctionCall),
    Reasoning(ResponsesReasoningItem),
    Unknown(Value),
}

impl ResponsesOutputItem {
    /// Convert a raw JSON output item into a typed [`ResponsesOutputItem`].
    ///
    /// Never fails: unknown item types or unexpected field shapes fall back to
    /// [`ResponsesOutputItem::Unknown`].
    pub fn from_value(value: Value) -> Self {
        match value.get("type").and_then(Value::as_str) {
            Some("message") => serde_json::from_value(strip_type_field(&value))
                .map(Self::Message)
                .unwrap_or(Self::Unknown(value)),
            Some("function_call") => serde_json::from_value(strip_type_field(&value))
                .map(Self::FunctionCall)
                .unwrap_or(Self::Unknown(value)),
            Some("reasoning") => serde_json::from_value(strip_type_field(&value))
                .map(Self::Reasoning)
                .unwrap_or(Self::Unknown(value)),
            _ => Self::Unknown(value),
        }
    }
}

impl Serialize for ResponsesOutputItem {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Message(message) => TaggedItem {
                item_type: "message",
                inner: message,
            }
            .serialize(serializer),
            Self::FunctionCall(call) => TaggedItem {
                item_type: "function_call",
                inner: call,
            }
            .serialize(serializer),
            Self::Reasoning(reasoning) => TaggedItem {
                item_type: "reasoning",
                inner: reasoning,
            }
            .serialize(serializer),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for ResponsesOutputItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        Ok(Self::from_value(value))
    }
}

impl From<ResponsesOutputItem> for Value {
    fn from(item: ResponsesOutputItem) -> Self {
        serde_json::to_value(item).expect("ResponsesOutputItem serialization should not fail")
    }
}

/// Typed input item accepted by [`ResponsesRequestBuilder::input_items`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ResponsesInputItem {
    Message(ResponsesInputMessage),
    FunctionCall(ResponsesFunctionCall),
    FunctionCallOutput(ResponsesFunctionCallOutput),
    Reasoning(ResponsesReasoningItem),
    Raw(Value),
}

impl ResponsesInputItem {
    pub fn user(content: impl Into<String>) -> Self {
        Self::message("user", Value::String(content.into()))
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self::message("system", Value::String(content.into()))
    }

    pub fn developer(content: impl Into<String>) -> Self {
        Self::message("developer", Value::String(content.into()))
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self::message("assistant", Value::String(content.into()))
    }

    pub fn message(role: impl Into<String>, content: impl Into<Value>) -> Self {
        Self::Message(ResponsesInputMessage {
            item_type: None,
            id: None,
            role: role.into(),
            content: content.into(),
            status: None,
            extra: HashMap::new(),
        })
    }

    pub fn function_call_output(call_id: impl Into<String>, output: impl Into<String>) -> Self {
        Self::function_call_output_value(call_id, Value::String(output.into()))
    }

    pub fn function_call_output_value(call_id: impl Into<String>, output: Value) -> Self {
        Self::FunctionCallOutput(ResponsesFunctionCallOutput {
            id: None,
            call_id: call_id.into(),
            output,
            status: None,
            extra: HashMap::new(),
        })
    }

    pub fn raw(value: Value) -> Self {
        Self::Raw(value)
    }

    pub fn from_value(value: Value) -> Self {
        match value.get("type").and_then(Value::as_str) {
            Some("function_call") => serde_json::from_value(strip_type_field(&value))
                .map(Self::FunctionCall)
                .unwrap_or(Self::Raw(value)),
            Some("function_call_output") => serde_json::from_value(strip_type_field(&value))
                .map(Self::FunctionCallOutput)
                .unwrap_or(Self::Raw(value)),
            Some("reasoning") => serde_json::from_value(strip_type_field(&value))
                .map(Self::Reasoning)
                .unwrap_or(Self::Raw(value)),
            Some("message") => serde_json::from_value(value.clone())
                .map(Self::Message)
                .unwrap_or(Self::Raw(value)),
            None if value.get("role").is_some() && value.get("content").is_some() => {
                serde_json::from_value(value.clone())
                    .map(Self::Message)
                    .unwrap_or(Self::Raw(value))
            }
            _ => Self::Raw(value),
        }
    }
}

impl From<ResponsesOutputItem> for ResponsesInputItem {
    fn from(item: ResponsesOutputItem) -> Self {
        match item {
            ResponsesOutputItem::Message(message) => {
                let content = serde_json::to_value(message.content)
                    .expect("ResponsesOutputContent serialization should not fail");
                Self::Message(ResponsesInputMessage {
                    item_type: Some("message".to_string()),
                    id: message.id,
                    role: message.role,
                    content,
                    status: message.status,
                    extra: message.extra,
                })
            }
            ResponsesOutputItem::FunctionCall(call) => Self::FunctionCall(call),
            ResponsesOutputItem::Reasoning(reasoning) => Self::Reasoning(reasoning),
            ResponsesOutputItem::Unknown(value) => Self::Raw(value),
        }
    }
}

impl Serialize for ResponsesInputItem {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Message(message) => message.serialize(serializer),
            Self::FunctionCall(call) => TaggedItem {
                item_type: "function_call",
                inner: call,
            }
            .serialize(serializer),
            Self::FunctionCallOutput(output) => TaggedItem {
                item_type: "function_call_output",
                inner: output,
            }
            .serialize(serializer),
            Self::Reasoning(reasoning) => TaggedItem {
                item_type: "reasoning",
                inner: reasoning,
            }
            .serialize(serializer),
            Self::Raw(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for ResponsesInputItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        Ok(Self::from_value(value))
    }
}

impl From<ResponsesInputItem> for Value {
    fn from(item: ResponsesInputItem) -> Self {
        serde_json::to_value(item).expect("ResponsesInputItem serialization should not fail")
    }
}

/// Input token breakdown returned inside [`ResponsesUsage`].
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ResponsesInputTokensDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens_details: Option<Value>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Output token breakdown returned inside [`ResponsesUsage`].
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ResponsesOutputTokensDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_tokens: Option<u64>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Typed token and cost usage returned by `POST /responses`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ResponsesUsage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens_details: Option<ResponsesInputTokensDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens_details: Option<ResponsesOutputTokensDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_byok: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_details: Option<Value>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Streaming event payload returned by `POST /responses` when `stream=true`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ResponsesStreamEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    #[serde(flatten)]
    pub data: HashMap<String, Value>,
}

impl ResponsesStreamEvent {
    /// Convert this raw event into a typed [`ResponsesTypedStreamEvent`].
    ///
    /// Never fails: unmodeled event types and unexpected field shapes are
    /// returned unchanged as [`ResponsesTypedStreamEvent::Unknown`].
    pub fn into_typed(self) -> ResponsesTypedStreamEvent {
        use ResponsesTypedStreamEvent as Typed;

        let typed = match self.event_type.as_str() {
            "response.output_item.added" => self.decode().map(Typed::OutputItemAdded),
            "response.output_item.done" => self.decode().map(Typed::OutputItemDone),
            "response.output_text.delta" => self.decode().map(Typed::OutputTextDelta),
            "response.refusal.delta" => self.decode().map(Typed::RefusalDelta),
            "response.reasoning_text.delta" => self.decode().map(Typed::ReasoningTextDelta),
            "response.reasoning_summary_text.delta" => {
                self.decode().map(Typed::ReasoningSummaryTextDelta)
            }
            "response.function_call_arguments.delta" => {
                self.decode().map(Typed::FunctionCallArgumentsDelta)
            }
            "response.completed" => self.decode().map(Typed::Completed),
            "response.incomplete" => self.decode().map(Typed::Incomplete),
            "response.failed" => self.decode().map(Typed::Failed),
            "error" => self.decode().map(Typed::Error),
            _ => None,
        };
        typed.unwrap_or(Typed::Unknown(self))
    }

    fn decode<T: DeserializeOwned>(&self) -> Option<T> {
        let mut fields: Map<String, Value> = self
            .data
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        if let Some(sequence_number) = self.sequence_number {
            fields.insert("sequence_number".to_string(), sequence_number.into());
        }
        serde_json::from_value(Value::Object(fields)).ok()
    }
}

/// Typed view of a [`ResponsesStreamEvent`], covering the events an agent loop
/// needs: incremental output, finished output items, and how the stream ended.
///
/// Every other event is available as [`Unknown`](Self::Unknown). A later release
/// may move an event from `Unknown` to its own variant.
///
/// ```rust,no_run
/// use futures_util::StreamExt;
/// use openrouter_rs::api::responses::{
///     ResponsesInputItem, ResponsesRequest, ResponsesTypedStreamEvent,
/// };
///
/// # async fn example(client: openrouter_rs::OpenRouterClient, request: ResponsesRequest) -> Result<(), Box<dyn std::error::Error>> {
/// let mut history: Vec<ResponsesInputItem> = Vec::new();
/// let mut stream = client.responses().stream(&request).await?;
///
/// while let Some(event) = stream.next().await {
///     match event?.into_typed() {
///         ResponsesTypedStreamEvent::OutputTextDelta(text) => print!("{}", text.delta),
///         ResponsesTypedStreamEvent::OutputItemDone(done) => history.push(done.item.into()),
///         ResponsesTypedStreamEvent::Failed(failed) => {
///             eprintln!("failed: {:?}", failed.response.typed_error());
///         }
///         _ => {}
///     }
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ResponsesTypedStreamEvent {
    /// `response.output_item.added`: an output item started. Its content is
    /// still partial.
    OutputItemAdded(ResponsesStreamItem),
    /// `response.output_item.done`: an output item finished. This is the version
    /// to execute or replay as input.
    OutputItemDone(ResponsesStreamItem),
    /// `response.output_text.delta`
    OutputTextDelta(ResponsesStreamDelta),
    /// `response.refusal.delta`
    RefusalDelta(ResponsesStreamDelta),
    /// `response.reasoning_text.delta`
    ReasoningTextDelta(ResponsesStreamDelta),
    /// `response.reasoning_summary_text.delta`
    ReasoningSummaryTextDelta(ResponsesStreamDelta),
    /// `response.function_call_arguments.delta`: a fragment of the JSON
    /// arguments. The finished call arrives in [`OutputItemDone`](Self::OutputItemDone).
    FunctionCallArgumentsDelta(ResponsesStreamDelta),
    /// `response.completed`: terminal event of a successful stream.
    Completed(ResponsesStreamResponse),
    /// `response.incomplete`: terminal event of a stream that stopped early. See
    /// [`ResponsesResponse::incomplete_reason`].
    Incomplete(ResponsesStreamResponse),
    /// `response.failed`: terminal event of a failed stream. See
    /// [`ResponsesResponse::typed_error`].
    Failed(ResponsesStreamResponse),
    /// `error`: failure reported directly on the event.
    Error(ResponsesError),
    /// Any other event, or a known event with an unexpected shape.
    Unknown(ResponsesStreamEvent),
}

impl Serialize for ResponsesTypedStreamEvent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::OutputItemAdded(event) => TaggedItem {
                item_type: "response.output_item.added",
                inner: event,
            }
            .serialize(serializer),
            Self::OutputItemDone(event) => TaggedItem {
                item_type: "response.output_item.done",
                inner: event,
            }
            .serialize(serializer),
            Self::OutputTextDelta(event) => TaggedItem {
                item_type: "response.output_text.delta",
                inner: event,
            }
            .serialize(serializer),
            Self::RefusalDelta(event) => TaggedItem {
                item_type: "response.refusal.delta",
                inner: event,
            }
            .serialize(serializer),
            Self::ReasoningTextDelta(event) => TaggedItem {
                item_type: "response.reasoning_text.delta",
                inner: event,
            }
            .serialize(serializer),
            Self::ReasoningSummaryTextDelta(event) => TaggedItem {
                item_type: "response.reasoning_summary_text.delta",
                inner: event,
            }
            .serialize(serializer),
            Self::FunctionCallArgumentsDelta(event) => TaggedItem {
                item_type: "response.function_call_arguments.delta",
                inner: event,
            }
            .serialize(serializer),
            Self::Completed(event) => TaggedItem {
                item_type: "response.completed",
                inner: event,
            }
            .serialize(serializer),
            Self::Incomplete(event) => TaggedItem {
                item_type: "response.incomplete",
                inner: event,
            }
            .serialize(serializer),
            Self::Failed(event) => TaggedItem {
                item_type: "response.failed",
                inner: event,
            }
            .serialize(serializer),
            Self::Error(event) => TaggedItem {
                item_type: "error",
                inner: event,
            }
            .serialize(serializer),
            Self::Unknown(event) => event.serialize(serializer),
        }
    }
}

/// Incremental text carried by the delta events of [`ResponsesTypedStreamEvent`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResponsesStreamDelta {
    pub delta: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    /// Position of the item in the response output.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_index: Option<u64>,
    /// Position of the content part in the item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_index: Option<u64>,
    /// Position of the summary part in a reasoning item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_index: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Output item carried by [`ResponsesTypedStreamEvent::OutputItemAdded`] and
/// [`ResponsesTypedStreamEvent::OutputItemDone`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ResponsesStreamItem {
    pub item: ResponsesOutputItem,
    /// Position of the item in the response output.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_index: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

/// Response snapshot carried by the terminal events of
/// [`ResponsesTypedStreamEvent`].
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ResponsesStreamResponse {
    pub response: ResponsesResponse,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<u64>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, Value>,
}

pub(crate) async fn create_response_with_client(
    ctx: &RequestContext<'_>,
    request: &ResponsesRequest,
) -> Result<ResponsesResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let url = format!("{base_url}/responses");
    let request = request.stream(false);

    let request_builder = transport_request::with_experimental_metadata_header(
        transport_request::with_client_request_headers(
            transport_request::post(http_client, &url),
            api_key,
            x_title,
            http_referer,
            app_categories,
        )?,
        &request.experimental_metadata,
    );
    let request_builder = transport_request::with_openrouter_files_tool_header(
        request_builder,
        request.requires_openrouter_files_tool_header(),
    );

    let req = request_builder.json(&request);
    let response_data: ResponsesResponse =
        transport_response::send_json(req, "responses API").await?;
    Ok(response_data)
}

pub(crate) async fn stream_response_with_client(
    ctx: &RequestContext<'_>,
    request: &ResponsesRequest,
) -> Result<BoxStream<'static, Result<ResponsesStreamEvent, OpenRouterError>>, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        x_title,
        http_referer,
        app_categories,
        ..
    } = *ctx;
    let url = format!("{base_url}/responses");
    let request = request.stream(true);

    let request_builder = transport_request::with_experimental_metadata_header(
        transport_request::with_client_request_headers(
            transport_request::post(http_client, &url),
            api_key,
            x_title,
            http_referer,
            app_categories,
        )?,
        &request.experimental_metadata,
    );
    let request_builder = transport_request::with_openrouter_files_tool_header(
        request_builder,
        request.requires_openrouter_files_tool_header(),
    );

    let response = request_builder.json(&request).send().await?;

    if response.status().is_success() {
        let lines = parse_sse_frames(response_lines(response))
            .map(|frame| Ok(serde_json::from_str::<ResponsesStreamEvent>(&frame?.data)?))
            .boxed();

        Ok(lines)
    } else {
        Err(transport_response::error_from_response(response).await)
    }
}
