use anyhow::{Context, Result};

// Import required modules from the LLM library for Google Gemini integration
use llm::{
    builder::{LLMBackend, LLMBuilder}, // Builder pattern components
    chat::ChatMessage,                 // Chat-related structures
};

/// Call Google Gemini LLM with a prompt
///
/// This function provides a reusable interface for calling the Gemini LLM.
/// It handles:
/// - Secrets management (works in both local and Lambda environments)
/// - API key retrieval from secrets or environment variables
/// - Model configuration
/// - Error handling
///
/// # Arguments
/// * `prompt` - The text prompt to send to the LLM
///
/// # Returns
/// * `Result<String>` - The LLM's response text or an error
///
/// # Example
/// ```rust,no_run
/// use your_project::utils::call_llm;
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
///     let response = call_llm("What is the meaning of life?").await?;
///     println!("LLM says: {}", response);
///     Ok(())
/// }
/// ```
///
/// Learn more about calling LLMs: https://the-pocket.github.io/PocketFlow/utility_function/llm.html
#[allow(dead_code)]
pub async fn call_llm(prompt: &str) -> Result<String> {
    // Get secrets from secrets management system (handles both local env vars and Lambda Secrets Manager)
    let secrets = crate::get_secrets()
        .await
        .context("Failed to retrieve application secrets")?;

    // Get Google API key from secrets
    let api_key = secrets
        .get_gemini_api_key()
        .ok_or_else(|| {
            anyhow::anyhow!("GEMINI_API_KEY not found in secrets or environment variables")
        })?;

    // Get Gemini model from secrets (with fallback to default)
    let model = secrets.get_gemini_model();

    // Initialize and configure the LLM client
    let llm = LLMBuilder::new()
        .backend(LLMBackend::Google) // Use Google as the LLM provider
        .api_key(api_key) // Set the API key
        .model(&model) // Use specified Gemini model
        .max_tokens(8192) // Limit response length
        .temperature(0.1) // Control response randomness (0.0-1.0) - low for consistency
        // CUSTOMIZE: Modify system prompt for your use case
        .system("You are a helpful AI assistant. Always provide clear, accurate, and concise responses.")
        .build()
        .context("Failed to build LLM client for Google Gemini")?;

    // Prepare conversation with user message
    let messages = vec![ChatMessage::user().content(prompt).build()];

    // Send chat request and handle the response
    match llm.chat(&messages).await {
        Ok(response) => Ok(response.to_string()),
        Err(e) => Err(anyhow::anyhow!("LLM chat error: {}", e)),
    }
}

/// Call LLM with JSON response parsing
///
/// This is an example of extending the base `call_llm` function for structured outputs.
/// CUSTOMIZE: Modify this function to parse your specific JSON response format.
///
/// # Arguments
/// * `prompt` - The text prompt to send to the LLM
///
/// # Returns
/// * `Result<(f64, String)>` - A tuple of (score, summary) or an error
///
/// # Example
/// ```rust,no_run
/// use your_project::utils::call_llm_with_json;
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
///     let prompt = "Rate this text from 1-10 and provide a summary...";
///     let (score, summary) = call_llm_with_json(prompt).await?;
///     println!("Score: {}, Summary: {}", score, summary);
///     Ok(())
/// }
/// ```
#[allow(dead_code)]
pub async fn call_llm_with_json(prompt: &str) -> Result<(f64, String)> {
    let response = call_llm(prompt).await?;

    // CUSTOMIZE: Parse your specific JSON format here
    // This is a simple example - adjust for your needs
    let json: serde_json::Value = serde_json::from_str(&response)
        .context("Failed to parse LLM response as JSON")?;

    let score = json
        .get("score")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| anyhow::anyhow!("Missing 'score' field in LLM response"))?;

    let summary = json
        .get("summary")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("Missing 'summary' field in LLM response"))?
        .to_string();

    Ok((score, summary))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_call_llm_compiles() {
        // This test verifies the function compiles correctly
        // Actual testing would require a valid API key
        assert!(true);
    }

    #[tokio::test]
    async fn test_call_llm_with_json_compiles() {
        // This test verifies the function compiles correctly
        assert!(true);
    }
}

// Example usage (can be run with `cargo test --test call_llm_example --ignored`)
#[cfg(test)]
mod examples {
    use super::*;

    #[tokio::test]
    #[ignore] // Ignored by default - run with --ignored flag when you have a valid API key
    async fn example_basic_llm_call() -> Result<()> {
        let prompt = "What is the meaning of life?";
        match call_llm(prompt).await {
            Ok(response) => {
                println!("LLM Response: {}", response);
                Ok(())
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                Err(e)
            }
        }
    }

    #[tokio::test]
    #[ignore] // Ignored by default - run with --ignored flag when you have a valid API key
    async fn example_json_parsing() -> Result<()> {
        let prompt = r#"
Please analyze this text and respond with JSON in this format:
{
  "score": 8.5,
  "summary": "Your summary here"
}

Text to analyze: "Rust is a systems programming language focused on safety and performance."
"#;

        match call_llm_with_json(prompt).await {
            Ok((score, summary)) => {
                println!("Score: {}", score);
                println!("Summary: {}", summary);
                Ok(())
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                Err(e)
            }
        }
    }
}
