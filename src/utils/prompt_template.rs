use anyhow::{Context, Result};
use handlebars::Handlebars;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Represents a structured prompt template loaded from YAML
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PromptTemplate {
    /// Name/ID of the prompt template
    pub name: String,

    /// Description of what this prompt is for
    pub description: Option<String>,

    /// The main prompt content (supports Handlebars templating)
    pub content: String,

    /// Optional system prompt
    pub system: Option<String>,

    /// Required template variables
    #[serde(default)]
    pub required_vars: Vec<String>,

    /// Optional template variables with defaults
    #[serde(default)]
    pub optional_vars: HashMap<String, String>,

    /// Metadata about the prompt
    #[serde(default)]
    pub metadata: HashMap<String, Value>,
}

/// Manager for loading and rendering prompt templates
#[allow(dead_code)]
pub struct PromptTemplateManager {
    handlebars: Handlebars<'static>,
    templates: HashMap<String, PromptTemplate>,
}

#[allow(dead_code)]
impl PromptTemplateManager {
    /// Create a new PromptTemplateManager
    pub fn new() -> Self {
        let mut handlebars = Handlebars::new();
        // Don't escape HTML characters in templates
        handlebars.register_escape_fn(handlebars::no_escape);

        Self {
            handlebars,
            templates: HashMap::new(),
        }
    }

    /// Load a prompt template from a YAML file
    pub fn load_template(&mut self, file_path: &str) -> Result<String> {
        let path = Path::new(file_path);

        if !path.exists() {
            return Err(anyhow::anyhow!("Prompt template file not found: {}", file_path));
        }

        let yaml_content = fs::read_to_string(path)
            .context(format!("Failed to read prompt template file: {}", file_path))?;

        let template: PromptTemplate = serde_yaml::from_str(&yaml_content)
            .context(format!("Failed to parse YAML in: {}", file_path))?;

        let template_name = template.name.clone();

        // Register the main content template with Handlebars
        self.handlebars
            .register_template_string(&template_name, &template.content)
            .context(format!("Failed to register template: {}", template_name))?;

        // Register system template if present
        if let Some(system) = &template.system {
            let system_name = format!("{}_system", template_name);
            self.handlebars
                .register_template_string(&system_name, system)
                .context(format!("Failed to register system template: {}", system_name))?;
        }

        // Store the template
        self.templates.insert(template_name.clone(), template);

        tracing::info!("Loaded prompt template: {}", template_name);
        Ok(template_name)
    }

    /// Load all prompt templates from a directory
    pub fn load_templates_from_dir(&mut self, dir_path: &str) -> Result<Vec<String>> {
        let path = Path::new(dir_path);

        if !path.exists() || !path.is_dir() {
            return Err(anyhow::anyhow!("Directory not found: {}", dir_path));
        }

        let mut loaded = Vec::new();

        for entry in fs::read_dir(path)
            .context(format!("Failed to read directory: {}", dir_path))?
        {
            let entry = entry?;
            let file_path = entry.path();

            if file_path.is_file() {
                if let Some(ext) = file_path.extension() {
                    if ext == "yaml" || ext == "yml" {
                        let path_str = file_path.to_string_lossy().to_string();
                        match self.load_template(&path_str) {
                            Ok(name) => loaded.push(name),
                            Err(e) => {
                                tracing::warn!("Failed to load template {}: {}", path_str, e);
                            }
                        }
                    }
                }
            }
        }

        tracing::info!("Loaded {} prompt templates from {}", loaded.len(), dir_path);
        Ok(loaded)
    }

    /// Render a prompt template with the given variables
    pub fn render(
        &self,
        template_name: &str,
        vars: &HashMap<String, Value>,
    ) -> Result<String> {
        let template = self.templates
            .get(template_name)
            .ok_or_else(|| anyhow::anyhow!("Template not found: {}", template_name))?;

        // Validate required variables are present
        for required in &template.required_vars {
            if !vars.contains_key(required) {
                return Err(anyhow::anyhow!(
                    "Required variable '{}' not provided for template '{}'",
                    required,
                    template_name
                ));
            }
        }

        // Merge optional vars with provided vars (provided vars take precedence)
        let mut merged_vars = HashMap::new();
        for (key, value) in &template.optional_vars {
            merged_vars.insert(key.clone(), Value::String(value.clone()));
        }
        for (key, value) in vars {
            merged_vars.insert(key.clone(), value.clone());
        }

        // Render the template
        let rendered = self.handlebars
            .render(template_name, &merged_vars)
            .context(format!("Failed to render template: {}", template_name))?;

        Ok(rendered)
    }

