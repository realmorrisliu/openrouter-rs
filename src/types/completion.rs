use std::collections::HashMap;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ReasoningDetail {
    /// The type of reasoning block (e.g., "reasoning.text", "reasoning.encrypted")
    #[serde(rename = "type")]
    pub block_type: String,
    /// The actual reasoning content (Anthropic uses "text" field)
    #[serde(alias = "content", default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Encrypted reasoning data (Gemini uses "data" field)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// Summary text for a `reasoning.summary` block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Cryptographic signature (Anthropic specific)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Format identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// ID of the reasoning block (Gemini specific)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Index of the reasoning block (Gemini specific)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    /// Server-tool name for `reasoning.server_tool_call` blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    /// Serialized server-tool arguments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<String>,
    /// Server-tool result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Tool-call identifier when supplied by the provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl ReasoningDetail {
    /// Get the text, encrypted data, or summary of this reasoning detail.
    pub fn content(&self) -> Option<&str> {
        self.text
            .as_deref()
            .or(self.data.as_deref())
            .or(self.summary.as_deref())
    }

    /// Get the type of this reasoning block
    pub fn reasoning_type(&self) -> &str {
        &self.block_type
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ResponseCostDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream_inference_request_cost: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_tool_cost: Option<f64>,
    /// Upstream provider cost attributed to completion tokens; OpenRouter may send `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_inference_completions_cost: Option<f64>,
    /// Upstream provider cost attributed to prompt tokens; OpenRouter may send `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_inference_prompt_cost: Option<f64>,
    /// Total upstream inference cost when provided separately by OpenRouter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_inference_cost: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ServerToolUseDetails {
    /// Number of OpenRouter server tool calls that executed and produced a result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls_executed: Option<u32>,
    /// Number of OpenRouter server-orchestrated tool calls requested by the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls_requested: Option<u32>,
    /// Number of web fetches performed by provider-native web fetch tools.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_fetch_requests: Option<u32>,
    /// Number of web searches performed by server-side tools.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_search_requests: Option<u32>,
}

/// Anthropic-style prompt-cache creation token breakdown.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct AnthropicCacheCreation {
    pub ephemeral_5m_input_tokens: u64,
    pub ephemeral_1h_input_tokens: u64,
}

/// Breakdown of cache write tokens by TTL tier.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CacheWriteTokensDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_30m_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_12h_tokens: Option<u32>,
}

/// Prompt token breakdown, including provider-reported cache reads and writes.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct PromptTokensDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens_details: Option<CacheWriteTokensDetails>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_tokens: Option<u32>,
}

/// Completion token breakdown; `reasoning_tokens` are part of `completion_tokens`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct CompletionTokensDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_tokens: Option<u32>,
}

/// Token and billing usage reported for chat completion responses.
///
/// Response payloads are intentionally constructed by deserialization rather than
/// by public struct literals, so new upstream usage fields can be typed without
/// forcing caller source changes.
///
/// ```compile_fail
/// use openrouter_rs::types::completion::ResponseUsage;
///
/// let usage = ResponseUsage {
///     prompt_tokens: 1,
///     completion_tokens: 2,
///     total_tokens: 3,
///     cost: None,
///     cost_details: None,
///     is_byok: None,
/// };
/// ```
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ResponseUsage {
    /// Including images and tools if any
    pub prompt_tokens: u32,
    /// The tokens generated
    pub completion_tokens: u32,
    /// Sum of the above two fields
    pub total_tokens: u32,
    /// Optional prompt token breakdown; absence does not imply a cache miss.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_tokens_details: Option<PromptTokensDetails>,
    /// Optional completion token breakdown, including reasoning tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_tokens_details: Option<CompletionTokensDetails>,
    /// Total OpenRouter request cost when returned by the API.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    /// Provider-level cost breakdown when returned by the API.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_details: Option<ResponseCostDetails>,
    /// Whether the request was billed through BYOK provider credentials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_byok: Option<bool>,
    /// Server-side tool execution usage when returned by OpenRouter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_tool_use_details: Option<ServerToolUseDetails>,
}

