use openrouter_rs::{OpenRouterClient, api::rerank::RerankRequest, types::PaginationOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|arg| arg == "--list-models") {
        let client = OpenRouterClient::builder().build()?;
        for model in client
            .rerank()
            .list_models(Some(PaginationOptions::with_limit(10)))
            .await?
        {
            println!("{}: {}", model.id, model.name);
        }
        return Ok(());
    }

    let api_key = std::env::var("OPENROUTER_API_KEY").expect("OPENROUTER_API_KEY must be set");
    let client = OpenRouterClient::builder().api_key(api_key).build()?;

    let request = RerankRequest::builder()
        .model("cohere/rerank-v3.5")
        .query("Which city is the capital of France?")
        .documents(vec![
            "Berlin is the capital of Germany.".to_string(),
            "Paris is the capital of France.".to_string(),
            "Tokyo is the capital of Japan.".to_string(),
        ])
        .top_n(2)
        .build()?;

    let response = client.rerank().create(&request).await?;
    for result in response.results {
        println!(
            "index={} score={} text={} image={}",
            result.index,
            result.relevance_score,
            result.document.text.as_deref().unwrap_or("-"),
            result.document.image.as_deref().unwrap_or("-")
        );
    }

    Ok(())
}
