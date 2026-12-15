//! # Core Types and Data Structures
//!
//! This module contains all the core types, enums, and data structures used
//! throughout the OpenRouter SDK. These types provide type-safe representations
//! of API requests, responses, and configuration options.
//!
//! ## 📋 Type Categories
//!
//! ### Request/Response Types ([`completion`])
//! - **Chat Completions**: Modern conversational AI request/response structures
//! - **Text Completions**: Legacy prompt-based completion types
//! - **Streaming**: Types for handling real-time response streams
//! - **Reasoning**: Advanced reasoning and chain-of-thought structures
//!
//! ### Provider Information ([`provider`])
//! - **Model Metadata**: Provider-specific model information
//! - **Capabilities**: Model feature and parameter support
//! - **Pricing**: Cost information and token usage
//!
//! ### Response Formatting ([`response_format`])
//! - **JSON Schema**: Structured output formatting
//! - **Content Types**: Different response content formats
//! - **Validation**: Response format validation rules
//!
//! ### Tool Support ([`tool`])
//! - **Tool Definitions**: Function calling definitions and schemas
//! - **Tool Choice**: Control over tool usage behavior
//! - **Function Parameters**: JSON Schema for tool parameters
//!
//! ### Typed Tools ([`typed_tool`])
//! - **TypedTool Trait**: Strongly-typed tool definitions using Rust structs
//! - **Automatic Schema Generation**: JSON Schema generation from Rust types
//! - **Type Safety**: Compile-time validation of tool parameters
//!
//! ## 🎯 Core Enums
//!
//! ### Role
//! Defines the role of a message in a conversation:
//!
//! ```rust
//! use openrouter_rs::types::Role;
//!
//! let system_role = Role::System;    // System instructions
//! let user_role = Role::User;        // User input
//! let assistant_role = Role::Assistant; // AI response
//! let tool_role = Role::Tool;        // Tool/function results
//! let developer_role = Role::Developer; // Developer context
//! ```
//!
//! ### Effort
//! Specifies reasoning effort levels for chain-of-thought models:
//!
//! ```rust
//! use openrouter_rs::types::Effort;
//!
//! let xhigh_effort = Effort::Xhigh;   // Extra high reasoning depth
//! let max_effort = Effort::Max;       // Maximum reasoning depth
//! let high_effort = Effort::High;     // High reasoning depth
//! let medium_effort = Effort::Medium; // Balanced reasoning
//! let low_effort = Effort::Low;       // Quick reasoning
//! let minimal_effort = Effort::Minimal; // Minimal reasoning
//! let no_effort = Effort::None;       // Disable reasoning
//! ```
//!
//! ## 🔧 Configuration Types
//!
//! ### ReasoningConfig
//! Configuration for advanced reasoning capabilities:
//!
//! ```rust
//! use openrouter_rs::types::{ReasoningConfig, Effort};
//!
//! let reasoning = ReasoningConfig::enabled()
//!     .effort(Effort::High)
//!     .max_tokens(1000)
//!     .exclude(false);
//! ```
//!
//! ### ProviderPreferences
//! Specify preferences for model provider selection:
//!
//! ```rust
//! use openrouter_rs::types::{DataCollectionPolicy, ProviderPreferences};
//!
//! let mut prefs = ProviderPreferences::default();
//! prefs.allow_fallbacks = Some(true);
//! prefs.require_parameters = Some(true);
//! prefs.data_collection = Some(DataCollectionPolicy::Deny);
//! ```
//!
//! ## 📊 Model Categories
//!
//! Categories for filtering and organizing models:
//!
//! ```rust
//! use openrouter_rs::types::ModelCategory;
//!
//! // Filter models by use case
//! let programming_models = ModelCategory::Programming;
//! let roleplay_models = ModelCategory::Roleplay;
//! let science_models = ModelCategory::Science;
//! ```
//!
//! ## 🏗️ Builder Patterns
//!
//! Most complex types support the builder pattern for ergonomic construction:
//!
//! ```rust
//! use openrouter_rs::types::{ReasoningConfig, Effort};
//!
//! let config = ReasoningConfig::enabled()
//!     .effort(Effort::High)
//!     .max_tokens(2000)
//!     .exclude(false);
//! ```
//!
//! ## 🔄 Serialization Support
//!
//! All types implement `Serialize` and `Deserialize` for JSON compatibility:
//!
//! ```rust
//! use openrouter_rs::types::Role;
//! use serde_json;
//!
//! let role = Role::Assistant;
//! let json = serde_json::to_string(&role)?;
//! let parsed: Role = serde_json::from_str(&json)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## 🎨 Display Formatting
//!
//! Common enums implement `Display` for human-readable output:
//!
//! ```rust
//! use openrouter_rs::types::{Role, Effort};
//!
//! println!("Role: {}", Role::User);        // "user"
//! println!("Effort: {}", Effort::High);    // "high"
//! ```

pub mod completion;
pub mod pagination;
pub mod provider;
pub mod response_format;
pub mod stream;
pub mod tool;
pub mod typed_tool;

