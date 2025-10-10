# PocketFlow Lambda Rust Template

A production-ready template for building AI agent workflows using **PocketFlow** and deploying them as **AWS Lambda** functions with Rust.

## Features

- **PocketFlow Integration**: Minimalist 100-line LLM framework for agents, workflows, and RAG
- **AWS Lambda Ready**: Custom Rust runtime with cargo-lambda
- **Secrets Management**: AWS Secrets Manager integration with local fallback
- **Dual Mode**: Works as both CLI tool and Lambda function
- **Type-Safe**: Strongly-typed workflows with Rust's type system
- **Environment Isolation**: Separate dev/prod configurations
- **Build Automation**: Just recipes for common tasks
- **Infrastructure as Code**: AWS SAM templates included
- **Observability**: Structured logging and CloudWatch integration

## Prerequisites

- **Rust** 1.70+ ([Install](https://www.rust-lang.org/tools/install))
- **cargo-lambda** ([Install](https://www.cargo-lambda.info/guide/installation.html))
- **AWS CLI** v2 ([Install](https://docs.aws.amazon.com/cli/latest/userguide/getting-started-install.html))
- **AWS SAM CLI** ([Install](https://docs.aws.amazon.com/serverless-application-model/latest/developerguide/install-sam-cli.html))
- **Just** command runner ([Install](https://github.com/casey/just#installation))
- **jq** for JSON processing ([Install](https://stedolan.github.io/jq/download/))

## Quick Start

### 1. Customize the Template

Replace all occurrences of `your-project-name` with your actual project name:

```bash
# Files to update:
# - Cargo.toml: package.name
# - Justfile: crate_name
# - template.yaml: Multiple locations
# - samconfig.toml.example: Multiple locations
# - src/main.rs: Logging configuration
```

Search for these markers in the code:
- `REPLACE:` - Must be replaced with your values
- `CUSTOMIZE:` - Areas to extend with your logic

### 2. Set Up Local Environment

```bash
# Copy environment template
cp .env.example .env

# Edit .env with your local configuration
# Add your API keys, database URLs, etc.
```

### 3. Configure AWS Secrets

```bash
# Edit secret files for each environment
# .env.local.dev - Development secrets
# .env.local.prod - Production secrets
```

### 4. Build and Test Locally

```bash
# Run locally
just run-local

# Run tests
just test
```

### 5. Deploy to AWS

```bash
# First time setup
cp samconfig.toml.example samconfig.toml
# Edit samconfig.toml with your stack name and region

# Deploy to dev
just deploy-dev

# Deploy to prod
just deploy-prod
```

## Project Structure

```
your-project/
├── src/
│   ├── main.rs              # Lambda entry point, CLI, secrets management
│   ├── flow.rs              # Workflow definitions (PocketFlow flows)
│   ├── nodes.rs             # Node implementations (processing units)
│   └── utils/               # External integrations (APIs, databases)
│       └── mod.rs
│
├── .cursor/                 # AI agent instructions
│   └── rules/
│       ├── rust.mdc         # Rust best practices
│       └── pocketflow/      # PocketFlow documentation
│
├── Cargo.toml               # Rust dependencies and project metadata
├── Justfile                 # Build automation commands
├── template.yaml            # AWS SAM infrastructure definition
├── samconfig.toml.example   # SAM deployment configuration
│
├── .env.example             # Local development environment template
├── .env.local.dev           # Dev secrets (for AWS Secrets Manager)
├── .env.local.prod          # Prod secrets (for AWS Secrets Manager)
│
├── .gitignore               # Git ignore rules
├── CLAUDE.md                # Instructions for AI coding agents
└── README.md                # This file
```

## Architecture

### PocketFlow Workflow Pattern

```
┌─────────────────────────────────────────────────────────────┐
│                        Lambda Function                       │
│                                                              │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                 PocketFlow Workflow                   │  │
│  │                                                       │  │
│  │  ┌────────┐    ┌────────┐    ┌────────┐   ┌──────┐ │  │
│  │  │ Node 1 │───▶│ Node 2 │───▶│ Node 3 │──▶│ End  │ │  │
│  │  └────────┘    └────────┘    └────────┘   └──────┘ │  │
│  │       │             │             │                  │  │
│  │       └─────────────┴─────────────┘                  │  │
│  │              Shared Context                          │  │
│  └──────────────────────────────────────────────────────┘  │
│                                                              │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                 Utility Functions                     │  │
│  │  • LLM Calls  • Database  • External APIs            │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                            │
                            ▼
                  ┌──────────────────┐
                  │ AWS Secrets Mgr  │
                  └──────────────────┘
```

### Data Flow

1. **Lambda Trigger**: EventBridge schedule, Function URL, or direct invocation
2. **Secrets Loading**: Automatic fetch from AWS Secrets Manager (Lambda) or .env (local)
3. **Context Creation**: Shared store initialized with workflow parameters
4. **Flow Execution**: Nodes process sequentially with state transitions
5. **Result Return**: Success/failure response with execution details

## Core Concepts

### 1. Nodes

Nodes are the building blocks of your workflow. Each node:
- Reads data from `Context`
- Performs a specific operation
- Writes results back to `Context`
- Returns a state for flow control

Example:
```rust
pub struct MyNode;

#[async_trait]
impl Node for MyNode {
    type State = MyState;

    async fn execute(&self, context: &Context) -> Result<Value> {
        // Read from context
        let input = context.get("input").unwrap();

        // Do work
        let result = process(input);

        // Return result
        Ok(serde_json::json!({ "result": result }))
    }

    async fn post_process(
        &self,
        context: &mut Context,
        result: &Result<Value>
    ) -> Result<ProcessResult<MyState>> {
        match result {
            Ok(value) => {
                // Write to context
                context.set("output", value.clone());
                Ok(ProcessResult::new(MyState::Success, "Done".to_string()))
            }
            Err(e) => {
                context.set("error", Value::String(e.to_string()));
                Ok(ProcessResult::new(MyState::Failure, e.to_string()))
            }
        }
    }
}
```

### 2. Flows

Flows connect nodes using state-based routing:

```rust
pub fn create_my_flow() -> Flow<MyState> {
    let node1 = Node1::new();
    let node2 = Node2::new();
    let error_handler = ErrorHandler::new();

    build_flow!(
        start: ("node1", node1),
        nodes: [
            ("node2", node2),
            ("error_handler", error_handler)
        ],
        edges: [
            ("node1", "node2", MyState::Success),
            ("node1", "error_handler", MyState::Failure),
            ("node2", "error_handler", MyState::Failure)
        ]
    )
}
```

### 3. Context (Shared Store)

The Context is a shared data store that:
- Passes data between nodes
- Maintains workflow state
- Stores configuration parameters

Best practices:
- Read in `execute()`
- Write in `post_process()`
- Use descriptive keys
- Don't mutate in execute()

### 4. States

States control flow routing:

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub enum MyState {
    Success,
    Failure,
    Pending,
    #[default]
    Default,
}

impl ProcessState for MyState {
    fn is_default(&self) -> bool {
        matches!(self, MyState::Default)
    }

    fn to_condition(&self) -> String {
        match self {
            MyState::Success => "success".to_string(),
            MyState::Failure => "failure".to_string(),
            MyState::Pending => "pending".to_string(),
            MyState::Default => "default".to_string(),
        }
    }
}
```

## Common Workflows

### CLI Mode

```bash
# Run with custom arguments
cargo run -- --verbose

# With environment variables
DATABASE_URL=postgres://... cargo run
```

### Lambda Mode

The same binary works as a Lambda function when `AWS_LAMBDA_RUNTIME_API` is present.

#### Invoke via Function URL

```bash
# Get Function URL from deployment output
FUNCTION_URL=$(aws cloudformation describe-stacks \
  --stack-name your-project-name-dev \
  --query 'Stacks[0].Outputs[?OutputKey==`FunctionUrl`].OutputValue' \
  --output text)

# Invoke
curl "$FUNCTION_URL?event_type=test"
```

#### Invoke via AWS CLI

```bash
aws lambda invoke \
  --function-name your-project-name-dev \
  --payload '{"event_type":"test"}' \
  response.json
```

## Secrets Management

### Local Development

Secrets are loaded from `.env` file:

```bash
# .env
API_KEY=local_dev_key
DATABASE_URL=postgresql://localhost/mydb
```

### AWS Lambda

Secrets are automatically fetched from AWS Secrets Manager:

1. **Create Secret**: Secrets are created from `.env.local.{environment}` files
2. **Deploy**: `just deploy-secrets dev` uploads to Secrets Manager
3. **Access**: Lambda automatically fetches and caches secrets

### Secret Structure

AWS Secrets Manager stores secrets as JSON:

```json
{
  "DATABASE_URL": "postgresql://...",
  "API_KEY": "...",
  "OTHER_SECRET": "..."
}
```

## Build Commands

### Development

```bash
# Build for local arch
cargo build

# Run locally
cargo run

# Run tests
cargo test

# Watch mode (requires cargo-watch)
cargo watch -x run
```

### Lambda Deployment

```bash
# Build Lambda artifact (ARM64)
just build-lambda

# Build Lambda artifact (x86_64)
just build-lambda x86_64-unknown-linux-gnu

# Full dev deployment
just deploy-dev

# Full prod deployment
just deploy-prod
```

### Secrets Management

```bash
# Deploy dev secrets
just deploy-secrets dev

# Deploy prod secrets
just deploy-secrets prod
```

## Monitoring and Debugging

### CloudWatch Logs

```bash
# Tail logs
sam logs --tail --stack-name your-project-name-dev

# Filter errors
aws logs filter-log-events \
  --log-group-name /aws/lambda/your-project-name-dev \
  --filter-pattern "ERROR"
```

### CloudWatch Insights

Use the pre-configured query:

```sql
fields @timestamp, @message, @requestId
| filter @message like /ERROR/
| sort @timestamp desc
| limit 100
```

### Local Debugging

```bash
# Enable debug logging
RUST_LOG=debug cargo run

# Enable trace logging
RUST_LOG=trace cargo run
```

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_my_node() {
        let node = MyNode::new();
        let context = Context::new();

        let result = node.execute(&context).await;
        assert!(result.is_ok());
    }
}
```

Run tests:
```bash
cargo test
```

### Integration Tests

Create integration tests in `tests/` directory:

```rust
// tests/integration_test.rs
use pocketflow_rs::Context;

#[tokio::test]
async fn test_complete_workflow() {
    let flow = create_my_flow();
    let context = Context::new();

    let result = flow.run(context).await;
    assert!(result.is_ok());
}
```

## Advanced Usage

### Batch Processing

For processing collections of items:

```rust
pub struct BatchNode {
    items: Vec<Item>,
}

#[async_trait]
impl Node for BatchNode {
    async fn execute(&self, context: &Context) -> Result<Value> {
        let items = context.get("items")?;
        let mut results = Vec::new();

        for item in items {
            let result = process_item(item).await?;
            results.push(result);
        }

        Ok(serde_json::to_value(results)?)
    }
}
```

### Async Operations

For long-running external operations:

```rust
async fn execute(&self, context: &Context) -> Result<Value> {
    let tasks: Vec<_> = items
        .iter()
        .map(|item| process_async(item))
        .collect();

    let results = futures::future::join_all(tasks).await;
    Ok(serde_json::to_value(results)?)
}
```

### Retry Logic

```rust
use tokio::time::{sleep, Duration};

async fn execute_with_retry(&self, context: &Context) -> Result<Value> {
    let max_retries = 3;
    let mut last_error = None;

    for attempt in 1..=max_retries {
        match self.execute_once(context).await {
            Ok(result) => return Ok(result),
            Err(e) => {
                tracing::warn!("Attempt {}/{} failed: {}", attempt, max_retries, e);
                last_error = Some(e);

                if attempt < max_retries {
                    sleep(Duration::from_secs(2_u64.pow(attempt))).await;
                }
            }
        }
    }

    Err(last_error.unwrap())
}
```

## Troubleshooting

### Build Errors

**OpenSSL issues**:
```bash
# macOS with Homebrew
export OPENSSL_DIR=/opt/homebrew/opt/openssl@3

# Or install vendored version
cargo build --features vendored
```

**Cross-compilation**:
```bash
# Install target
rustup target add aarch64-unknown-linux-gnu

# Build
just build-lambda aarch64-unknown-linux-gnu
```

### Deployment Errors

**Secrets not found**:
```bash
# Verify secret exists
aws secretsmanager describe-secret \
  --secret-id your-project-name/dev

# Re-deploy secrets
just deploy-secrets dev
```

**IAM permissions**:
Ensure Lambda execution role has:
- `secretsmanager:GetSecretValue` for your secrets
- `logs:CreateLogGroup`, `logs:CreateLogStream`, `logs:PutLogEvents`

### Runtime Errors

**Context key not found**:
- Check spelling of context keys
- Verify node execution order
- Ensure previous node writes required data

**State transition errors**:
- Verify edge definitions in flow
- Check state returned by nodes
- Ensure all error paths have handlers

## Best Practices

### PocketFlow Patterns

1. **Design before coding**: Read `.cursor/rules/pocketflow/guide_for_pocketflow.mdc`
2. **Keep nodes pure**: No side effects in `execute()`
3. **Use Context for state**: Avoid mutable node fields
4. **Single responsibility**: One node = one clear purpose
5. **Test utilities independently**: Mock external dependencies

### Rust Patterns

1. **Use Result for errors**: Leverage `?` operator
2. **Async all the way**: Avoid blocking operations
3. **Type-safe states**: Use enums, not strings
4. **Clone judiciously**: Consider `Arc` for shared data
5. **Log comprehensively**: Use tracing macros

### AWS Best Practices

1. **Least privilege**: Grant minimal IAM permissions
2. **Environment isolation**: Separate dev/prod stacks
3. **Monitor actively**: Set up CloudWatch alarms
4. **Version control secrets**: Use parameter versions
5. **Tag resources**: Add Environment, Application tags

## Contributing

When extending the template:

1. Update `CUSTOMIZE:` markers with your changes
2. Add tests for new functionality
3. Update documentation
4. Follow existing patterns

## Resources

- [PocketFlow Documentation](.cursor/rules/pocketflow/)
- [cargo-lambda Guide](https://www.cargo-lambda.info/)
- [AWS SAM Documentation](https://docs.aws.amazon.com/serverless-application-model/)
- [Rust Async Book](https://rust-lang.github.io/async-book/)

## License

This template is provided as-is for use in your projects. Modify as needed.

## Support

For issues specific to:
- **PocketFlow**: Check `.cursor/rules/pocketflow/` documentation
- **AWS Lambda**: Consult AWS documentation
- **Rust**: See Rust community resources

---

**Happy Building!** 🚀🦀
