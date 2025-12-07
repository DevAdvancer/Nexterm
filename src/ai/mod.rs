pub mod ollama;
pub mod gemini;
pub mod prompt;
pub mod features;
pub mod sanitizer;

use async_trait::async_trait;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use anyhow::{Context, Result};

use crate::config::settings::{AiConfig, AiProviderType};
use ollama::OllamaClient;
use gemini::GeminiClient;

/// Abstract interface for AI providers
#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn translate_command(&self, nl_text: &str, context: &CommandContext) -> Result<String>;
    async fn explain_command(&self, command: &str, context: &CommandContext) -> Result<String>;
    async fn analyze_error(&self, command: &str, error: &str, exit_code: i32, context: &CommandContext) -> Result<ErrorAnalysis>;
    async fn suggest_completion(&self, partial: &str, context: &CommandContext) -> Result<Vec<String>>;
    async fn assess_danger(&self, command: &str) -> Result<DangerAssessment>;
}

/// Context information for AI requests
#[derive(Debug, Clone)]
pub struct CommandContext {
    pub cwd: PathBuf,
    pub git_branch: Option<String>,
    pub recent_commands: Vec<String>,
    pub env_vars: HashMap<String, String>,
}

impl CommandContext {
    /// Create a new command context
    pub fn new(cwd: PathBuf) -> Self {
        Self {
            cwd,
            git_branch: None,
            recent_commands: Vec::new(),
            env_vars: HashMap::new(),
        }
    }

    /// Create a command context with git branch information
    pub fn with_git_branch(mut self, branch: Option<String>) -> Self {
        self.git_branch = branch;
        self
    }

    /// Create a command context with recent commands
    pub fn with_recent_commands(mut self, commands: Vec<String>) -> Self {
        self.recent_commands = commands;
        self
    }

    /// Create a command context with environment variables
    pub fn with_env_vars(mut self, env_vars: HashMap<String, String>) -> Self {
        self.env_vars = env_vars;
        self
    }
}

/// Error analysis response from AI
#[derive(Debug, Clone, PartialEq)]
pub struct ErrorAnalysis {
    pub explanation: String,
    pub suggested_fix: Option<String>,
    pub related_docs: Vec<String>,
}

impl ErrorAnalysis {
    /// Create a new error analysis
    pub fn new(explanation: String) -> Self {
        Self {
            explanation,
            suggested_fix: None,
            related_docs: Vec::new(),
        }
    }

    /// Add a suggested fix
    pub fn with_suggested_fix(mut self, fix: String) -> Self {
        self.suggested_fix = Some(fix);
        self
    }

    /// Add related documentation links
    pub fn with_related_docs(mut self, docs: Vec<String>) -> Self {
        self.related_docs = docs;
        self
    }
}

/// Danger assessment response from AI
#[derive(Debug, Clone, PartialEq)]
pub struct DangerAssessment {
    pub is_dangerous: bool,
    pub risk_level: RiskLevel,
    pub consequences: Vec<String>,
    pub safer_alternative: Option<String>,
}

impl DangerAssessment {
    /// Create a new danger assessment
    pub fn new(is_dangerous: bool, risk_level: RiskLevel) -> Self {
        Self {
            is_dangerous,
            risk_level,
            consequences: Vec::new(),
            safer_alternative: None,
        }
    }

    /// Create a safe assessment
    pub fn safe() -> Self {
        Self::new(false, RiskLevel::Safe)
    }

    /// Add consequences
    pub fn with_consequences(mut self, consequences: Vec<String>) -> Self {
        self.consequences = consequences;
        self
    }

    /// Add a safer alternative
    pub fn with_safer_alternative(mut self, alternative: String) -> Self {
        self.safer_alternative = Some(alternative);
        self
    }
}

/// Risk level for dangerous commands
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskLevel {
    Safe,
    Low,
    Medium,
    High,
    Critical,
}

impl RiskLevel {
    /// Check if the risk level is dangerous (Medium or higher)
    pub fn is_dangerous(&self) -> bool {
        matches!(self, RiskLevel::Medium | RiskLevel::High | RiskLevel::Critical)
    }

    /// Get a human-readable description of the risk level
    pub fn description(&self) -> &'static str {
        match self {
            RiskLevel::Safe => "Safe",
            RiskLevel::Low => "Low Risk",
            RiskLevel::Medium => "Medium Risk",
            RiskLevel::High => "High Risk",
            RiskLevel::Critical => "Critical Risk",
        }
    }
}