    /// Render the system prompt for a template (if it exists)
    pub fn render_system(
        &self,
        template_name: &str,
        vars: &HashMap<String, Value>,
    ) -> Result<Option<String>> {
        let template = self.templates
            .get(template_name)
            .ok_or_else(|| anyhow::anyhow!("Template not found: {}", template_name))?;

        if template.system.is_none() {
            return Ok(None);
        }

        let system_name = format!("{}_system", template_name);

        // Merge vars as in render()
        let mut merged_vars = HashMap::new();
        for (key, value) in &template.optional_vars {
            merged_vars.insert(key.clone(), Value::String(value.clone()));
        }
        for (key, value) in vars {
            merged_vars.insert(key.clone(), value.clone());
        }

        let rendered = self.handlebars
            .render(&system_name, &merged_vars)
            .context(format!("Failed to render system template: {}", system_name))?;

        Ok(Some(rendered))
    }

    /// Get template metadata
    pub fn get_template(&self, template_name: &str) -> Option<&PromptTemplate> {
        self.templates.get(template_name)
    }

    /// List all loaded template names
    pub fn list_templates(&self) -> Vec<String> {
        self.templates.keys().cloned().collect()
    }
}

impl Default for PromptTemplateManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper function to quickly load and render a single prompt template
#[allow(dead_code)]
pub fn load_and_render_prompt(
    file_path: &str,
    vars: &HashMap<String, Value>,
) -> Result<String> {
    let mut manager = PromptTemplateManager::new();
    let template_name = manager.load_template(file_path)?;
    manager.render(&template_name, vars)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_prompt_template_creation() {
        let manager = PromptTemplateManager::new();
        assert_eq!(manager.list_templates().len(), 0);
    }

    #[test]
    fn test_template_rendering() {
        let mut manager = PromptTemplateManager::new();

        // Create a simple template in memory
        let template = PromptTemplate {
            name: "test_template".to_string(),
            description: Some("Test template".to_string()),
            content: "Hello {{name}}! You are {{age}} years old.".to_string(),
            system: None,
            required_vars: vec!["name".to_string()],
            optional_vars: {
                let mut map = HashMap::new();
                map.insert("age".to_string(), "unknown".to_string());
                map
            },
            metadata: HashMap::new(),
        };

        manager.handlebars
            .register_template_string("test_template", &template.content)
            .unwrap();
        manager.templates.insert("test_template".to_string(), template);

        // Test with required var only
        let mut vars = HashMap::new();
        vars.insert("name".to_string(), json!("Alice"));

        let rendered = manager.render("test_template", &vars).unwrap();
        assert_eq!(rendered, "Hello Alice! You are unknown years old.");

        // Test with both vars
        vars.insert("age".to_string(), json!(30));
        let rendered = manager.render("test_template", &vars).unwrap();
        assert_eq!(rendered, "Hello Alice! You are 30 years old.");
    }

    #[test]
    fn test_missing_required_var() {
        let mut manager = PromptTemplateManager::new();

        let template = PromptTemplate {
            name: "test_required".to_string(),
            description: None,
            content: "Hello {{name}}!".to_string(),
            system: None,
            required_vars: vec!["name".to_string()],
            optional_vars: HashMap::new(),
            metadata: HashMap::new(),
        };

        manager.handlebars
            .register_template_string("test_required", &template.content)
            .unwrap();
        manager.templates.insert("test_required".to_string(), template);

        let vars = HashMap::new();
        let result = manager.render("test_required", &vars);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Required variable"));
    }

    #[tokio::test]
    #[ignore] // Only run when you have actual YAML files to test
    async fn test_load_from_file() {
        // This test requires an actual YAML file to exist
        // Create prompts/test.yaml for testing
        let mut manager = PromptTemplateManager::new();
        let result = manager.load_template("prompts/test.yaml");

        // Should fail if file doesn't exist, or succeed if it does
        match result {
            Ok(name) => {
                println!("Loaded template: {}", name);
                assert!(!name.is_empty());
            }
            Err(e) => {
                println!("Expected error (file doesn't exist): {}", e);
            }
        }
    }
}
