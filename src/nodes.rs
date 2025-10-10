use anyhow::Result;
use async_trait::async_trait;
use pocketflow_rs::{Context, Node, ProcessResult, ProcessState};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::{error, info};

// ============================================================================
// STATE DEFINITIONS
// ============================================================================

/// Define your workflow states
///
/// CUSTOMIZE: Replace with your actual states
///
/// States define the possible transitions in your workflow.
/// They must implement ProcessState trait.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum ExampleState {
    Success,
    Failure,
    #[default]
    Default,
}

impl ProcessState for ExampleState {
    fn is_default(&self) -> bool {
        matches!(self, ExampleState::Default)
    }

    fn to_condition(&self) -> String {
        match self {
            ExampleState::Success => "success".to_string(),
            ExampleState::Failure => "failure".to_string(),
            ExampleState::Default => "default".to_string(),
        }
    }
}

// ============================================================================
// DATA STRUCTURES
// ============================================================================

/// Example data structure
///
/// CUSTOMIZE: Define your domain-specific data structures here
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExampleData {
    pub id: String,
    pub name: String,
    // Add your fields here
}

// ============================================================================
// NODE IMPLEMENTATIONS
// ============================================================================

/// Example Node demonstrating PocketFlow patterns
///
/// CUSTOMIZE: Replace with your actual node implementations
///
/// Node Types:
/// - Regular Node: For simple, synchronous operations
/// - Batch Node: For processing collections of items
/// - Async Node: For long-running or external asynchronous operations
///
/// Each node should:
/// 1. Read data from Context in execute()
/// 2. Perform its operation
/// 3. Write results back to Context in post_process()
/// 4. Return appropriate state for flow control
pub struct ExampleNode {
    // Node configuration/dependencies
}

impl ExampleNode {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Node for ExampleNode {
    type State = ExampleState;

    /// Execute the node's main logic
    ///
    /// CUSTOMIZE: Implement your node's core functionality here
    ///
    /// This method should:
    /// 1. Read required data from context
    /// 2. Perform the operation
    /// 3. Return the result as a Value
    async fn execute(&self, _context: &Context) -> Result<Value> {
        info!("🔄 ExampleNode: Starting execution");

        // EXAMPLE: Read from context
        // let input_data = context
        //     .get("input_key")
        //     .ok_or_else(|| anyhow::anyhow!("Missing input_key in context"))?;

        // CUSTOMIZE: Your logic here
        // Example: Call an API, process data, etc.

        info!("✅ ExampleNode: Execution completed");

        // Return result
        Ok(serde_json::json!({
            "status": "success",
            "message": "Example node executed"
        }))
    }

    /// Post-process the execution result
    ///
    /// CUSTOMIZE: Handle the result and update context
    ///
    /// This method should:
    /// 1. Check if execution was successful
    /// 2. Store results in context
    /// 3. Return the next state for flow control
    async fn post_process(
        &self,
        context: &mut Context,
        result: &Result<Value>,
    ) -> Result<ProcessResult<ExampleState>> {
        match result {
            Ok(value) => {
                info!("✅ ExampleNode: Post-processing successful result");

                // Store result in context
                context.set("example_result", value.clone());

                // Return success state to continue to next node
                Ok(ProcessResult::new(
                    ExampleState::Success,
                    "Example node completed successfully".to_string(),
                ))
            }
            Err(e) => {
                error!("❌ ExampleNode: Execution failed: {}", e);

                // Store error in context
                context.set("error", Value::String(e.to_string()));

                // Return failure state (will route to error handler if defined)
                Ok(ProcessResult::new(
                    ExampleState::Failure,
                    e.to_string(),
                ))
            }
        }
    }
}

// ============================================================================
// ADDITIONAL NODE EXAMPLES
// ============================================================================

/// Error Handler Node - Handles workflow failures
///
/// CUSTOMIZE: Implement your error handling logic
///
/// This node typically:
/// - Logs errors
/// - Sends notifications
/// - Performs cleanup
/// - Formats error responses
#[allow(dead_code)]
pub struct ErrorHandlerNode;

#[allow(dead_code)]
impl ErrorHandlerNode {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Node for ErrorHandlerNode {
    type State = ExampleState;

