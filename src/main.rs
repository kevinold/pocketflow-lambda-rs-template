mod flow;
mod nodes;
mod utils;

use anyhow::{Context as AnyhowContext, Result};
use aws_config::{self};
use aws_sdk_secretsmanager::Client as SecretsClient;
use clap::{Arg, Command};
use dotenv::dotenv;
use lambda_http::{run, service_fn, Body, Error as LambdaError, Request, RequestExt, Response};
use pocketflow_rs::Context;
use serde::{Deserialize, Serialize};
use std::env;
use std::sync::OnceLock;
use tracing::{error, info};

use flow::create_example_flow;

/// Application secrets structure matching AWS Secrets Manager JSON
///
/// This includes common secrets for LLM and database applications.
/// CUSTOMIZE: Add additional application-specific secrets as needed
#[derive(Debug, Clone, Deserialize, Serialize)]
struct AppSecrets {
    // Database configuration
    #[serde(rename = "DATABASE_URL")]
    pub database_url: Option<String>,

    // LLM configuration (Google Gemini)
    #[serde(rename = "GEMINI_API_KEY")]
    pub gemini_api_key: Option<String>,

    #[serde(rename = "GEMINI_MODEL")]
    pub gemini_model: Option<String>,

    // Application-specific parameters
    #[serde(
        rename = "APPROVAL_SCORE_THRESHOLD",
        deserialize_with = "serde_aux::prelude::deserialize_option_number_from_string"
    )]
    pub approval_score_threshold: Option<f64>,

    // CUSTOMIZE: Add your additional secrets here
    // #[serde(rename = "OTHER_API_KEY")]
    // pub other_api_key: Option<String>,
}

impl AppSecrets {
    /// Get database URL with fallback to environment variable
    #[allow(dead_code)]
    pub fn get_database_url(&self) -> Option<String> {
        self.database_url
            .clone()
            .or_else(|| env::var("DATABASE_URL").ok())
    }

    /// Get Gemini API key with fallback to environment variables
    /// Supports both GEMINI_API_KEY and GOOGLE_API_KEY
    #[allow(dead_code)]
    pub fn get_gemini_api_key(&self) -> Option<String> {
        self.gemini_api_key
            .clone()
            .or_else(|| env::var("GEMINI_API_KEY").ok())
            .or_else(|| env::var("GOOGLE_API_KEY").ok())
    }

    /// Get Gemini model with fallback to environment variable or default
    /// Default: gemini-2.0-flash-exp (latest as of 2025)
    #[allow(dead_code)]
    pub fn get_gemini_model(&self) -> String {
        self.gemini_model
            .clone()
            .or_else(|| env::var("GEMINI_MODEL").ok())
            .unwrap_or_else(|| "gemini-2.0-flash-exp".to_string())
    }

    /// Get approval score threshold with fallback to environment variable
    /// This is an example parameter - customize for your needs
    #[allow(dead_code)]
    pub fn get_approval_score_threshold(&self) -> Option<f64> {
        self.approval_score_threshold
            .or_else(|| env::var("APPROVAL_SCORE_THRESHOLD").ok()?.parse().ok())
    }

    // CUSTOMIZE: Add getter methods for your additional secrets
    // Example:
    // pub fn get_other_api_key(&self) -> Option<String> {
    //     self.other_api_key
    //         .clone()
    //         .or_else(|| env::var("OTHER_API_KEY").ok())
    // }
}

/// Global cache for secrets to avoid repeated API calls
static CACHED_SECRETS: OnceLock<AppSecrets> = OnceLock::new();

