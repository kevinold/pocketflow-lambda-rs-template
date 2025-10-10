# Quick Start Guide

Get started with the PocketFlow Lambda Rust Template in 5 minutes!

## Step 1: Clone and Customize (2 min)

```bash
# Copy the template to your project
cp -r pocketflow-lambda-rs-template my-new-project
cd my-new-project

# Find and replace "your-project-name" with your actual project name
# You need to update these files:
# - Cargo.toml (package.name)
# - Justfile (crate_name)
# - template.yaml (multiple places)
# - samconfig.toml.example (copy to samconfig.toml and update)
# - src/main.rs (logging config)
```

### Quick Replace Command
```bash
# On macOS/Linux
find . -type f -not -path "*/\.*" -exec sed -i '' 's/your-project-name/my-actual-project/g' {} +

# On Linux (without '')
find . -type f -not -path "*/\.*" -exec sed -i 's/your-project-name/my-actual-project/g' {} +
```

## Step 2: Set Up Environment (1 min)

```bash
# Copy and edit environment file
cp .env.example .env

# Edit .env with your configuration
# At minimum, add any API keys or database URLs you need
```

## Step 3: Test Locally (1 min)

```bash
# Build the project
cargo build

# Run locally
cargo run

# You should see: "🚀 Starting Your Project Name (CLI Mode)"
```

## Step 4: Deploy to AWS (1 min)

```bash
# Configure AWS secrets for dev
# Edit .env.local.dev with your dev secrets
just deploy-secrets dev

# Deploy to AWS
just deploy-dev

# The output will show your Lambda Function URL
```

## Step 5: Test Your Deployment

```bash
# Get the Function URL from the deployment output
# Or retrieve it with:
aws cloudformation describe-stacks \
  --stack-name my-project-name-dev \
  --query 'Stacks[0].Outputs[?OutputKey==`FunctionUrl`].OutputValue' \
  --output text

# Test it
curl "YOUR_FUNCTION_URL?event_type=test"
```

## What Next?

Now you're ready to build your workflow:

1. **Define your workflow** in `src/flow.rs`
2. **Implement nodes** in `src/nodes.rs`
3. **Add utilities** in `src/utils/`
4. **Test locally** with `cargo test`
5. **Deploy** with `just deploy-dev`

## Common Customization Points

### Add a Secret

1. Add to `AppSecrets` struct in `src/main.rs`:
```rust
#[derive(Debug, Clone, Deserialize, Serialize)]
struct AppSecrets {
    #[serde(rename = "MY_API_KEY")]
    pub my_api_key: Option<String>,
}
```

2. Add getter method:
```rust
impl AppSecrets {
    pub fn get_my_api_key(&self) -> Option<String> {
        self.my_api_key.clone()
            .or_else(|| env::var("MY_API_KEY").ok())
    }
}
```

3. Add to `.env.local.dev` and `.env.local.prod`:
```
MY_API_KEY=your_key_here
```

4. Redeploy secrets:
```bash
just deploy-secrets dev
```

### Add a Node

1. In `src/nodes.rs`:
```rust
pub struct MyNewNode;

impl MyNewNode {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Node for MyNewNode {
    type State = ExampleState;

    async fn execute(&self, context: &Context) -> Result<Value> {
        // Your logic here
        Ok(serde_json::json!({"status": "success"}))
    }

    async fn post_process(
        &self,
        context: &mut Context,
        result: &Result<Value>,
    ) -> Result<ProcessResult<ExampleState>> {
        match result {
            Ok(value) => {
                context.set("my_result", value.clone());
                Ok(ProcessResult::new(ExampleState::Success, "Done".to_string()))
            }
            Err(e) => {
                context.set("error", Value::String(e.to_string()));
                Ok(ProcessResult::new(ExampleState::Failure, e.to_string()))
            }
        }
    }
}
```

2. In `src/flow.rs`, add to your flow:
```rust
pub fn create_example_flow() -> Flow<ExampleState> {
    let my_new_node = MyNewNode::new();

    let flow = build_flow!(
        start: ("my_new_node", my_new_node),
        nodes: [],
        edges: []
    );

    flow
}
```

### Add a Utility

1. Create `src/utils/my_api.rs`:
```rust
use anyhow::Result;

pub async fn call_my_api(param: &str) -> Result<String> {
    // Your API call here
    Ok(format!("Response for {}", param))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_call_my_api() {
        let result = call_my_api("test").await;
        assert!(result.is_ok());
    }
}
```

2. In `src/utils/mod.rs`:
```rust
pub mod my_api;
pub use my_api::call_my_api;
```

## Troubleshooting

### Build fails with OpenSSL errors
```bash
export OPENSSL_DIR=/opt/homebrew/opt/openssl@3
cargo build
```

### Can't find just command
```bash
# Install just
cargo install just

# Or on macOS
brew install just
```

### AWS credentials not configured
```bash
aws configure
# Enter your AWS Access Key ID, Secret Access Key, and region
```

### Lambda deployment fails
```bash
# Check AWS credentials
aws sts get-caller-identity

# Verify SAM CLI is installed
sam --version

# Check your samconfig.toml has correct settings
```

## Resources

- Full documentation: [README.md](README.md)
- AI agent instructions: [CLAUDE.md](CLAUDE.md)
- PocketFlow docs: [.cursor/rules/pocketflow/](.cursor/rules/pocketflow/)

---

**You're all set!** Start building your AI agent workflow. 🚀

## Using Built-in Utilities

The template includes production-ready utilities you can use immediately:

### Call LLM (Google Gemini)

```rust
use your_project::utils::call_llm;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Make sure GEMINI_API_KEY is set in your .env
    let response = call_llm("What is Rust?").await?;
    println!("LLM says: {}", response);
    Ok(())
}
```

### Database Operations

```rust
use your_project::utils::DatabaseManager;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Make sure DATABASE_URL is set in your .env
    let db = DatabaseManager::from_url(&std::env::var("DATABASE_URL")?).await?;
    db.test_connection().await?;
    println!("Connected to database!");
    Ok(())
}
```

### Required Environment Variables

For LLM functionality:
```bash
GEMINI_API_KEY=your_api_key_here  # Get from https://aistudio.google.com/app/apikey
GEMINI_MODEL=gemini-2.0-flash-exp  # Optional, defaults to this
```

For Database functionality:
```bash
DATABASE_URL=postgresql://user:password@localhost:5432/database
```

See `.env.example` for all available configuration options.