    async fn execute(&self, context: &Context) -> Result<Value> {
        error!("🚨 ErrorHandlerNode: Workflow has encountered a failure");

        // Get error from context
        let error_message = context
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown workflow error");

        error!("Error details: {}", error_message);

        // CUSTOMIZE: Add your error handling logic
        // - Send notifications (Slack, email, etc.)
        // - Log to external systems
        // - Perform cleanup operations

        // Create error result
        let error_result = serde_json::json!({
            "workflow_failed": true,
            "error_message": error_message,
            "timestamp": chrono::Utc::now()
        });

        Ok(error_result)
    }

    async fn post_process(
        &self,
        context: &mut Context,
        result: &Result<Value>,
    ) -> Result<ProcessResult<ExampleState>> {
        match result {
            Ok(value) => {
                // Store error result in context
                context.set("workflow_error", value.clone());
                context.set("workflow_completed", Value::Bool(false));

                error!("🛑 Workflow terminated due to error");

                // Return Failure state to stop the flow
                Ok(ProcessResult::new(
                    ExampleState::Failure,
                    "Workflow failed and has been terminated".to_string(),
                ))
            }
            Err(e) => {
                error!("❌ ErrorHandlerNode itself failed: {}", e);
                context.set("error_handler_failure", Value::String(e.to_string()));
                Ok(ProcessResult::new(ExampleState::Failure, e.to_string()))
            }
        }
    }
}

/// Completion Node - Marks successful workflow completion
///
/// CUSTOMIZE: Implement your completion logic
///
/// This node typically:
/// - Logs completion
/// - Sends success notifications
/// - Performs final cleanup
/// - Formats success responses
#[allow(dead_code)]
pub struct CompletionNode;

#[allow(dead_code)]
impl CompletionNode {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Node for CompletionNode {
    type State = ExampleState;

    async fn execute(&self, _context: &Context) -> Result<Value> {
        info!("🎉 CompletionNode: Workflow completed successfully");

        // CUSTOMIZE: Add your completion logic
        // - Send success notifications
        // - Log final statistics
        // - Perform cleanup

        Ok(serde_json::json!({
            "workflow_completed": true,
            "completed_at": chrono::Utc::now()
        }))
    }

    async fn post_process(
        &self,
        context: &mut Context,
        result: &Result<Value>,
    ) -> Result<ProcessResult<ExampleState>> {
        match result {
            Ok(value) => {
                // Store completion marker in context
                context.set("workflow_completion", value.clone());

                info!("🏁 Workflow marked as successfully completed");

                // Return success state - this is the final state
                Ok(ProcessResult::new(
                    ExampleState::Success,
                    "Workflow completed successfully".to_string(),
                ))
            }
            Err(e) => {
                error!("❌ Failed to complete workflow: {}", e);
                context.set("error", Value::String(e.to_string()));
                Ok(ProcessResult::new(ExampleState::Failure, e.to_string()))
            }
        }
    }
}

/// Prompt-Based Analysis Node - Demonstrates using YAML prompt templates
///
/// CUSTOMIZE: Use this pattern for LLM-based nodes with complex prompts
///
/// This node demonstrates:
/// - Loading prompts from YAML files
/// - Injecting variables into prompt templates
/// - Calling LLM with rendered prompts
/// - Parsing structured responses
///
/// Benefits of prompt templates:
/// - Separate prompt content from code
/// - Version control your prompts
/// - Reuse prompts across nodes
/// - Easy A/B testing of prompts
#[allow(dead_code)]
pub struct PromptBasedAnalysisNode {
    prompt_file: String,
}

#[allow(dead_code)]
impl PromptBasedAnalysisNode {
    pub fn new(prompt_file: String) -> Self {
        Self { prompt_file }
    }
}

#[async_trait]
impl Node for PromptBasedAnalysisNode {
    type State = ExampleState;

