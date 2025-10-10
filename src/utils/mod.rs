// Utility modules
//
// This module contains production-ready utilities for common operations:
// - call_llm: Google Gemini LLM integration
// - db: PostgreSQL database operations
//
// CUSTOMIZE: Add your additional utility modules here
//
// Recommended structure:
// - One file per external API/service
// - Each utility should be testable independently
// - Include tests and examples in each utility file

// LLM utilities (Google Gemini)
pub mod call_llm;

// Database utilities (PostgreSQL)
pub mod db;

// Prompt templating utilities (YAML-based prompts with variable injection)
pub mod prompt_template;

// CUSTOMIZE: Add your additional modules here
// pub mod notifications;
// pub mod external_api;

// Re-export commonly used types and functions
// These are template utilities - allow unused until users customize
#[allow(unused_imports)]
pub use call_llm::{call_llm, call_llm_with_json};
#[allow(unused_imports)]
pub use db::DatabaseManager;
#[allow(unused_imports)]
pub use prompt_template::{load_and_render_prompt, PromptTemplate, PromptTemplateManager};

// CUSTOMIZE: Re-export your additional utilities
// pub use notifications::send_notification;
// pub use external_api::ExternalApiClient;