impl ResponseUsage {
    pub fn new(prompt_tokens: u32, completion_tokens: u32, total_tokens: u32) -> Self {
        Self {
            prompt_tokens,
            completion_tokens,
            total_tokens,
            prompt_tokens_details: None,
            completion_tokens_details: None,
            cost: None,
            cost_details: None,
            is_byok: None,
            server_tool_use_details: None,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

impl FunctionCall {
    pub fn new(name: impl Into<String>, arguments: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            arguments: arguments.into(),
        }
    }
}

fn default_tool_call_type() -> String {
    "function".to_string()
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ToolCall {
    pub id: String,
    /// Always "function" according to the TS type; some providers omit it.
    #[serde(rename = "type", default = "default_tool_call_type")]
    pub type_: String,
    pub function: FunctionCall,
    #[serde(default)]
    pub index: Option<u32>,
}

impl ToolCall {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        arguments: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            type_: "function".to_string(),
            function: FunctionCall::new(name, arguments),
            index: None,
        }
    }

    pub fn with_index(mut self, index: u32) -> Self {
        self.index = Some(index);
        self
    }
}

/// Partial function call data as received in streaming deltas.
///
/// Unlike [`FunctionCall`], all fields are optional because streaming chunks
/// may only contain fragments of the function call (e.g., just an arguments
/// fragment without the function name).
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[non_exhaustive]
pub struct PartialFunctionCall {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub arguments: Option<String>,
}

/// Partial tool call data as received in streaming deltas.
///
/// When the API streams a response that includes tool calls, each SSE chunk
/// contains only a fragment of the tool call data. The first chunk typically
/// contains `id`, `type`, and the function `name`, while subsequent chunks
/// contain fragments of the `arguments` string.
///
/// Use [`ToolAwareStream`](crate::types::stream::ToolAwareStream) to
/// automatically accumulate these partial chunks into complete [`ToolCall`]
/// objects.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[non_exhaustive]
pub struct PartialToolCall {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, rename = "type")]
    pub type_: Option<String>,
    #[serde(default)]
    pub function: Option<PartialFunctionCall>,
    #[serde(default)]
    pub index: Option<u32>,
}

impl ToolCall {
    /// Parse tool arguments into typed parameters
    ///
    /// # Examples
    ///
    /// ```rust
    /// use openrouter_rs::types::ToolCall;
    /// use openrouter_rs::types::typed_tool::TypedTool;
    /// use serde::{Deserialize, Serialize};
    /// use schemars::JsonSchema;
    ///
    /// #[derive(Serialize, Deserialize, JsonSchema)]
    /// struct WeatherParams {
    ///     location: String,
    /// }
    ///
    /// impl TypedTool for WeatherParams {
    ///     fn name() -> &'static str { "get_weather" }
    ///     fn description() -> &'static str { "Get weather" }
    /// }
    ///
    /// let tool_call = ToolCall::new("call_123", "get_weather", r#"{"location":"Paris"}"#);
    ///
    /// let params: WeatherParams = tool_call.parse_params()?;
    /// # Ok::<(), openrouter_rs::error::OpenRouterError>(())
    /// ```
    pub fn parse_params<T>(&self) -> Result<T, crate::error::OpenRouterError>
    where
        T: crate::types::typed_tool::TypedTool,
    {
        serde_json::from_str(&self.function.arguments)
            .map_err(crate::error::OpenRouterError::Serialization)
    }

    /// Check if this tool call matches a specific tool type
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use openrouter_rs::types::ToolCall;
    /// # use openrouter_rs::types::typed_tool::TypedTool;
    /// # use serde::{Deserialize, Serialize};
    /// # use schemars::JsonSchema;
    /// # #[derive(Serialize, Deserialize, JsonSchema)]
    /// # struct WeatherParams { location: String }
    /// # impl TypedTool for WeatherParams {
    /// #     fn name() -> &'static str { "get_weather" }
    /// #     fn description() -> &'static str { "Get weather" }
    /// # }
    /// # let tool_call = ToolCall::new("call_123", "get_weather", r#"{"location":"Paris"}"#);
    /// if tool_call.is_tool::<WeatherParams>() {
    ///     let params = tool_call.parse_params::<WeatherParams>()?;
    ///     // Handle weather tool
    /// }
    /// # Ok::<(), openrouter_rs::error::OpenRouterError>(())
    /// ```
    pub fn is_tool<T>(&self) -> bool
    where
        T: crate::types::typed_tool::TypedTool,
    {
        self.function.name == T::name()
    }

