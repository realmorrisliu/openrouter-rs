//! # Streaming Responses Agent Turn
//!
//! Streams a complete agent turn over the Responses API: text is printed as it
//! arrives, function calls are executed, and the streamed output items are
//! replayed as history for the next request.
//!
//! ## Usage
//!
//! ```bash
//! OPENROUTER_API_KEY=your_key cargo run --example stream_response_with_tools
//! ```
//!
//! `OPENROUTER_MODEL` overrides the default model.

use std::{
    env,
    error::Error,
    io::{self, Write},
};

use futures_util::StreamExt;
use openrouter_rs::{
    OpenRouterClient,
    api::responses::{
        ResponsesFunctionTool, ResponsesInputItem, ResponsesOutputItem, ResponsesRequest,
        ResponsesTypedStreamEvent,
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
    let mut history = vec![ResponsesInputItem::user(
        "What's the weather in Pune and in Oslo? Use the tool, then compare them.",
    )];

    for _ in 0..MAX_STEPS {
        let request = ResponsesRequest::builder()
            .model(model.as_str())
            .input_items(history.iter().cloned())
            .function_tool(weather_tool()?)
            .include(["reasoning.encrypted_content".to_string()])
            .build()?;

        let mut tool_results = Vec::new();
        for item in stream_output(&client, &request).await? {
            if let ResponsesOutputItem::FunctionCall(call) = &item {
                let result = run_tool(&call.name, &call.arguments);
                println!("[tool] {}({}) -> {result}", call.name, call.arguments);
                tool_results.push(ResponsesInputItem::function_call_output(
                    &call.call_id,
                    result,
                ));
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

/// Prints text as it arrives and returns the finished output items.
///
/// Items are only returned once the response completes, so a truncated or failed
/// stream never leads to a tool being executed.
async fn stream_output(
    client: &OpenRouterClient,
    request: &ResponsesRequest,
) -> Result<Vec<ResponsesOutputItem>, Box<dyn Error>> {
    let mut stream = client.responses().stream(request).await?;
    let mut done = Vec::new();

    while let Some(event) = stream.next().await {
        match event?.into_typed() {
            ResponsesTypedStreamEvent::OutputTextDelta(text)
            | ResponsesTypedStreamEvent::RefusalDelta(text) => {
                print!("{}", text.delta);
                io::stdout().flush()?;
            }
            ResponsesTypedStreamEvent::OutputItemDone(event) => {
                if matches!(event.item, ResponsesOutputItem::Message(_)) {
                    println!();
                }
                done.push(event);
            }
            ResponsesTypedStreamEvent::Completed(_) => {
                done.sort_by_key(|event| event.output_index);
                return Ok(done.into_iter().map(|event| event.item).collect());
            }
            ResponsesTypedStreamEvent::Incomplete(event) => {
                let reason = event.response.incomplete_reason().unwrap_or("unknown");
                return Err(format!("response incomplete: {reason}").into());
            }
            ResponsesTypedStreamEvent::Failed(event) => {
                return Err(match event.response.typed_error() {
                    Some(error) => error.into(),
                    None => "response failed without an error".into(),
                });
            }
            ResponsesTypedStreamEvent::Error(error) => return Err(error.into()),
            _ => {}
        }
    }

    Err("stream ended before the response completed".into())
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