/// Create an AI provider based on configuration
///
/// This factory function instantiates the appropriate AI provider (Ollama or Gemini)
/// based on the configuration settings. It returns an Arc-wrapped trait object
/// that can be shared across multiple components.
///
/// # Arguments
///
/// * `config` - AI configuration containing provider type, model, and credentials
///
/// # Returns
///
/// Returns an `Arc<dyn AiProvider>` that can be used across the application.
///
/// # Errors
///
/// Returns an error if:
/// - Ollama is selected but no API URL is provided
/// - Gemini is selected but no API key is provided
/// - The configuration is invalid
///
/// # Examples
///
/// ```no_run
/// use nexterm::ai::create_ai_provider;
/// use nexterm::config::settings::{AiConfig, AiProviderType};
///
/// let config = AiConfig {
///     provider: AiProviderType::Ollama,
///     model: "gemma2:2b".to_string(),
///     api_url: Some("http://localhost:11434".to_string()),
///     api_key: None,
///     timeout_seconds: 10,
/// };
///
/// let provider = create_ai_provider(&config).unwrap();
/// ```
pub fn create_ai_provider(config: &AiConfig) -> Result<Arc<dyn AiProvider>> {
    match config.provider {
        AiProviderType::Ollama => {
            let api_url = config.api_url.as_ref()
                .context("Ollama provider requires api_url to be set")?;

            let client = OllamaClient::new(
                api_url.clone(),
                config.model.clone(),
            );

            Ok(Arc::new(client))
        }
        AiProviderType::Gemini => {
            let api_key = config.api_key.as_ref()
                .context("Gemini provider requires api_key to be set")?;

            let client = GeminiClient::new(
                api_key.clone(),
                config.model.clone(),
            );

            Ok(Arc::new(client))
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_context_creation() {
        let cwd = PathBuf::from("/home/user");
        let context = CommandContext::new(cwd.clone());

        assert_eq!(context.cwd, cwd);
        assert_eq!(context.git_branch, None);
        assert!(context.recent_commands.is_empty());
        assert!(context.env_vars.is_empty());
    }

    #[test]
    fn test_command_context_builder() {
        let cwd = PathBuf::from("/home/user");
        let mut env_vars = HashMap::new();
        env_vars.insert("PATH".to_string(), "/usr/bin".to_string());

        let context = CommandContext::new(cwd.clone())
            .with_git_branch(Some("main".to_string()))
            .with_recent_commands(vec!["ls".to_string(), "pwd".to_string()])
            .with_env_vars(env_vars.clone());

        assert_eq!(context.cwd, cwd);
        assert_eq!(context.git_branch, Some("main".to_string()));
        assert_eq!(context.recent_commands.len(), 2);
        assert_eq!(context.env_vars.len(), 1);
    }

    #[test]
    fn test_error_analysis_creation() {
        let analysis = ErrorAnalysis::new("Command failed".to_string());

        assert_eq!(analysis.explanation, "Command failed");
        assert_eq!(analysis.suggested_fix, None);
        assert!(analysis.related_docs.is_empty());
    }

    #[test]
    fn test_error_analysis_builder() {
        let analysis = ErrorAnalysis::new("Command failed".to_string())
            .with_suggested_fix("Try using sudo".to_string())
            .with_related_docs(vec!["https://docs.example.com".to_string()]);

        assert_eq!(analysis.explanation, "Command failed");
        assert_eq!(analysis.suggested_fix, Some("Try using sudo".to_string()));
        assert_eq!(analysis.related_docs.len(), 1);
    }

    #[test]
    fn test_danger_assessment_creation() {
        let assessment = DangerAssessment::new(true, RiskLevel::High);

        assert!(assessment.is_dangerous);
        assert_eq!(assessment.risk_level, RiskLevel::High);
        assert!(assessment.consequences.is_empty());
        assert_eq!(assessment.safer_alternative, None);
    }

    #[test]
    fn test_danger_assessment_safe() {
        let assessment = DangerAssessment::safe();

        assert!(!assessment.is_dangerous);
        assert_eq!(assessment.risk_level, RiskLevel::Safe);
    }

    #[test]
    fn test_danger_assessment_builder() {
        let assessment = DangerAssessment::new(true, RiskLevel::Critical)
            .with_consequences(vec!["Data loss".to_string(), "System damage".to_string()])
            .with_safer_alternative("Use rm -i instead".to_string());

        assert!(assessment.is_dangerous);
        assert_eq!(assessment.risk_level, RiskLevel::Critical);
        assert_eq!(assessment.consequences.len(), 2);
        assert_eq!(assessment.safer_alternative, Some("Use rm -i instead".to_string()));
    }

    #[test]
    fn test_risk_level_is_dangerous() {
        assert!(!RiskLevel::Safe.is_dangerous());
        assert!(!RiskLevel::Low.is_dangerous());
        assert!(RiskLevel::Medium.is_dangerous());
        assert!(RiskLevel::High.is_dangerous());
        assert!(RiskLevel::Critical.is_dangerous());
    }

    #[test]
    fn test_risk_level_description() {
        assert_eq!(RiskLevel::Safe.description(), "Safe");
        assert_eq!(RiskLevel::Low.description(), "Low Risk");
        assert_eq!(RiskLevel::Medium.description(), "Medium Risk");
        assert_eq!(RiskLevel::High.description(), "High Risk");
        assert_eq!(RiskLevel::Critical.description(), "Critical Risk");
    }

    #[test]
    fn test_create_ollama_provider() {
        use crate::config::settings::{AiConfig, AiProviderType};

        let config = AiConfig {
            provider: AiProviderType::Ollama,
            model: "gemma2:2b".to_string(),
            api_url: Some("http://localhost:11434".to_string()),
            api_key: None,
            timeout_seconds: 10,
        };

        let result = create_ai_provider(&config);
        assert!(result.is_ok());

        let provider = result.unwrap();
        // Verify we got a provider (we can't easily test the type without downcasting)
        assert!(Arc::strong_count(&provider) == 1);
    }

    #[test]
    fn test_create_gemini_provider() {
        use crate::config::settings::{AiConfig, AiProviderType};

        let config = AiConfig {
            provider: AiProviderType::Gemini,
            model: "gemini-pro".to_string(),
            api_url: None,
            api_key: Some("test-api-key".to_string()),
            timeout_seconds: 10,
        };

        let result = create_ai_provider(&config);
        assert!(result.is_ok());

        let provider = result.unwrap();
        assert!(Arc::strong_count(&provider) == 1);
    }

    #[test]
    fn test_create_ollama_provider_missing_url() {
        use crate::config::settings::{AiConfig, AiProviderType};

        let config = AiConfig {
            provider: AiProviderType::Ollama,
            model: "gemma2:2b".to_string(),
            api_url: None, // Missing API URL
            api_key: None,
            timeout_seconds: 10,
        };

        let result = create_ai_provider(&config);
        assert!(result.is_err());

        if let Err(err) = result {
            assert!(err.to_string().contains("api_url"));
        }
    }

    #[test]
    fn test_create_gemini_provider_missing_key() {
        use crate::config::settings::{AiConfig, AiProviderType};

        let config = AiConfig {
            provider: AiProviderType::Gemini,
            model: "gemini-pro".to_string(),
            api_url: None,
            api_key: None, // Missing API key
            timeout_seconds: 10,
        };

        let result = create_ai_provider(&config);
        assert!(result.is_err());

        if let Err(err) = result {
            assert!(err.to_string().contains("api_key"));
        }
    }

    #[test]
    fn test_create_provider_with_custom_model() {
        use crate::config::settings::{AiConfig, AiProviderType};

        // Test Ollama with custom model
        let ollama_config = AiConfig {
            provider: AiProviderType::Ollama,
            model: "codellama".to_string(),
            api_url: Some("http://localhost:11434".to_string()),
            api_key: None,
            timeout_seconds: 10,
        };

        let result = create_ai_provider(&ollama_config);
        assert!(result.is_ok());

        // Test Gemini with custom model
        let gemini_config = AiConfig {
            provider: AiProviderType::Gemini,
            model: "gemini-pro-vision".to_string(),
            api_url: None,
            api_key: Some("test-key".to_string()),
            timeout_seconds: 10,
        };

        let result = create_ai_provider(&gemini_config);
        assert!(result.is_ok());
    }

    #[test]
    fn test_provider_can_be_shared() {
        use crate::config::settings::{AiConfig, AiProviderType};

        let config = AiConfig {
            provider: AiProviderType::Ollama,
            model: "gemma2:2b".to_string(),
            api_url: Some("http://localhost:11434".to_string()),
            api_key: None,
            timeout_seconds: 10,
        };

        let provider = create_ai_provider(&config).unwrap();

        // Clone the Arc to simulate sharing across components
        let provider_clone = Arc::clone(&provider);

        // Both should point to the same provider
        assert_eq!(Arc::strong_count(&provider), 2);
        assert_eq!(Arc::strong_count(&provider_clone), 2);
    }

    #[test]
    fn test_create_provider_with_different_timeouts() {
        use crate::config::settings::{AiConfig, AiProviderType};

        // Test with short timeout
        let config_short = AiConfig {
            provider: AiProviderType::Ollama,
            model: "gemma2:2b".to_string(),
            api_url: Some("http://localhost:11434".to_string()),
            api_key: None,
            timeout_seconds: 5,
        };

        let result = create_ai_provider(&config_short);
        assert!(result.is_ok());

        // Test with long timeout
        let config_long = AiConfig {
            provider: AiProviderType::Ollama,
            model: "gemma2:2b".to_string(),
            api_url: Some("http://localhost:11434".to_string()),
            api_key: None,
            timeout_seconds: 30,
        };

        let result = create_ai_provider(&config_long);
        assert!(result.is_ok());
    }
}
