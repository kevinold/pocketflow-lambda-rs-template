# Utilities Reference

This template includes production-ready utilities that you can use immediately or customize for your needs.

## Table of Contents

- [LLM Integration (Google Gemini)](#llm-integration-google-gemini)
- [Database Operations (PostgreSQL)](#database-operations-postgresql)
- [Prompt Templates (YAML-based)](#prompt-templates-yaml-based)
- [Adding Custom Utilities](#adding-custom-utilities)

## LLM Integration (Google Gemini)

Located in: `src/utils/call_llm.rs`

### Setup

1. Get your API key from [Google AI Studio](https://aistudio.google.com/app/apikey)
2. Add to your `.env` file:
```bash
GEMINI_API_KEY=your_api_key_here
GEMINI_MODEL=gemini-2.0-flash-exp  # Optional
```

### Basic Usage

```rust
use your_project::utils::call_llm;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let response = call_llm("What is the meaning of life?").await?;
    println!("LLM says: {}", response);
    Ok(())
}
```

### JSON Response Parsing

```rust
use your_project::utils::call_llm_with_json;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let prompt = r#"
Rate this text from 1-10 and respond in JSON format:
{
  "score": 8.5,
  "summary": "Your summary here"
}

Text: "Rust is a systems programming language focused on safety."
"#;

    let (score, summary) = call_llm_with_json(prompt).await?;
    println!("Score: {}, Summary: {}", score, summary);
    Ok(())
}
```

### Customization

Modify these parameters in `call_llm.rs`:

```rust
let llm = LLMBuilder::new()
    .backend(LLMBackend::Google)
    .model(&model)               // Change model
    .max_tokens(8192)            // Adjust response length
    .temperature(0.1)            // Control randomness (0.0-1.0)
    .system("Your system prompt here")  // Customize behavior
    .build()?;
```

### Available Models

- `gemini-2.0-flash-exp` - Latest experimental model (default)
- `gemini-1.5-pro` - Production-ready, high capability
- `gemini-1.5-flash` - Fast, cost-effective

See [Google AI docs](https://ai.google.dev/models/gemini) for more models.

## Database Operations (PostgreSQL)

Located in: `src/utils/db.rs`

### Setup

1. Ensure PostgreSQL is running
2. Add connection string to your `.env` file:
```bash
DATABASE_URL=postgresql://user:password@localhost:5432/database
```

### Basic Usage

```rust
use your_project::utils::DatabaseManager;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let db_url = std::env::var("DATABASE_URL")?;
    let db = DatabaseManager::from_url(&db_url).await?;

    // Test connection
    db.test_connection().await?;

    println!("Connected to database!");
    Ok(())
}
```

### Execute Queries

```rust
use sqlx::Row;

let rows = db.execute_query("SELECT * FROM users LIMIT 10").await?;

for row in rows {
    let id: String = row.try_get("id")?;
    let name: String = row.try_get("name")?;
    println!("User {}: {}", id, name);
}
```

### Load Queries from Files

```rust
use your_project::utils::db::utils::load_sql_query;

// Create sql-queries/get_users.sql:
// SELECT * FROM users WHERE status = 'active'

let query = load_sql_query("sql-queries/get_users.sql")?;
let rows = db.execute_query(&query).await?;
```

### Custom Query Methods

Extend `DatabaseManager` with your domain-specific queries:

```rust
// In src/utils/db.rs

impl DatabaseManager {
    /// Query active users
    pub async fn query_active_users(&self) -> Result<Vec<User>> {
        let query = "SELECT * FROM users WHERE status = 'active'";
        let rows = sqlx::query(query)
            .fetch_all(&self.pool)
            .await?;

        let mut users = Vec::new();
        for row in rows {
            users.push(User {
                id: row.try_get("id")?,
                name: row.try_get("name")?,
                status: row.try_get("status")?,
            });
        }

        Ok(users)
    }
}
```

### Transaction Support

```rust
use sqlx::Acquire;

let mut tx = db.pool().begin().await?;

sqlx::query("INSERT INTO users (name) VALUES ($1)")
    .bind("Alice")
    .execute(&mut *tx)
    .await?;

sqlx::query("INSERT INTO logs (message) VALUES ($1)")
    .bind("User created")
    .execute(&mut *tx)
    .await?;

tx.commit().await?;
```

## Prompt Templates (YAML-based)

Located in: `src/utils/prompt_template.rs`
Templates directory: `prompts/`

### Overview

Prompt templates allow you to:
- **Separate prompts from code**: Keep complex prompts in YAML files
- **Version control prompts**: Track prompt changes independently
- **Reuse prompts**: Share prompts across multiple nodes
- **Inject variables**: Use Handlebars templating for dynamic content
- **Easy A/B testing**: Swap prompt files without code changes

### Setup

No additional configuration needed! The utility works out of the box.

### Basic Usage

#### Load and Render a Single Template

```rust
use your_project::utils::prompt_template::load_and_render_prompt;
use serde_json::json;
use std::collections::HashMap;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Prepare variables
    let mut vars = HashMap::new();
    vars.insert("text_content".to_string(), json!("Some text to analyze"));

    // Load and render prompt
    let prompt = load_and_render_prompt("prompts/simple_analysis.yaml", &vars)?;

    // Use with LLM
    use your_project::utils::call_llm;
    let response = call_llm(&prompt).await?;

    Ok(())
}
```

#### Load Multiple Templates with Manager

```rust
use your_project::utils::prompt_template::PromptTemplateManager;
use serde_json::json;
use std::collections::HashMap;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut manager = PromptTemplateManager::new();

    // Load all templates from directory
    let templates = manager.load_templates_from_dir("prompts")?;
    println!("Loaded templates: {:?}", templates);

    // Render a specific template
    let mut vars = HashMap::new();
    vars.insert("candidate_profile".to_string(), json!("Profile data..."));
    vars.insert("threshold".to_string(), json!(7.5));

    let prompt = manager.render("profile_evaluation", &vars)?;

    Ok(())
}
```

### YAML Template Structure

Create `prompts/my_template.yaml`:

```yaml
# Template metadata
name: my_template
description: Brief description of what this prompt does

# Main prompt content (supports Handlebars templating)
content: |
  # Your Prompt Title

  Please analyze the following:

  {{text_content}}

  {{#if focus_area}}
  Focus on: {{focus_area}}
  {{else}}
  Provide a general analysis.
  {{/if}}

  Return JSON: {"score": 8.5, "summary": "..."}

# Optional system prompt
system: |
  You are an expert analyst. Be clear and concise.

# Required variables (must be provided)
required_vars:
  - text_content

# Optional variables with defaults
optional_vars:
  focus_area: ""

# Optional metadata
metadata:
  version: "1.0"
  author: "your-name"
```

### Handlebars Syntax

#### Variables
```handlebars
Hello {{name}}!
```

#### Conditionals
```handlebars
{{#if show_details}}
  Detailed information here
{{else}}
  Summary information
{{/if}}
```

#### Loops
```handlebars
{{#each items}}
  - {{this}}
{{/each}}
```

#### Nested Data
```handlebars
User: {{user.name}}
Email: {{user.email}}
```

### Using in PocketFlow Nodes

Example node using prompt templates:

```rust
use pocketflow_rs::{Node, Context, ProcessResult};
use your_project::utils::prompt_template::load_and_render_prompt;
use your_project::utils::call_llm_with_json;
use std::collections::HashMap;

pub struct AnalysisNode {
    prompt_file: String,
}

impl AnalysisNode {
    pub fn new(prompt_file: String) -> Self {
        Self { prompt_file }
    }
}

#[async_trait]
impl Node for AnalysisNode {
    type State = MyState;

    async fn execute(&self, context: &Context) -> Result<Value> {
        // Get data from context
        let text = context.get("text_to_analyze")
            .ok_or_else(|| anyhow::anyhow!("Missing text"))?;

        // Prepare template variables
        let mut vars = HashMap::new();
        vars.insert("text_content".to_string(), text);

        // Load and render prompt
        let prompt = load_and_render_prompt(&self.prompt_file, &vars)?;

        // Call LLM
        let (score, summary) = call_llm_with_json(&prompt).await?;

        // Return result
        Ok(serde_json::json!({
            "score": score,
            "summary": summary
        }))
    }

    async fn post_process(
        &self,
        context: &mut Context,
        result: &Result<Value>,
    ) -> Result<ProcessResult<MyState>> {
        // Handle result...
        Ok(ProcessResult::new(MyState::Success, "Done".to_string()))
    }
}
```

### Example Templates

The template includes three example prompt files:

1. **`prompts/simple_analysis.yaml`**
   - Basic text analysis
   - Optional focus area
   - JSON response

2. **`prompts/profile_evaluation.yaml`**
   - Complex evaluation with benchmarks
   - Multiple scoring criteria
   - Structured output

3. **`prompts/data_extraction.yaml`**
   - Extract structured data
   - Configurable fields
   - Validation support

See `prompts/README.md` for detailed documentation on each template.

### Best Practices

1. **Keep Prompts Focused**: One template per use case
2. **Document Variables**: Use clear variable names
3. **Provide Defaults**: Set sensible defaults for optional vars
4. **Version Control**: Track prompt changes with metadata.version
5. **Test Thoroughly**: Test with various input combinations
6. **Structure Output**: Clearly specify expected response format
7. **Handle Missing Data**: Use conditionals for optional content

### Advanced Usage

#### With System Prompts

```rust
let system_prompt = manager.render_system("my_template", &vars)?;
if let Some(system) = system_prompt {
    println!("System: {}", system);
}
```

#### Get Template Metadata

```rust
if let Some(template) = manager.get_template("my_template") {
    println!("Description: {:?}", template.description);
    println!("Required vars: {:?}", template.required_vars);
}
```

#### List All Templates

```rust
let templates = manager.list_templates();
for name in templates {
    println!("Available: {}", name);
}
```

### Troubleshooting

**"Template not found"**
- Verify file path is correct
- Ensure YAML file exists and is valid

**"Required variable not provided"**
- Check `required_vars` in YAML
- Ensure variable name matches exactly (case-sensitive)

**Handlebars syntax error**
- Verify all `{{#if}}` have matching `{{/if}}`
- Check for missing closing braces `}}`

### Resources

- [Handlebars Documentation](https://handlebarsjs.com/)
- Example templates: `prompts/`
- Template utility: `src/utils/prompt_template.rs`
- Example node: `src/nodes.rs` (PromptBasedAnalysisNode)

## Adding Custom Utilities

### Step 1: Create Utility File

Create `src/utils/my_api.rs`:

```rust
use anyhow::Result;

/// Client for MyAPI service
pub struct MyApiClient {
    api_key: String,
    base_url: String,
}

impl MyApiClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            base_url: "https://api.myservice.com".to_string(),
        }
    }

    pub async fn fetch_data(&self, query: &str) -> Result<String> {
        let client = reqwest::Client::new();
        let response = client
            .get(format!("{}/data", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .query(&[("q", query)])
            .send()
            .await?
            .text()
            .await?;

        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_client_creation() {
        let client = MyApiClient::new("test_key".to_string());
        assert_eq!(client.base_url, "https://api.myservice.com");
    }
}
```

### Step 2: Export in mod.rs

Add to `src/utils/mod.rs`:

```rust
pub mod my_api;
pub use my_api::MyApiClient;
```

### Step 3: Add Secrets

Update `AppSecrets` in `src/main.rs`:

```rust
#[derive(Debug, Clone, Deserialize, Serialize)]
struct AppSecrets {
    // ... existing secrets ...

    #[serde(rename = "MY_API_KEY")]
    pub my_api_key: Option<String>,
}

impl AppSecrets {
    // ... existing methods ...

    pub fn get_my_api_key(&self) -> Option<String> {
        self.my_api_key
            .clone()
            .or_else(|| env::var("MY_API_KEY").ok())
    }
}
```

### Step 4: Add to Environment Files

Add to `.env.example`, `.env.local.dev`, `.env.local.prod`:

```bash
# My API Configuration
MY_API_KEY=your_api_key_here
```

### Step 5: Use in Your Code

```rust
use your_project::utils::MyApiClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let secrets = crate::get_secrets().await?;
    let api_key = secrets.get_my_api_key()
        .ok_or_else(|| anyhow::anyhow!("MY_API_KEY not found"))?;

    let client = MyApiClient::new(api_key);
    let data = client.fetch_data("test query").await?;

    println!("Data: {}", data);
    Ok(())
}
```

## Testing Utilities

### Running Tests

```bash
# Run all tests
cargo test

# Run tests for specific utility
cargo test --lib utils::call_llm
cargo test --lib utils::db

# Run ignored tests (require API keys/database)
cargo test -- --ignored
```

### Writing Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_basic_functionality() {
        // Your test here
        assert!(true);
    }

    #[tokio::test]
    #[ignore]  // For tests requiring external services
    async fn test_with_api() -> Result<()> {
        // Test with real API
        Ok(())
    }
}
```

## Best Practices

1. **Error Handling**: Always use `anyhow::Result` and `.context()` for informative errors
2. **Configuration**: Store all configuration in secrets/environment variables
3. **Testing**: Include both unit tests and integration tests
4. **Documentation**: Add docstrings with examples
5. **Logging**: Use `tracing::info!`, `tracing::error!`, etc. for observability
6. **Retries**: Implement retry logic for unreliable external services
7. **Timeouts**: Set reasonable timeouts for network operations

## Resources

- [LLM crate documentation](https://docs.rs/llm)
- [SQLx documentation](https://docs.rs/sqlx)
- [Reqwest documentation](https://docs.rs/reqwest)
- [Google AI Gemini API](https://ai.google.dev/tutorials/rust_quickstart)

---

For more examples, see the test modules in each utility file.
