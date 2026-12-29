use openrouter_rs::OpenRouterClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("OPENROUTER_API_KEY").expect("OPENROUTER_API_KEY must be set");
    let client = OpenRouterClient::builder().api_key(api_key).build()?;

    let endpoints = client
        .models()
        .list_endpoints("deepseek", "deepseek-chat:free")
        .await?;
    for endpoint in &endpoints.endpoints {
        println!(
            "{} (passthrough={:?}, pricing_overrides={:?})",
            endpoint.provider_name,
            endpoint.allowed_passthrough_parameters,
            endpoint.pricing.overrides.as_ref().map(|overrides| {
                overrides
                    .iter()
                    .map(|o| o.min_unit_index)
                    .collect::<Vec<_>>()
            }),
        );
    }

    Ok(())
}