    /// Get the tool name
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use openrouter_rs::types::ToolCall;
    /// # let tool_call = ToolCall::new("call_123", "get_weather", "{}");
    /// match tool_call.name() {
    ///     "get_weather" => { /* handle weather */ }
    ///     "calculator" => { /* handle calculator */ }
    ///     _ => { /* unknown tool */ }
    /// }
    /// ```
    pub fn name(&self) -> &str {
        &self.function.name
    }

    /// Get the raw JSON arguments as a string
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use openrouter_rs::types::ToolCall;
    /// # let tool_call = ToolCall::new("call_123", "get_weather", r#"{"location":"Paris"}"#);
    /// println!("Raw arguments: {}", tool_call.arguments_json());
    /// ```
    pub fn arguments_json(&self) -> &str {
        &self.function.arguments
    }

    /// Get the tool call ID
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use openrouter_rs::types::ToolCall;
    /// # let tool_call = ToolCall::new("call_123", "get_weather", "{}");
    /// println!("Tool call ID: {}", tool_call.id());
    /// ```
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the tool type (usually "function")
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use openrouter_rs::types::ToolCall;
    /// # let tool_call = ToolCall::new("call_123", "get_weather", "{}");
    /// assert_eq!(tool_call.tool_type(), "function");
    /// ```
    pub fn tool_type(&self) -> &str {
        &self.type_
    }
}

/// The code of an error reported inside a choice.
///
/// OpenRouter sends a number, but some upstream providers send a string.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[serde(untagged)]
pub enum ErrorCode {
    Number(i64),
    Text(String),
}

impl ErrorCode {
    /// The code as a number, parsing a numeric string code.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            ErrorCode::Number(code) => Some(*code),
            ErrorCode::Text(code) => code.parse().ok(),
        }
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorCode::Number(code) => write!(f, "{code}"),
            ErrorCode::Text(code) => f.write_str(code),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ErrorResponse {
    #[serde(default)]
    pub code: Option<ErrorCode>,
    pub message: String,
    pub metadata: Option<HashMap<String, Value>>,
}

fn extract_text_from_content_value(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        Value::Object(part) => extract_text_from_content_part(part),
        Value::Array(parts) => {
            let text = parts
                .iter()
                .filter_map(|part| match part {
                    Value::Object(part) => extract_text_from_content_part(part),
                    _ => None,
                })
                .collect::<String>();

            (!text.is_empty()).then_some(text)
        }
        _ => None,
    }
}

fn extract_text_from_content_part(part: &serde_json::Map<String, Value>) -> Option<String> {
    let part_type = part.get("type").and_then(Value::as_str);
    if let Some(kind) = part_type
        && !matches!(kind, "text" | "output_text" | "input_text")
    {
        return None;
    }

    part.get("text")
        .and_then(Value::as_str)
        .or_else(|| part.get("content").and_then(Value::as_str))
        .map(ToString::to_string)
}

fn deserialize_optional_text_content<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(value.as_ref().and_then(extract_text_from_content_value))
}

#[derive(Serialize, Debug, Clone)]
#[non_exhaustive]
#[serde(untagged)]
pub enum Choice {
    NonChat(NonChatChoice),
    NonStreaming(NonStreamingChoice),
    Streaming(StreamingChoice),
}

/// Picks the variant from the choice's shape (`message`, `delta` or `text`) instead of trying
/// each in turn, so a bad field reports its own error rather than "did not match any variant".
impl<'de> Deserialize<'de> for Choice {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;

        let value = Value::deserialize(deserializer)?;
        let Value::Object(fields) = &value else {
            return Err(D::Error::custom("a choice must be a JSON object"));
        };
        if fields.contains_key("message") {
            serde_json::from_value(value)
                .map(Choice::NonStreaming)
                .map_err(|error| D::Error::custom(format!("invalid chat choice: {error}")))
        } else if fields.contains_key("delta") {
            serde_json::from_value(value)
                .map(Choice::Streaming)
                .map_err(|error| D::Error::custom(format!("invalid streaming choice: {error}")))
        } else if fields.contains_key("text") {
            serde_json::from_value(value)
                .map(Choice::NonChat)
                .map_err(|error| D::Error::custom(format!("invalid text choice: {error}")))
        } else {
            Err(D::Error::custom(
                "a choice needs a `message`, `delta` or `text` field",
            ))
        }
    }
}

