# Prompt Templates

This directory contains YAML-based prompt templates for use with the LLM utilities.

## Overview

Prompt templates allow you to:
- Separate prompt content from code logic
- Use template variables for dynamic content
- Version control your prompts
- Reuse common prompt patterns
- Support multiple languages/variations

## File Structure

Each YAML file defines a prompt template with the following structure:

```yaml
name: template_name           # Unique identifier
description: "What this does" # Optional description

content: |                    # Main prompt (supports Handlebars)
  Your prompt content here
  with {{variables}}

system: |                     # Optional system prompt
  System instructions here

required_vars:                # Variables that must be provided
  - var1
  - var2

optional_vars:                # Optional variables with defaults
  default_var: "default value"

metadata:                     # Optional metadata
  version: "1.0"
  author: "your-name"
```

## Template Syntax

Templates use [Handlebars](https://handlebarsjs.com/) syntax for variable interpolation:

### Basic Variables
```handlebars
Hello {{name}}!
```

### Conditionals
```handlebars
{{#if show_details}}
  Detailed information here
{{else}}
  Summary information
{{/if}}
```

### Loops
```handlebars
{{#each items}}
  - {{this}}
{{/each}}
```

### Nested Objects
```handlebars
User: {{user.name}}
Email: {{user.email}}
```

## Usage in Code

### Load and Render a Single Template

```rust
use your_project::utils::prompt_template::load_and_render_prompt;
use serde_json::json;
use std::collections::HashMap;

let mut vars = HashMap::new();
vars.insert("text_content".to_string(), json!("Some text to analyze"));

let prompt = load_and_render_prompt("prompts/simple_analysis.yaml", &vars)?;
```

### Load Multiple Templates

```rust
use your_project::utils::prompt_template::PromptTemplateManager;

let mut manager = PromptTemplateManager::new();

// Load all templates from directory
manager.load_templates_from_dir("prompts")?;

// List available templates
let templates = manager.list_templates();
println!("Available templates: {:?}", templates);

// Render a template
let mut vars = HashMap::new();
vars.insert("candidate_profile".to_string(), json!("Profile data..."));
vars.insert("threshold".to_string(), json!(7.5));

let prompt = manager.render("profile_evaluation", &vars)?;
```

### Use with LLM

```rust
use your_project::utils::{call_llm, prompt_template::load_and_render_prompt};

// Build prompt from template
let mut vars = HashMap::new();
vars.insert("text_content".to_string(), json!("Analyze this text"));

let prompt = load_and_render_prompt("prompts/simple_analysis.yaml", &vars)?;

// Call LLM with rendered prompt
let response = call_llm(&prompt).await?;
```

## Examples

### Simple Analysis
`simple_analysis.yaml` - Basic text analysis with optional focus area

**Required Variables:**
- `text_content`: The text to analyze

**Optional Variables:**
- `focus_area`: Specific aspect to focus on

### Profile Evaluation
`profile_evaluation.yaml` - Complex evaluation with benchmarks and scoring

**Required Variables:**
- `candidate_profile`: Profile to evaluate
- `threshold`: Approval threshold score

**Optional Variables:**
- `experience_weight`, `completeness_weight`, etc.: Scoring weights
- `benchmark_profiles`: Array of benchmark profiles
- `additional_instructions`: Extra evaluation criteria

### Data Extraction
`data_extraction.yaml` - Extract structured data from text

**Required Variables:**
- `source_text`: Text to extract from
- `data_type`: Type of data to extract

**Optional Variables:**
- `fields`: Specific fields to extract
- `extraction_rules`: Custom extraction rules
- `example_output`: Example JSON output

## Best Practices

1. **Keep Prompts Focused**: One template per use case
2. **Document Variables**: Use clear variable names and descriptions
3. **Provide Defaults**: Set sensible defaults for optional variables
4. **Version Your Prompts**: Use metadata.version to track changes
5. **Test Thoroughly**: Test with various input combinations
6. **Handle Missing Data**: Use conditionals for optional content
7. **Structure Output**: Clearly specify expected response format

## Adding New Templates

1. Create a new YAML file in this directory
2. Follow the structure shown above
3. Test with the `PromptTemplateManager`
4. Document required/optional variables
5. Commit to version control

## Troubleshooting

**Template not found**: Check file path and ensure YAML is valid
**Variable not found**: Verify variable name matches exactly (case-sensitive)
**Handlebars error**: Check syntax - common issues:
  - Unmatched `{{#if}}` / `{{/if}}`
  - Unmatched `{{#each}}` / `{{/each}}`
  - Missing closing braces `}}`

## Resources

- [Handlebars Documentation](https://handlebarsjs.com/)
- [YAML Specification](https://yaml.org/spec/)
- Template utility: `src/utils/prompt_template.rs`