/// Get application secrets from AWS Secrets Manager or environment variables
///
/// If running locally (not in Lambda), returns environment variables as fallback.
/// If running in Lambda, fetches secrets from AWS Secrets Manager and caches them.
async fn get_secrets() -> Result<&'static AppSecrets> {
    // Return cached secrets if already loaded
    if let Some(secrets) = CACHED_SECRETS.get() {
        return Ok(secrets);
    }

    // Check if running locally (not in Lambda environment)
    if env::var("AWS_LAMBDA_RUNTIME_API").is_err() {
        info!("🏠 Running locally - using environment variables for secrets");

        // Initialize with environment variables
        let secrets = AppSecrets {
            database_url: env::var("DATABASE_URL").ok(),
            gemini_api_key: env::var("GEMINI_API_KEY")
                .or_else(|_| env::var("GOOGLE_API_KEY"))
                .ok(),
            gemini_model: env::var("GEMINI_MODEL").ok(),
            approval_score_threshold: env::var("APPROVAL_SCORE_THRESHOLD")
                .ok()
                .and_then(|s| s.parse().ok()),
            // CUSTOMIZE: Add your additional secrets here
        };

        return Ok(CACHED_SECRETS.get_or_init(|| secrets));
    }

    info!("☁️  Running in Lambda - fetching secrets from AWS Secrets Manager");

    // Running in Lambda, get secrets from AWS Secrets Manager
    let secret_name = env::var("APP_CONFIG_SECRET_NAME")
        .context("APP_CONFIG_SECRET_NAME environment variable not set")?;

    info!("🔐 Fetching secrets from: {}", secret_name);

    // Initialize AWS SDK
    let config = aws_config::from_env().load().await;
    let client = SecretsClient::new(&config);

    // Get secret from AWS Secrets Manager
    let response = client
        .get_secret_value()
        .secret_id(&secret_name)
        .send()
        .await
        .context("Failed to get secret from AWS Secrets Manager")?;

    let secret_string = response
        .secret_string()
        .context("Secret string not found in AWS Secrets Manager response")?;

    info!("🔐 Secret retrieved successfully, parsing JSON configuration...");

    // Parse the JSON secret
    let secrets: AppSecrets = serde_json::from_str(secret_string)
        .context("Failed to parse secrets JSON from AWS Secrets Manager")?;

    info!("✅ Successfully loaded secrets from AWS Secrets Manager");

    Ok(CACHED_SECRETS.get_or_init(|| secrets))
}

/// Lambda event structure
/// CUSTOMIZE: Modify this structure to match your Lambda event payload
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct LambdaEvent {
    pub event_type: String,
    // Add your event fields here
}

/// Lambda response structure
/// CUSTOMIZE: Modify this structure to match your Lambda response format
#[derive(Deserialize, Serialize, Debug)]
pub struct LambdaResponse {
    pub success: bool,
    pub message: String,
    // Add your response fields here
}

/// Command line interface
/// CUSTOMIZE: Add your CLI arguments here
fn build_cli() -> Command {
    Command::new("your-project-name")  // REPLACE: Your project name
        .about("Your project description")  // REPLACE: Your description
        .version("1.0.0")
        .arg(
            Arg::new("verbose")
                .long("verbose")
                .short('v')
                .help("Enable verbose logging")
                .action(clap::ArgAction::SetTrue),
        )
    // Add your CLI arguments here
}

/// Validate environment variables and configuration
/// CUSTOMIZE: Add validation for your required environment variables/secrets
async fn validate_environment() -> Result<()> {
    // Get secrets (will handle both local and Lambda environments)
    let _secrets = get_secrets().await?;

    // Validate common secrets (uncomment if needed for your application)
    // if secrets.get_database_url().is_none() {
    //     warn!("No DATABASE_URL found in secrets or environment variables");
    // }

    // if secrets.get_gemini_api_key().is_none() {
    //     error!("❌ No GEMINI_API_KEY found in secrets or environment variables");
    //     return Err(anyhow::anyhow!("Missing required GEMINI_API_KEY"));
    // }

    // CUSTOMIZE: Add validation for your additional required secrets
    // if secrets.get_other_api_key().is_none() {
    //     error!("❌ No OTHER_API_KEY found");
    //     return Err(anyhow::anyhow!("Missing required OTHER_API_KEY"));
    // }

    info!("✅ Environment validation passed");
    Ok(())
}