impl Choice {
    /// The response message for a non-streaming chat choice.
    ///
    /// Streaming deltas and legacy text completions return `None`.
    /// Use [`crate::api::chat::Message::try_from`] to append this message to a
    /// conversation while retaining reasoning and other modeled metadata.
    pub fn message(&self) -> Option<&Message> {
        match self {
            Self::NonStreaming(choice) => Some(&choice.message),
            _ => None,
        }
    }

    pub fn content(&self) -> Option<&str> {
        match self {
            Choice::NonChat(choice) => Some(choice.text.as_str()),
            Choice::NonStreaming(choice) => choice.message.content.as_deref(),
            Choice::Streaming(choice) => choice.delta.content.as_deref(),
        }
    }

    pub fn role(&self) -> Option<&str> {
        match self {
            Choice::NonChat(_) => None,
            Choice::NonStreaming(choice) => choice.message.role.as_deref(),
            Choice::Streaming(choice) => choice.delta.role.as_deref(),
        }
    }

    /// Returns the complete tool calls for non-streaming responses.
    ///
    /// For streaming responses, this always returns `None` because tool calls
    /// arrive as partial fragments across multiple chunks. Use
    /// [`ToolAwareStream`](crate::types::stream::ToolAwareStream) to
    /// accumulate streaming tool call fragments into complete [`ToolCall`] objects.
    pub fn tool_calls(&self) -> Option<&[ToolCall]> {
        match self {
            Choice::NonChat(_) => None,
            Choice::NonStreaming(choice) => choice.message.tool_calls.as_deref(),
            Choice::Streaming(_) => None,
        }
    }

    /// Returns the partial tool call fragments from a streaming delta.
    ///
    /// This is only populated for streaming responses. Each chunk contains
    /// a fragment of the tool call data that must be accumulated across
    /// the entire stream to form complete tool calls.
    ///
    /// For most use cases, prefer [`ToolAwareStream`](crate::types::stream::ToolAwareStream)
    /// which handles this accumulation automatically.
    pub fn partial_tool_calls(&self) -> Option<&[PartialToolCall]> {
        match self {
            Choice::NonChat(_) => None,
            Choice::NonStreaming(_) => None,
            Choice::Streaming(choice) => choice.delta.tool_calls.as_deref(),
        }
    }

    pub fn finish_reason(&self) -> Option<&FinishReason> {
        match self {
            Choice::NonChat(choice) => choice.finish_reason.as_ref(),
            Choice::NonStreaming(choice) => choice.finish_reason.as_ref(),
            Choice::Streaming(choice) => choice.finish_reason.as_ref(),
        }
    }

    pub fn native_finish_reason(&self) -> Option<&str> {
        match self {
            Choice::NonChat(_) => None,
            Choice::NonStreaming(choice) => choice.native_finish_reason.as_deref(),
            Choice::Streaming(choice) => choice.native_finish_reason.as_deref(),
        }
    }

    pub fn error(&self) -> Option<&ErrorResponse> {
        match self {
            Choice::NonChat(choice) => choice.error.as_ref(),
            Choice::NonStreaming(choice) => choice.error.as_ref(),
            Choice::Streaming(choice) => choice.error.as_ref(),
        }
    }

    pub fn index(&self) -> Option<u32> {
        match self {
            Choice::NonChat(choice) => choice.index,
            Choice::NonStreaming(choice) => choice.index,
            Choice::Streaming(choice) => choice.index,
        }
    }

    pub fn reasoning(&self) -> Option<&str> {
        match self {
            Choice::NonChat(_) => None,
            Choice::NonStreaming(choice) => choice.message.reasoning.as_deref(),
            Choice::Streaming(choice) => choice.delta.reasoning.as_deref(),
        }
    }

    pub fn reasoning_details(&self) -> Option<&[ReasoningDetail]> {
        match self {
            Choice::NonChat(_) => None,
            Choice::NonStreaming(choice) => choice.message.reasoning_details.as_deref(),
            Choice::Streaming(choice) => choice.delta.reasoning_details.as_deref(),
        }
    }

    pub fn logprobs(&self) -> Option<&Value> {
        match self {
            Choice::NonChat(choice) => choice.logprobs.as_ref(),
            Choice::NonStreaming(choice) => choice.logprobs.as_ref(),
            Choice::Streaming(choice) => choice.logprobs.as_ref(),
        }
    }
}

