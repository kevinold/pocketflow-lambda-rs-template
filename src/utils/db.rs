use anyhow::{Context, Result};
use sqlx::PgPool;

/// Database connection pool manager
///
/// This utility provides a simple interface for PostgreSQL database operations.
/// It manages a connection pool and provides helper methods for common queries.
///
/// # Example
/// ```rust,no_run
/// use your_project::utils::DatabaseManager;
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
///     let db = DatabaseManager::from_url("postgresql://user:pass@localhost/db").await?;
///     db.test_connection().await?;
///     println!("Connected to database!");
///     Ok(())
/// }
/// ```
#[allow(dead_code)]
pub struct DatabaseManager {
    pool: PgPool,
}

#[allow(dead_code)]
impl DatabaseManager {
    /// Create database manager from connection URL
    ///
    /// # Arguments
    /// * `database_url` - PostgreSQL connection string (e.g., "postgresql://user:pass@host/db")
    ///
    /// # Returns
    /// * `Result<Self>` - DatabaseManager instance or error
    pub async fn from_url(database_url: &str) -> Result<Self> {
        let pool = PgPool::connect(database_url)
            .await
            .context("Failed to connect to PostgreSQL database")?;

        Ok(Self { pool })
    }

    /// Test the database connection
    ///
    /// Executes a simple query to verify connectivity.
    pub async fn test_connection(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .context("Database connection test failed")?;

        tracing::info!("Database connection test successful");
        Ok(())
    }

    /// Get a reference to the connection pool
    ///
    /// Use this to execute custom queries not provided by helper methods.
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Execute a raw SQL query
    ///
    /// # Arguments
    /// * `query` - SQL query string
    ///
    /// # Returns
    /// * `Result<Vec<sqlx::postgres::PgRow>>` - Query results or error
    ///
    /// # Example
    /// ```rust,no_run
    /// let rows = db.execute_query("SELECT * FROM users WHERE id = $1").await?;
    /// ```
    pub async fn execute_query(&self, query: &str) -> Result<Vec<sqlx::postgres::PgRow>> {
        let rows = sqlx::query(query)
            .fetch_all(&self.pool)
            .await
            .context("Failed to execute query")?;

        Ok(rows)
    }
}

/// CUSTOMIZE: Add your domain-specific query methods here
///
/// Example implementation:
/// ```rust,ignore
/// impl DatabaseManager {
///     /// Query users by status
///     pub async fn query_users_by_status(&self, status: &str) -> Result<Vec<User>> {
///         let query = "SELECT * FROM users WHERE status = $1";
///         let rows = sqlx::query(query)
///             .bind(status)
///             .fetch_all(&self.pool)
///             .await
///             .context("Failed to query users")?;
///
///         let mut users = Vec::new();
///         for row in rows {
///             users.push(User {
///                 id: row.try_get("id")?,
///                 name: row.try_get("name")?,
///                 status: row.try_get("status")?,
///             });
///         }
///
///         Ok(users)
///     }
/// }
/// ```

/// Utility functions for database operations
pub mod utils {
    use super::*;

    /// Load SQL query from file
    ///
    /// Useful for keeping complex queries in separate .sql files.
    ///
    /// # Arguments
    /// * `file_path` - Path to SQL file (e.g., "sql-queries/users.sql")
    ///
    /// # Returns
    /// * `Result<String>` - SQL query string or error
    ///
    /// # Example
    /// ```rust,no_run
    /// let query = load_sql_query("sql-queries/complex_query.sql")?;
    /// let rows = db.execute_query(&query).await?;
    /// ```
    #[allow(dead_code)]
    pub fn load_sql_query(file_path: &str) -> Result<String> {
        // Check if file exists first
        if !std::path::Path::new(file_path).exists() {
            return Err(anyhow::anyhow!(
                "SQL file not found: {}. Please ensure the file exists.",
                file_path
            ));
        }

        // Read the file content
        let content = std::fs::read_to_string(file_path)
            .with_context(|| format!("Failed to read SQL file: {}", file_path))?;

        // Validate that the file is not empty
        if content.trim().is_empty() {
            return Err(anyhow::anyhow!(
                "SQL file is empty: {}. Please ensure the file contains a valid SQL query.",
                file_path
            ));
        }

        // Basic validation for SQL content
        let content_lower = content.to_lowercase();
        if !content_lower.contains("select")
            && !content_lower.contains("with")
            && !content_lower.contains("insert")
            && !content_lower.contains("update")
            && !content_lower.contains("delete")
        {
            return Err(anyhow::anyhow!(
                "SQL file does not appear to contain a valid SQL query: {}",
                file_path
            ));
        }

        Ok(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_database_manager_compiles() {
        // This test verifies the code compiles correctly
        // Actual testing would require a running database
        assert!(true);
    }

    #[tokio::test]
    async fn test_load_sql_query_validates() {
        // Test that load_sql_query properly validates file existence
        let result = utils::load_sql_query("nonexistent_file.sql");
        assert!(result.is_err());
    }
}

// Example usage (requires a running PostgreSQL database)
#[cfg(test)]
mod examples {
    use super::*;

    #[tokio::test]
    #[ignore] // Ignored by default - run with --ignored flag when you have a test database
    async fn example_basic_connection() -> Result<()> {
        // CUSTOMIZE: Set your test database URL here
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://localhost/test".to_string());

        let db = DatabaseManager::from_url(&database_url).await?;
        db.test_connection().await?;

        println!("Successfully connected to database!");
        Ok(())
    }

    #[tokio::test]
    #[ignore] // Ignored by default
    async fn example_simple_query() -> Result<()> {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://localhost/test".to_string());

        let db = DatabaseManager::from_url(&database_url).await?;

        // Example query
        let rows = db.execute_query("SELECT 1 as test_value").await?;

        for row in rows {
            let test_value: i32 = row.try_get("test_value")?;
            println!("Test value: {}", test_value);
        }

        Ok(())
    }
}