/// Lambda handler function
/// CUSTOMIZE: Implement your Lambda handler logic here
async fn lambda_handler(event: Request) -> Result<Response<Body>, LambdaError> {
    // Initialize tracing for Lambda
    let _ = tracing_subscriber::fmt()
        .with_env_filter("your_project_name=info,pocketflow_rs=info")  // REPLACE: Your crate name
        .try_init();

    info!("🚀 Lambda function started");

    let _start_time = std::time::Instant::now();

    // Parse the event
    // CUSTOMIZE: Parse your specific event structure
    let _lambda_event: LambdaEvent = match event.query_string_parameters().first("event_type") {
        Some(event_type) => {
            info!("📞 Direct invocation with event_type: {}", event_type);
            LambdaEvent {
                event_type: event_type.to_string(),
            }
        }
        None => {
            let body = event.body();
            let event_str = std::str::from_utf8(body).unwrap_or("{}");
            serde_json::from_str::<LambdaEvent>(event_str).unwrap_or_else(|_| {
                info!("🕐 Default event");
                LambdaEvent {
                    event_type: "default".to_string(),
                }
            })
        }
    };

    // Validate environment
    if let Err(e) = validate_environment().await {
        error!("❌ Environment validation failed: {}", e);
        let response = LambdaResponse {
            success: false,
            message: format!("Environment validation failed: {}", e),
        };
        return Ok(Response::builder()
            .status(400)
            .header("content-type", "application/json")
            .body(serde_json::to_string(&response)?.into())?);
    }

    // CUSTOMIZE: Create your workflow context
    let context = Context::new();

    // CUSTOMIZE: Create and run your workflow
    info!("🔄 Starting workflow execution...");
    let workflow = create_example_flow();

    match workflow.run(context.clone()).await {
        Ok(_) => {
            info!("✅ Workflow completed successfully");

            let response = LambdaResponse {
                success: true,
                message: "Workflow completed successfully".to_string(),
            };

            Ok(Response::builder()
                .status(200)
                .header("content-type", "application/json")
                .body(serde_json::to_string(&response)?.into())?)
        }
        Err(e) => {
            error!("❌ Workflow failed: {}", e);
            let response = LambdaResponse {
                success: false,
                message: format!("Workflow failed: {}", e),
            };
            Ok(Response::builder()
                .status(500)
                .header("content-type", "application/json")
                .body(serde_json::to_string(&response)?.into())?)
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables from .env file
    dotenv().ok();

    // Check if running in Lambda environment
    if env::var("AWS_LAMBDA_RUNTIME_API").is_ok() {
        info!("🚀 Running in AWS Lambda environment");

        // Run the Lambda handler
        run(service_fn(lambda_handler)).await.map_err(|e| {
            error!("❌ Lambda runtime error: {}", e);
            anyhow::anyhow!("Lambda runtime error: {}", e)
        })?;

        return Ok(());
    }

    // Parse command line arguments for CLI mode
    let matches = build_cli().get_matches();

    // Initialize tracing with appropriate level
    let log_level = if matches.get_flag("verbose") {
        "debug"
    } else {
        "info"
    };

    tracing_subscriber::fmt()
        .with_env_filter(format!(
            "your_project_name={},pocketflow_rs=info",  // REPLACE: Your crate name
            log_level
        ))
        .init();

    info!("🚀 Starting Your Project Name (CLI Mode)");  // REPLACE: Your project name

    // Validate environment
    validate_environment().await?;

    // CUSTOMIZE: Implement your CLI logic here
    info!("⚙️  CLI mode - implement your logic here");

    // Create and run workflow
    let context = Context::new();
    let workflow = create_example_flow();

    info!("🔄 Starting workflow execution...");

    match workflow.run(context).await {
        Ok(_) => {
            info!("✅ Workflow completed successfully");
        }
        Err(e) => {
            error!("❌ Workflow failed: {}", e);
            return Err(e);
        }
    }

    info!("🎉 Your Project Name completed");  // REPLACE: Your project name
    Ok(())
}