/// Why the model stopped generating.
///
/// OpenRouter's wire schema marks `finish_reason` as allowing unknown values
/// (`x-speakeasy-unknown-values: allow`), so providers may stream values this
/// SDK does not model (e.g. a legacy `"function_call"`). Deserializing such a
/// value into a strict enum would fail the entire SSE frame, dropping its
/// content — so unrecognized values are captured verbatim in
/// [`FinishReason::Other`] instead.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum FinishReason {
    ToolCalls,
    Stop,
    Length,
    ContentFilter,
    Error,
    /// An upstream finish-reason value not yet modeled by this SDK.
    ///
    /// The raw wire string is preserved exactly as received.
    Other(String),
}

impl FinishReason {
    /// The wire-string form of this finish reason, including the raw value of
    /// [`FinishReason::Other`].
    ///
    /// ```rust
    /// use openrouter_rs::types::completion::FinishReason;
    ///
    /// assert_eq!(FinishReason::ToolCalls.as_str(), "tool_calls");
    /// assert_eq!(
    ///     FinishReason::Other("function_call".to_string()).as_str(),
    ///     "function_call"
    /// );
    /// ```
    pub fn as_str(&self) -> &str {
        match self {
            FinishReason::ToolCalls => "tool_calls",
            FinishReason::Stop => "stop",
            FinishReason::Length => "length",
            FinishReason::ContentFilter => "content_filter",
            FinishReason::Error => "error",
            FinishReason::Other(value) => value,
        }
    }
}

impl Serialize for FinishReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for FinishReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = FinishReason;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a finish reason string")
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(match value {
                    "tool_calls" => FinishReason::ToolCalls,
                    "stop" => FinishReason::Stop,
                    "length" => FinishReason::Length,
                    "content_filter" => FinishReason::ContentFilter,
                    "error" => FinishReason::Error,
                    other => FinishReason::Other(other.to_string()),
                })
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct NonChatChoice {
    pub finish_reason: Option<FinishReason>,
    pub text: String,
    pub error: Option<ErrorResponse>,
    pub index: Option<u32>,
    pub logprobs: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct NonStreamingChoice {
    pub finish_reason: Option<FinishReason>,
    pub native_finish_reason: Option<String>,
    pub message: Message,
    pub error: Option<ErrorResponse>,
    pub index: Option<u32>,
    pub logprobs: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct StreamingChoice {
    pub finish_reason: Option<FinishReason>,
    pub native_finish_reason: Option<String>,
    pub delta: Delta,
    pub error: Option<ErrorResponse>,
    pub index: Option<u32>,
    pub logprobs: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Message {
    #[serde(default, deserialize_with = "deserialize_optional_text_content")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// Reasoning text in the field some OpenAI-compatible upstreams use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_content: Option<String>,
    /// Reasoning text in the field some OpenAI-compatible upstreams use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_details: Option<Vec<ReasoningDetail>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Value>,
    pub refusal: Option<String>,
    #[serde(default)]
    pub annotations: Option<Vec<Value>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Delta {
    #[serde(default, deserialize_with = "deserialize_optional_text_content")]
    pub content: Option<String>,
    pub role: Option<String>,
    /// Partial tool call fragments received during streaming.
    ///
    /// Each chunk contains only a fragment of the full tool call data.
    /// Use [`ToolAwareStream`](crate::types::stream::ToolAwareStream)
    /// to accumulate these into complete [`ToolCall`] objects.
    pub tool_calls: Option<Vec<PartialToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// Reasoning text in the field some OpenAI-compatible upstreams use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_content: Option<String>,
    /// Reasoning text in the field some OpenAI-compatible upstreams use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_details: Option<Vec<ReasoningDetail>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Value>,
    pub refusal: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ObjectType {
    #[serde(rename = "chat.completion")]
    ChatCompletion,
    #[serde(rename = "chat.completion.chunk")]
    ChatCompletionChunk,
    /// An object type this SDK does not model yet, preserved as received.
    #[serde(untagged)]
    Other(String),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct CompletionsResponse {
    pub id: String,
    pub choices: Vec<Choice>,
    pub created: u64, // Unix timestamp
    pub model: String,
    #[serde(rename = "object")]
    pub object_type: ObjectType,
    pub provider: Option<String>,
    pub system_fingerprint: Option<String>,
    pub usage: Option<ResponseUsage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub openrouter_metadata: Option<Value>,
    /// Beta alignment-plugin evaluation, when the request enabled it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<Value>,
    /// OpenRouter Armor verdicts for client tool calls, keyed by tool-call id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub safeguard_results: Option<Value>,
}