    async fn execute(&self, context: &Context) -> Result<Value> {
        use crate::utils::prompt_template::load_and_render_prompt;
        use crate::utils::call_llm_with_json;
        use std::collections::HashMap;

        info!("🔄 PromptBasedAnalysisNode: Starting execution with prompt: {}", self.prompt_file);

        // STEP 1: Get input data from context
        let text_content = context
            .get("text_to_analyze")
            .ok_or_else(|| anyhow::anyhow!("Missing text_to_analyze in context"))?;

        // STEP 2: Prepare variables for the prompt template
        let mut vars = HashMap::new();
        vars.insert("text_content".to_string(), text_content.clone());

        // Optional: Add focus area if provided
        if let Some(focus) = context.get("focus_area") {
            vars.insert("focus_area".to_string(), focus.clone());
        }

        // STEP 3: Load and render the prompt from YAML template
        let prompt = load_and_render_prompt(&self.prompt_file, &vars)?;

        info!("✅ Rendered prompt from template (length: {} chars)", prompt.len());

        // STEP 4: Call LLM with the rendered prompt
        let (score, summary) = call_llm_with_json(&prompt).await?;

        info!("✅ LLM returned score: {}, summary length: {}", score, summary.len());

        // STEP 5: Return structured result
        Ok(serde_json::json!({
            "analysis_score": score,
            "analysis_summary": summary,
            "prompt_used": self.prompt_file,
            "analyzed_at": chrono::Utc::now()
        }))
    }

    async fn post_process(
        &self,
        context: &mut Context,
        result: &Result<Value>,
    ) -> Result<ProcessResult<ExampleState>> {
        match result {
            Ok(value) => {
                info!("✅ PromptBasedAnalysisNode: Analysis completed successfully");

                // Store analysis result in context
                context.set("analysis_result", value.clone());

                // Extract score for conditional routing
                if let Some(score) = value.get("analysis_score").and_then(|v| v.as_f64()) {
                    context.set("analysis_score", Value::Number(serde_json::Number::from_f64(score).unwrap()));

                    // Example: Route based on score threshold
                    let threshold = context
                        .get("score_threshold")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(7.0);

                    if score >= threshold {
                        info!("✅ Analysis passed threshold: {} >= {}", score, threshold);
                        return Ok(ProcessResult::new(
                            ExampleState::Success,
                            format!("Analysis completed with score {:.2}", score),
                        ));
                    } else {
                        info!("⚠️  Analysis below threshold: {} < {}", score, threshold);
                        return Ok(ProcessResult::new(
                            ExampleState::Failure,
                            format!("Analysis score {:.2} below threshold {:.2}", score, threshold),
                        ));
                    }
                }

                // Default success if no score-based routing
                Ok(ProcessResult::new(
                    ExampleState::Success,
                    "Analysis completed".to_string(),
                ))
            }
            Err(e) => {
                error!("❌ PromptBasedAnalysisNode: Analysis failed: {}", e);
                context.set("error", Value::String(e.to_string()));
                Ok(ProcessResult::new(ExampleState::Failure, e.to_string()))
            }
        }
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_example_node_success() {
        let node = ExampleNode::new();
        let context = Context::new();

        let result = node.execute(&context).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_example_node_post_process() {
        let node = ExampleNode::new();
        let mut context = Context::new();

        let exec_result = Ok(serde_json::json!({"status": "success"}));
        let post_result = node.post_process(&mut context, &exec_result).await;

        assert!(post_result.is_ok());
        assert_eq!(post_result.unwrap().state, ExampleState::Success);
    }
}