use std::fmt::Display;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub use {
    completion::*, pagination::*, provider::*, response_format::*, stream::*, tool::*,
    typed_tool::*,
};

#[derive(Serialize, Deserialize, Debug)]
#[non_exhaustive]
pub struct ApiResponse<T> {
    pub data: T,
}

/// Opt-in level for OpenRouter's experimental response metadata header.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[serde(rename_all = "lowercase")]
pub enum OpenRouterExperimentalMetadata {
    Disabled,
    Enabled,
}

impl OpenRouterExperimentalMetadata {
    pub(crate) fn as_header_value(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::Enabled => "enabled",
        }
    }
}

/// Message role in a conversation
///
/// Specifies who or what is sending a message in a chat completion.
/// Different roles have different behaviors and restrictions.
///
/// # Examples
///
/// ```rust
/// use openrouter_rs::types::Role;
/// use openrouter_rs::api::chat::Message;
///
/// let system_msg = Message::new(Role::System, "You are a helpful assistant");
/// let user_msg = Message::new(Role::User, "Hello, world!");
/// let assistant_msg = Message::new(Role::Assistant, "Hello! How can I help?");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Role {
    /// System instructions that guide the AI's behavior
    System,
    /// Developer/admin context (provider-specific)
    Developer,
    /// User input or questions
    User,
    /// AI assistant responses
    Assistant,
    /// Results from tool/function calls
    Tool,
    /// A role this SDK does not model yet, preserved as received.
    Other(String),
}

impl Role {
    pub fn as_str(&self) -> &str {
        match self {
            Role::System => "system",
            Role::Developer => "developer",
            Role::User => "user",
            Role::Assistant => "assistant",
            Role::Tool => "tool",
            Role::Other(value) => value.as_str(),
        }
    }
}

impl Serialize for Role {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Role {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "system" => Role::System,
            "developer" => Role::Developer,
            "user" => Role::User,
            "assistant" => Role::Assistant,
            "tool" => Role::Tool,
            _ => Role::Other(value),
        })
    }
}

impl Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Reasoning effort level for chain-of-thought models
///
/// Controls how much computational effort the model should put into
/// reasoning through problems. Higher effort levels typically produce
/// more detailed reasoning but take longer and cost more.
///
/// # Examples
///
/// ```rust
/// use openrouter_rs::types::Effort;
/// use openrouter_rs::api::chat::{ChatCompletionRequest, Message};
/// use openrouter_rs::types::Role;
///
/// let request = ChatCompletionRequest::builder()
///     .model("deepseek/deepseek-r1")
///     .messages(vec![Message::new(Role::User, "Solve 2x + 5 = 13")])
///     .reasoning_effort(Effort::High)
///     .build()?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Effort {
    /// Extra high reasoning depth and thoroughness
    Xhigh,
    /// Maximum reasoning depth and thoroughness
    Max,
    /// High reasoning depth and thoroughness
    High,
    /// Balanced reasoning effort
    Medium,
    /// Quick, lightweight reasoning
    Low,
    /// Minimal reasoning effort
    Minimal,
    /// Disable reasoning effort
    None,
    /// Provider-defined reasoning effort not yet known by this SDK.
    Other(String),
}

impl Effort {
    pub fn as_str(&self) -> &str {
        match self {
            Effort::Xhigh => "xhigh",
            Effort::Max => "max",
            Effort::High => "high",
            Effort::Medium => "medium",
            Effort::Low => "low",
            Effort::Minimal => "minimal",
            Effort::None => "none",
            Effort::Other(value) => value.as_str(),
        }
    }
}

impl Serialize for Effort {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Effort {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "xhigh" => Effort::Xhigh,
            "max" => Effort::Max,
            "high" => Effort::High,
            "medium" => Effort::Medium,
            "low" => Effort::Low,
            "minimal" => Effort::Minimal,
            "none" => Effort::None,
            _ => Effort::Other(value),
        })
    }
}

impl Display for Effort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[non_exhaustive]
pub struct ReasoningConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experimental: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl ReasoningConfig {
    /// Create a new ReasoningConfig that enables reasoning with provider defaults.
    pub fn enabled() -> Self {
        Self {
            enabled: Some(true),
            ..Self::default()
        }
    }

    /// Create a ReasoningConfig with specific effort level
    pub fn with_effort(effort: Effort) -> Self {
        Self {
            effort: Some(effort),
            ..Self::default()
        }
    }

    /// Create a ReasoningConfig with max tokens limit
    pub fn with_max_tokens(max_tokens: u32) -> Self {
        Self {
            max_tokens: Some(max_tokens),
            ..Self::default()
        }
    }

    /// Create a ReasoningConfig that excludes reasoning from response
    pub fn excluded() -> Self {
        Self {
            exclude: Some(true),
            ..Self::default()
        }
    }

    /// Set effort level
    pub fn effort(mut self, effort: Effort) -> Self {
        self.effort = Some(effort);
        self
    }

