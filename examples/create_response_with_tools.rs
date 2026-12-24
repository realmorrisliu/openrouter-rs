//! # Typed Responses Agent Turn
//!
//! Runs a complete tool-calling turn over the Responses API with typed items:
//! define a function tool, execute the calls the model makes, and replay its
//! output items as history for the next request.
//!
//! ## Usage
//!
//! ```bash
//! OPENROUTER_API_KEY=your_key cargo run --example create_response_with_tools
//! ```
//!
//! `OPENROUTER_MODEL` overrides the default model.

use std::{env, error::Error};

use openrouter_rs::{
    OpenRouterClient,
    api::responses::{
        ResponsesFunctionTool, ResponsesInputItem, ResponsesOutputItem, ResponsesRequest,
    },
};
use serde::Deserialize;
use serde_json::json;

const MAX_STEPS: usize = 5;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let api_key = env::var("OPENROUTER_API_KEY").expect("OPENROUTER_API_KEY must be set");
    let model = env::var("OPENROUTER_MODEL").unwrap_or_else(|_| "openai/gpt-5".to_string());
    let client = OpenRouterClient::builder().api_key(api_key).build()?;

    // The API is stateless, so every request carries the whole conversation.
    let mut history = vec![
        ResponsesInputItem::developer("Be concise."),
        ResponsesInputItem::user(
            "What's the weather in Pune and in Oslo? Use the tool, then compare them.",
        ),
    ];

    for _ in 0..MAX_STEPS {
        let request = ResponsesRequest::builder()
            .model(model.as_str())
            .input_items(history.iter().cloned())
            .function_tool(weather_tool()?)
            .include(["reasoning.encrypted_content".to_string()])
            .build()?;
        let response = client.responses().create(&request).await?;

        // A failed or truncated response can hold partial function calls.
        if response.status.as_deref() != Some("completed") {
            return Err(format!("response ended with status {:?}", response.status).into());
        }
        if let Some(usage) = response.typed_usage()? {
            println!(
                "[usage] {} input tokens, {} output tokens",
                usage.input_tokens.unwrap_or_default(),
                usage.output_tokens.unwrap_or_default()
            );
        }

        let mut tool_results = Vec::new();
        for item in response.output_items() {
            match &item {
                ResponsesOutputItem::Message(message) => println!("{}", message.text()),
                ResponsesOutputItem::FunctionCall(call) => {
                    let result = run_tool(&call.name, &call.arguments);
                    println!("[tool] {}({}) -> {result}", call.name, call.arguments);
                    tool_results.push(ResponsesInputItem::function_call_output(
                        &call.call_id,
                        result,
                    ));
                }
                // Reasoning and unmodeled items need no handling, only replaying.
                _ => {}
            }
            // Replaying every item, including reasoning, keeps the model's context intact.
            history.push(item.into());
        }

        if tool_results.is_empty() {
            return Ok(());
        }
        history.extend(tool_results);
    }

    Err(format!("no final answer after {MAX_STEPS} steps").into())
}

fn weather_tool() -> Result<ResponsesFunctionTool, Box<dyn Error>> {
    Ok(ResponsesFunctionTool::builder()
        .name("get_weather")
        .description("Get the current weather for a city")
        .parameters(json!({
            "type": "object",
            "properties": { "city": { "type": "string" } },
            "required": ["city"]
        }))
        .build()?)
}

#[derive(Deserialize)]
struct WeatherArguments {
    city: String,
}

/// Returns fixed demo data. Errors go back to the model as text so it can retry.
fn run_tool(name: &str, arguments: &str) -> String {
    if name != "get_weather" {
        return format!("error: unknown tool `{name}`");
    }
    match serde_json::from_str::<WeatherArguments>(arguments) {
        Ok(WeatherArguments { city }) if city == "Oslo" => "Oslo: 3C, rain".to_string(),
        Ok(WeatherArguments { city }) => format!("{city}: 24C, sunny"),
        Err(error) => format!("error: invalid arguments: {error}"),
    }
}
