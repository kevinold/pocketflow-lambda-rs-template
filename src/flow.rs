use pocketflow_rs::{build_flow, Context, Flow};

use crate::nodes::{ExampleNode, ExampleState};

/// Example flow demonstrating PocketFlow patterns
///
/// CUSTOMIZE: Replace this with your actual flow implementation
///
/// This is a simple example showing how to:
/// 1. Create nodes
/// 2. Connect them with edges
/// 3. Define state transitions
pub fn create_example_flow() -> Flow<ExampleState> {
    // Create your nodes
    let example_node = ExampleNode::new();

    // Build the flow using PocketFlow's build_flow! macro
    let flow = build_flow!(
        start: ("example", example_node),
        nodes: [
            // Add more nodes here
            // ("node_name", node_instance),
        ],
        edges: [
            // Define state transitions between nodes
            // ("from_node", "to_node", State::SomeState),
        ]
    );

    flow
}

/// Create a flow context with default parameters
///
/// CUSTOMIZE: Add your application-specific context initialization
///
/// Following PocketFlow patterns: use Context (shared store) for parameter passing
#[allow(dead_code)]
pub fn create_flow_context() -> Context {
    use std::collections::HashMap;

    let data = HashMap::new();

    // EXAMPLE: Add your context data here
    // data.insert("database_url".to_string(), Value::String("...".to_string()));
    // data.insert("some_parameter".to_string(), Value::Number(serde_json::Number::from(10)));

    Context::from_data(data)
}

/// Add custom parameters to context
///
/// CUSTOMIZE: Create helper functions for your specific parameters
///
/// Example:
/// ```rust
/// pub fn add_user_id(mut context: Context, user_id: String) -> Context {
///     context.set("user_id", serde_json::Value::String(user_id));
///     context
/// }
/// ```
#[allow(dead_code)]
pub fn add_example_parameter(
    mut context: Context,
    value: String,
) -> Context {
    context.set("example_parameter", serde_json::Value::String(value));
    context
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_example_flow() {
        // Test that the flow can be created successfully
        let _flow = create_example_flow();
        assert!(true);
    }

    #[test]
    fn test_create_flow_context() {
        // Test context creation
        let _context = create_flow_context();
        assert!(true);
    }

    #[test]
    fn test_add_example_parameter() {
        // Test parameter addition
        let context = create_flow_context();
        let context = add_example_parameter(context, "test_value".to_string());

        assert_eq!(
            context.get("example_parameter").unwrap().as_str().unwrap(),
            "test_value"
        );
    }
}