    /// Set max tokens
    pub fn max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = Some(max_tokens);
        self
    }

    /// Set exclude flag
    pub fn exclude(mut self, exclude: bool) -> Self {
        self.exclude = Some(exclude);
        self
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
#[serde(rename_all = "lowercase")]
pub enum ModelCategory {
    Roleplay,
    Programming,
    Marketing,
    #[serde(rename = "marketing/seo")]
    MarketingSeo,
    Technology,
    Science,
    Translation,
    Legal,
    Finance,
    Health,
    Trivia,
    Academia,
}

impl Display for ModelCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelCategory::Roleplay => write!(f, "roleplay"),
            ModelCategory::Programming => write!(f, "programming"),
            ModelCategory::Marketing => write!(f, "marketing"),
            ModelCategory::MarketingSeo => write!(f, "marketing/seo"),
            ModelCategory::Technology => write!(f, "technology"),
            ModelCategory::Science => write!(f, "science"),
            ModelCategory::Translation => write!(f, "translation"),
            ModelCategory::Legal => write!(f, "legal"),
            ModelCategory::Finance => write!(f, "finance"),
            ModelCategory::Health => write!(f, "health"),
            ModelCategory::Trivia => write!(f, "trivia"),
            ModelCategory::Academia => write!(f, "academia"),
        }
    }
}

impl ModelCategory {
    pub fn all() -> Vec<ModelCategory> {
        vec![
            ModelCategory::Roleplay,
            ModelCategory::Programming,
            ModelCategory::Marketing,
            ModelCategory::MarketingSeo,
            ModelCategory::Technology,
            ModelCategory::Science,
            ModelCategory::Translation,
            ModelCategory::Legal,
            ModelCategory::Finance,
            ModelCategory::Health,
            ModelCategory::Trivia,
            ModelCategory::Academia,
        ]
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
#[serde(rename_all = "snake_case")]
pub enum SupportedParameters {
    StrictToolSchemas,
    Tools,
    Temperature,
    TopP,
    TopK,
    MinP,
    TopA,
    FrequencyPenalty,
    PresencePenalty,
    RepetitionPenalty,
    MaxTokens,
    LogitBias,
    Logprobs,
    TopLogprobs,
    Seed,
    ResponseFormat,
    StructuredOutputs,
    Stop,
    IncludeReasoning,
    Reasoning,
    WebSearchOptions,
}

impl Display for SupportedParameters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SupportedParameters::Tools => write!(f, "tools"),
            SupportedParameters::StrictToolSchemas => write!(f, "strict_tool_schemas"),
            SupportedParameters::Temperature => write!(f, "temperature"),
            SupportedParameters::TopP => write!(f, "top_p"),
            SupportedParameters::TopK => write!(f, "top_k"),
            SupportedParameters::MinP => write!(f, "min_p"),
            SupportedParameters::TopA => write!(f, "top_a"),
            SupportedParameters::FrequencyPenalty => write!(f, "frequency_penalty"),
            SupportedParameters::PresencePenalty => write!(f, "presence_penalty"),
            SupportedParameters::RepetitionPenalty => write!(f, "repetition_penalty"),
            SupportedParameters::MaxTokens => write!(f, "max_tokens"),
            SupportedParameters::LogitBias => write!(f, "logit_bias"),
            SupportedParameters::Logprobs => write!(f, "logprobs"),
            SupportedParameters::TopLogprobs => write!(f, "top_logprobs"),
            SupportedParameters::Seed => write!(f, "seed"),
            SupportedParameters::ResponseFormat => write!(f, "response_format"),
            SupportedParameters::StructuredOutputs => write!(f, "structured_outputs"),
            SupportedParameters::Stop => write!(f, "stop"),
            SupportedParameters::IncludeReasoning => write!(f, "include_reasoning"),
            SupportedParameters::Reasoning => write!(f, "reasoning"),
            SupportedParameters::WebSearchOptions => write!(f, "web_search_options"),
        }
    }
}

impl SupportedParameters {
    pub fn all() -> Vec<SupportedParameters> {
        vec![
            SupportedParameters::Tools,
            SupportedParameters::StrictToolSchemas,
            SupportedParameters::Temperature,
            SupportedParameters::TopP,
            SupportedParameters::TopK,
            SupportedParameters::MinP,
            SupportedParameters::TopA,
            SupportedParameters::FrequencyPenalty,
            SupportedParameters::PresencePenalty,
            SupportedParameters::RepetitionPenalty,
            SupportedParameters::MaxTokens,
            SupportedParameters::LogitBias,
            SupportedParameters::Logprobs,
            SupportedParameters::TopLogprobs,
            SupportedParameters::Seed,
            SupportedParameters::ResponseFormat,
            SupportedParameters::StructuredOutputs,
            SupportedParameters::Stop,
            SupportedParameters::IncludeReasoning,
            SupportedParameters::Reasoning,
            SupportedParameters::WebSearchOptions,
        ]
    }
}
