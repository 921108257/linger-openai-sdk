use linger_openai_sdk::{Client, CreateResponseRequest};

fn main() {
    println!("Run this example from an async runtime and call `run()` with OPENAI_API_KEY set.");
}

/// EN: Creates a simple Responses API request.
/// 中文：创建一个简单的 Responses API 请求。
#[allow(dead_code)]
async fn run() -> Result<(), linger_openai_sdk::LingerError> {
    let api_key = std::env::var("OPENAI_API_KEY").map_err(|_| {
        linger_openai_sdk::LingerError::invalid_config("OPENAI_API_KEY is required")
    })?;
    let client = Client::new(api_key)?;
    let response = client
        .responses()
        .create(
            CreateResponseRequest::builder()
                .model("gpt-5.1")
                .input("Say hello")
                .build()?,
        )
        .await?;

    println!("{}", response.output_text());
    Ok(())
}
