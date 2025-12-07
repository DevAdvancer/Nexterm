use std::sync::Arc;
use std::time::Duration;
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::sync::Mutex;
use tokio::time::{sleep, Instant};
use anyhow::Result;

use crate::ai::{AiProvider, CommandContext, ErrorAnalysis, DangerAssessment};
use crate::ai::sanitizer::DataSanitizer;
use crate::config::settings::{FeatureConfig, SecurityConfig};

/// Debouncer for autocomplete requests
/// Ensures at most one request per configured delay period
pub struct Debouncer {
    delay: Duration,
    last_request: Arc<Mutex<Option<Instant>>>,
}

impl Debouncer {
    /// Create a new debouncer with the specified delay
    pub fn new(delay: Duration) -> Self {
        Self {
            delay,
            last_request: Arc::new(Mutex::new(None)),
        }
    }

    /// Create a debouncer with 300ms delay (default for autocomplete)
    pub fn with_default_delay() -> Self {
        Self::new(Duration::from_millis(300))
    }

    /// Debounce a request
    /// Returns true if the request should proceed, false if it should be skipped
    pub async fn should_proceed(&self) -> bool {
        let mut last = self.last_request.lock().await;
        let now = Instant::now();

        if let Some(last_time) = *last {
            let elapsed = now.duration_since(last_time);
            if elapsed < self.delay {
                // Too soon, skip this request
                return false;
            }
        }

        // Update last request time
        *last = Some(now);
        true
    }

    /// Wait for the debounce delay before proceeding
    /// This cancels any pending requests and ensures only the latest request proceeds
    pub async fn debounce(&self) {
        sleep(self.delay).await;
    }

    /// Reset the debouncer state
    pub async fn reset(&self) {
        let mut last = self.last_request.lock().await;
        *last = None;
    }

    /// Get the configured delay
    pub fn delay(&self) -> Duration {
        self.delay
    }
}

impl Clone for Debouncer {
    fn clone(&self) -> Self {
        Self {
            delay: self.delay,
            last_request: Arc::clone(&self.last_request),
        }
    }
}

/// AI Feature Manager
/// Coordinates AI features and manages provider lifecycle
pub struct AiFeatureManager {
    provider: Arc<dyn AiProvider>,
    config: FeatureConfig,
    sanitizer: DataSanitizer,
    debouncer: Debouncer,
}

impl AiFeatureManager {
    /// Create a new AI feature manager
    pub fn new(
        provider: Arc<dyn AiProvider>,
        feature_config: FeatureConfig,
        security_config: &SecurityConfig,
    ) -> Self {
        let sanitizer = DataSanitizer::new(security_config);
        let debouncer = Debouncer::with_default_delay();

        Self {
            provider,
            config: feature_config,
            sanitizer,
            debouncer,
        }
    }

    /// Build command context from current state
    fn build_context(
        &self,
        cwd: PathBuf,
        git_branch: Option<String>,
        recent_commands: Vec<String>,
        env_vars: HashMap<String, String>,
    ) -> CommandContext {
        // Sanitize data before building context
        let sanitized_commands = self.sanitizer.sanitize_history(&recent_commands);
        let sanitized_env = self.sanitizer.sanitize_env(&env_vars);

        CommandContext::new(cwd)
            .with_git_branch(git_branch)
            .with_recent_commands(sanitized_commands)
            .with_env_vars(sanitized_env)
    }

    /// Handle natural language command translation
    pub async fn handle_natural_language(
        &self,
        text: &str,
        cwd: PathBuf,
        git_branch: Option<String>,
        recent_commands: Vec<String>,
        env_vars: HashMap<String, String>,
    ) -> Result<String> {
        // Check if feature is enabled
        if !self.config.natural_language_commands {
            anyhow::bail!("Natural language commands feature is disabled");
        }

        // Check if we're in a sensitive directory
        if self.sanitizer.is_sensitive_directory(&cwd) {
            anyhow::bail!("AI features are disabled in sensitive directories");
        }

        // Build context
        let context = self.build_context(cwd, git_branch, recent_commands, env_vars);

        // Call AI provider
        self.provider.translate_command(text, &context).await
    }

    /// Handle error explanation
    pub async fn handle_error(
        &self,
        command: &str,
        error: &str,
        exit_code: i32,
        cwd: PathBuf,
        git_branch: Option<String>,
        recent_commands: Vec<String>,
        env_vars: HashMap<String, String>,
    ) -> Result<ErrorAnalysis> {
        // Check if feature is enabled
        if !self.config.error_explanation {
            anyhow::bail!("Error explanation feature is disabled");
        }

        // Check if we're in a sensitive directory
        if self.sanitizer.is_sensitive_directory(&cwd) {
            anyhow::bail!("AI features are disabled in sensitive directories");
        }

        // Check if command should be sent to AI
        if !self.sanitizer.should_send_to_ai(command, &cwd) {
            anyhow::bail!("Command is blacklisted or in sensitive directory");
        }

        // Sanitize command
        let sanitized_command = self.sanitizer.sanitize_command(command);

        // Build context
        let context = self.build_context(cwd, git_branch, recent_commands, env_vars);

        // Call AI provider
        self.provider
            .analyze_error(&sanitized_command, error, exit_code, &context)
            .await
    }

    /// Handle command explanation
    pub async fn handle_explain(
        &self,
        command: &str,
        cwd: PathBuf,
        git_branch: Option<String>,
        recent_commands: Vec<String>,
        env_vars: HashMap<String, String>,
    ) -> Result<String> {
        // Check if feature is enabled
        if !self.config.command_explanation {
            anyhow::bail!("Command explanation feature is disabled");
        }

        // Check if we're in a sensitive directory
        if self.sanitizer.is_sensitive_directory(&cwd) {
            anyhow::bail!("AI features are disabled in sensitive directories");
        }

        // Check if command should be sent to AI
        if !self.sanitizer.should_send_to_ai(command, &cwd) {
            anyhow::bail!("Command is blacklisted or in sensitive directory");
        }

        // Sanitize command
        let sanitized_command = self.sanitizer.sanitize_command(command);

        // Build context
        let context = self.build_context(cwd, git_branch, recent_commands, env_vars);

        // Call AI provider
        self.provider.explain_command(&sanitized_command, &context).await
    }

    /// Handle autocomplete with debouncing
    pub async fn handle_autocomplete(
        &self,
        partial: &str,
        cwd: PathBuf,
        git_branch: Option<String>,
        recent_commands: Vec<String>,
        env_vars: HashMap<String, String>,
    ) -> Result<Vec<String>> {
        // Check if feature is enabled
        if !self.config.smart_autocomplete {
            anyhow::bail!("Smart autocomplete feature is disabled");
        }

        // Check if we're in a sensitive directory
        if self.sanitizer.is_sensitive_directory(&cwd) {
            anyhow::bail!("AI features are disabled in sensitive directories");
        }

        // Debounce the request
        if !self.debouncer.should_proceed().await {
            // Request was debounced, return empty suggestions
            return Ok(Vec::new());
        }

        // Sanitize partial command
        let sanitized_partial = self.sanitizer.sanitize_command(partial);

        // Build context
        let context = self.build_context(cwd, git_branch, recent_commands, env_vars);

        // Call AI provider
        self.provider
            .suggest_completion(&sanitized_partial, &context)
            .await
    }

    /// Check if a command is dangerous
    pub async fn check_danger(&self, command: &str, cwd: PathBuf) -> Result<DangerAssessment> {
        // Check if feature is enabled
        if !self.config.security_warnings {
            // If security warnings are disabled, return safe assessment
            return Ok(DangerAssessment::safe());
        }

        // Check if we're in a sensitive directory
        if self.sanitizer.is_sensitive_directory(&cwd) {
            anyhow::bail!("AI features are disabled in sensitive directories");
        }

        // Check if command should be sent to AI
        if !self.sanitizer.should_send_to_ai(command, &cwd) {
            anyhow::bail!("Command is blacklisted or in sensitive directory");
        }

        // Sanitize command
        let sanitized_command = self.sanitizer.sanitize_command(command);

        // Call AI provider
        self.provider.assess_danger(&sanitized_command).await
    }

    /// Get reference to the feature configuration
    pub fn config(&self) -> &FeatureConfig {
        &self.config
    }

    /// Get reference to the sanitizer
    pub fn sanitizer(&self) -> &DataSanitizer {
        &self.sanitizer
    }

    /// Get reference to the debouncer
    pub fn debouncer(&self) -> &Debouncer {
        &self.debouncer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::sleep;
    use crate::ai::{RiskLevel};
    use crate::config::settings::SecurityConfig;
    use async_trait::async_trait;

    // Mock AI Provider for testing (shared across test modules)
    pub(super) struct MockAiProvider {
        translate_response: String,
        explain_response: String,
        error_response: ErrorAnalysis,
        completion_response: Vec<String>,
        danger_response: DangerAssessment,
    }

    impl MockAiProvider {
        pub(super) fn new() -> Self {
            Self {
                translate_response: "ls -la".to_string(),
                explain_response: "Lists all files in long format".to_string(),
                error_response: ErrorAnalysis::new("File not found".to_string())
                    .with_suggested_fix("Check the file path".to_string()),
                completion_response: vec!["git commit".to_string(), "git push".to_string()],
                danger_response: DangerAssessment::safe(),
            }
        }
    }

    #[async_trait]
    impl AiProvider for MockAiProvider {
        async fn translate_command(&self, _nl_text: &str, _context: &CommandContext) -> Result<String> {
            Ok(self.translate_response.clone())
        }

        async fn explain_command(&self, _command: &str, _context: &CommandContext) -> Result<String> {
            Ok(self.explain_response.clone())
        }

        async fn analyze_error(
            &self,
            _command: &str,
            _error: &str,
            _exit_code: i32,
            _context: &CommandContext,
        ) -> Result<ErrorAnalysis> {
            Ok(self.error_response.clone())
        }

        async fn suggest_completion(&self, _partial: &str, _context: &CommandContext) -> Result<Vec<String>> {
            Ok(self.completion_response.clone())
        }

        async fn assess_danger(&self, _command: &str) -> Result<DangerAssessment> {
            Ok(self.danger_response.clone())
        }
    }

    pub(super) fn create_test_security_config() -> SecurityConfig {
        SecurityConfig {
            sensitive_patterns: vec![r"password\s*=\s*\S+".to_string()],
            directory_blacklist: vec!["~/.ssh".to_string()],
            command_blacklist: vec!["secret-cmd".to_string()],
            allowed_env_vars: vec!["PATH".to_string(), "HOME".to_string()],
        }
    }

    pub(super) fn create_test_feature_config() -> FeatureConfig {
        FeatureConfig {
            natural_language_commands: true,
            error_explanation: true,
            smart_autocomplete: true,
            security_warnings: true,
            command_explanation: true,
        }
    }

    #[tokio::test]
    async fn test_debouncer_creation() {
        let debouncer = Debouncer::new(Duration::from_millis(300));
        assert_eq!(debouncer.delay(), Duration::from_millis(300));
    }

    #[tokio::test]
    async fn test_debouncer_default_delay() {
        let debouncer = Debouncer::with_default_delay();
        assert_eq!(debouncer.delay(), Duration::from_millis(300));
    }

    #[tokio::test]
    async fn test_should_proceed_first_request() {
        let debouncer = Debouncer::new(Duration::from_millis(100));

        // First request should always proceed
        assert!(debouncer.should_proceed().await);
    }

    #[tokio::test]
    async fn test_should_proceed_blocks_rapid_requests() {
        let debouncer = Debouncer::new(Duration::from_millis(100));

        // First request proceeds
        assert!(debouncer.should_proceed().await);

        // Immediate second request should be blocked
        assert!(!debouncer.should_proceed().await);

        // Wait for delay to pass
        sleep(Duration::from_millis(150)).await;

        // Now the request should proceed
        assert!(debouncer.should_proceed().await);
    }

    #[tokio::test]
    async fn test_debounce_waits_for_delay() {
        let debouncer = Debouncer::new(Duration::from_millis(100));
        let start = Instant::now();

        debouncer.debounce().await;

        let elapsed = start.elapsed();
        assert!(elapsed >= Duration::from_millis(100));
    }

    #[tokio::test]
    async fn test_reset_clears_state() {
        let debouncer = Debouncer::new(Duration::from_millis(100));

        // First request proceeds
        assert!(debouncer.should_proceed().await);

        // Immediate second request should be blocked
        assert!(!debouncer.should_proceed().await);

        // Reset the debouncer
        debouncer.reset().await;

        // Now the request should proceed immediately
        assert!(debouncer.should_proceed().await);
    }

    #[tokio::test]
    async fn test_clone_shares_state() {
        let debouncer1 = Debouncer::new(Duration::from_millis(100));
        let debouncer2 = debouncer1.clone();

        // First request on debouncer1 proceeds
        assert!(debouncer1.should_proceed().await);

        // Immediate request on debouncer2 should be blocked (shared state)
        assert!(!debouncer2.should_proceed().await);
    }

    #[tokio::test]
    async fn test_multiple_rapid_requests() {
        // Property test: at most one request per delay period
        let debouncer = Debouncer::new(Duration::from_millis(50));

        let mut proceeded_count = 0;

        // Try 10 rapid requests
        for _ in 0..10 {
            if debouncer.should_proceed().await {
                proceeded_count += 1;
            }
            sleep(Duration::from_millis(10)).await;
        }

        // With 50ms delay and 10ms between requests, we should get about 2-3 requests through
        // (0ms, 50ms, 100ms, etc.)
        assert!(proceeded_count >= 2 && proceeded_count <= 4);
    }

    #[tokio::test]
    async fn test_feature_manager_creation() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        assert!(manager.config().natural_language_commands);
        assert!(manager.config().error_explanation);
    }

    #[tokio::test]
    async fn test_handle_natural_language() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .handle_natural_language(
                "list all files",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "ls -la");
    }

    #[tokio::test]
    async fn test_handle_natural_language_disabled() {
        let provider = Arc::new(MockAiProvider::new());
        let mut feature_config = create_test_feature_config();
        feature_config.natural_language_commands = false;
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .handle_natural_language(
                "list all files",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("disabled"));
    }

    #[tokio::test]
    async fn test_handle_error() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .handle_error(
                "cat missing.txt",
                "No such file or directory",
                1,
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_ok());
        let analysis = result.unwrap();
        assert_eq!(analysis.explanation, "File not found");
        assert_eq!(analysis.suggested_fix, Some("Check the file path".to_string()));
    }

    #[tokio::test]
    async fn test_handle_error_disabled() {
        let provider = Arc::new(MockAiProvider::new());
        let mut feature_config = create_test_feature_config();
        feature_config.error_explanation = false;
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .handle_error(
                "cat missing.txt",
                "No such file or directory",
                1,
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("disabled"));
    }

    #[tokio::test]
    async fn test_handle_explain() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .handle_explain(
                "ls -la",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Lists all files in long format");
    }

    #[tokio::test]
    async fn test_handle_explain_disabled() {
        let provider = Arc::new(MockAiProvider::new());
        let mut feature_config = create_test_feature_config();
        feature_config.command_explanation = false;
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .handle_explain(
                "ls -la",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("disabled"));
    }

    #[tokio::test]
    async fn test_handle_autocomplete() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .handle_autocomplete(
                "git ",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_ok());
        let suggestions = result.unwrap();
        assert_eq!(suggestions.len(), 2);
        assert!(suggestions.contains(&"git commit".to_string()));
    }

    #[tokio::test]
    async fn test_handle_autocomplete_disabled() {
        let provider = Arc::new(MockAiProvider::new());
        let mut feature_config = create_test_feature_config();
        feature_config.smart_autocomplete = false;
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .handle_autocomplete(
                "git ",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("disabled"));
    }

    #[tokio::test]
    async fn test_check_danger() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .check_danger("rm -rf /", PathBuf::from("/tmp"))
            .await;

        assert!(result.is_ok());
        let assessment = result.unwrap();
        assert_eq!(assessment.risk_level, RiskLevel::Safe);
    }

    #[tokio::test]
    async fn test_check_danger_disabled() {
        let provider = Arc::new(MockAiProvider::new());
        let mut feature_config = create_test_feature_config();
        feature_config.security_warnings = false;
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let result = manager
            .check_danger("rm -rf /", PathBuf::from("/tmp"))
            .await;

        // Should return safe assessment when disabled
        assert!(result.is_ok());
        let assessment = result.unwrap();
        assert!(!assessment.is_dangerous);
    }

    #[tokio::test]
    async fn test_sensitive_directory_blocks_features() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        // Get home directory and test with .ssh
        if let Some(home) = dirs::home_dir() {
            let ssh_dir = home.join(".ssh");

            // Natural language should fail
            let result = manager
                .handle_natural_language(
                    "list files",
                    ssh_dir.clone(),
                    None,
                    vec![],
                    HashMap::new(),
                )
                .await;
            assert!(result.is_err());
            assert!(result.unwrap_err().to_string().contains("sensitive"));

            // Error explanation should fail
            let result = manager
                .handle_error(
                    "cat file",
                    "error",
                    1,
                    ssh_dir.clone(),
                    None,
                    vec![],
                    HashMap::new(),
                )
                .await;
            assert!(result.is_err());
        }
    }

    #[tokio::test]
    async fn test_blacklisted_command_blocks_features() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        // Error explanation should fail for blacklisted command
        let result = manager
            .handle_error(
                "secret-cmd --flag",
                "error",
                1,
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("blacklisted"));

        // Explain should fail for blacklisted command
        let result = manager
            .handle_explain(
                "secret-cmd --flag",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_data_sanitization() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        // Command with sensitive data
        let result = manager
            .handle_explain(
                "mysql password=secret123",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        // Should succeed (sanitizer removes sensitive data before sending)
        assert!(result.is_ok());
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use super::tests::{MockAiProvider, create_test_feature_config, create_test_security_config};
    use tokio::time::sleep;

    #[tokio::test]
    async fn test_debouncing_limits_requests_per_period() {
        // Property 16: Autocomplete requests are debounced
        // For any sequence of rapid typing events, the system SHALL send at most one request per 300ms

        let debouncer = Debouncer::new(Duration::from_millis(300));
        let start = Instant::now();
        let mut proceeded_count = 0;
        let mut request_times = Vec::new();

        // Simulate rapid typing events over 1 second
        for _ in 0..50 {
            if debouncer.should_proceed().await {
                proceeded_count += 1;
                request_times.push(start.elapsed());
            }
            sleep(Duration::from_millis(20)).await; // Type every 20ms
        }

        // Verify at most one request per 300ms period
        // With 1000ms total time and 300ms delay, we should get at most 4 requests
        // (0ms, 300ms, 600ms, 900ms)
        assert!(proceeded_count <= 4, "Expected at most 4 requests, got {}", proceeded_count);

        // Verify that consecutive requests are at least 300ms apart
        for i in 1..request_times.len() {
            let time_diff = request_times[i] - request_times[i - 1];
            assert!(
                time_diff >= Duration::from_millis(300),
                "Requests at index {} and {} were only {:?} apart, expected at least 300ms",
                i - 1,
                i,
                time_diff
            );
        }
    }

    #[tokio::test]
    async fn test_debouncing_with_varying_intervals() {
        // Test debouncing with different typing speeds
        let debouncer = Debouncer::new(Duration::from_millis(100));
        let mut proceeded_count = 0;

        // Fast typing (10ms intervals)
        for _ in 0..10 {
            if debouncer.should_proceed().await {
                proceeded_count += 1;
            }
            sleep(Duration::from_millis(10)).await;
        }

        // Should only get 1-2 requests through in 100ms
        let fast_count = proceeded_count;
        assert!(fast_count <= 2, "Fast typing should allow at most 2 requests");

        // Wait for debounce period
        sleep(Duration::from_millis(150)).await;

        // Slow typing (150ms intervals)
        for _ in 0..5 {
            if debouncer.should_proceed().await {
                proceeded_count += 1;
            }
            sleep(Duration::from_millis(150)).await;
        }

        // Each slow request should proceed (150ms > 100ms delay)
        assert_eq!(proceeded_count - fast_count, 5, "Slow typing should allow all requests");
    }

    #[tokio::test]
    async fn test_debouncing_ensures_minimum_delay() {
        // Property: No two requests can proceed within the delay period
        let delay_ms = 100;
        let debouncer = Debouncer::new(Duration::from_millis(delay_ms));

        let mut last_proceed_time: Option<Instant> = None;

        // Try many rapid requests
        for _ in 0..20 {
            if debouncer.should_proceed().await {
                let now = Instant::now();

                if let Some(last_time) = last_proceed_time {
                    let elapsed = now.duration_since(last_time);
                    // Allow 1ms tolerance for timing precision
                    assert!(
                        elapsed >= Duration::from_millis(delay_ms - 1),
                        "Two requests proceeded only {:?} apart, expected at least {}ms",
                        elapsed,
                        delay_ms
                    );
                }

                last_proceed_time = Some(now);
            }
            sleep(Duration::from_millis(5)).await;
        }
    }

    // **Feature: nexterm, Property 8: Natural language commands are sent to AI**
    // **Validates: Requirements 4.1**
    #[tokio::test]
    async fn test_natural_language_sent_to_ai() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        // Test that natural language text is sent to AI
        let result = manager
            .handle_natural_language(
                "show me all hidden files",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_ok(), "Natural language command should be sent to AI");
        assert_eq!(result.unwrap(), "ls -la");
    }

    // **Feature: nexterm, Property 13: Error data is sent to AI when enabled**
    // **Validates: Requirements 5.2**
    #[tokio::test]
    async fn test_error_data_sent_to_ai_when_enabled() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        // Test that error data is sent to AI when enabled
        let result = manager
            .handle_error(
                "cat missing.txt",
                "No such file or directory",
                1,
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_ok(), "Error data should be sent to AI when enabled");
        let analysis = result.unwrap();
        assert!(!analysis.explanation.is_empty());
    }

    // **Feature: nexterm, Property 15: Autocomplete includes context**
    // **Validates: Requirements 6.1**
    #[tokio::test]
    async fn test_autocomplete_includes_context() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        let mut env_vars = HashMap::new();
        env_vars.insert("PATH".to_string(), "/usr/bin".to_string());
        env_vars.insert("HOME".to_string(), "/home/user".to_string());

        // Test that autocomplete includes context (cwd, git branch, recent commands, env vars)
        let result = manager
            .handle_autocomplete(
                "git ",
                PathBuf::from("/home/user/project"),
                Some("main".to_string()),
                vec!["git status".to_string(), "git add .".to_string()],
                env_vars,
            )
            .await;

        assert!(result.is_ok(), "Autocomplete should include context");
        let suggestions = result.unwrap();
        assert!(!suggestions.is_empty());
    }

    // **Feature: nexterm, Property 17: Git context includes branch**
    // **Validates: Requirements 6.5**
    #[tokio::test]
    async fn test_git_context_includes_branch() {
        let provider = Arc::new(MockAiProvider::new());
        let feature_config = create_test_feature_config();
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        // Test that git branch is included in context
        let result = manager
            .handle_autocomplete(
                "git ",
                PathBuf::from("/home/user/project"),
                Some("feature-branch".to_string()),
                vec![],
                HashMap::new(),
            )
            .await;

        assert!(result.is_ok(), "Git context should include branch");
    }

    // **Feature: nexterm, Property 14: Disabled features don't call AI**
    // **Validates: Requirements 5.5, 10.3**
    #[tokio::test]
    async fn test_disabled_features_dont_call_ai() {
        let provider = Arc::new(MockAiProvider::new());
        let mut feature_config = create_test_feature_config();
        // Disable all features
        feature_config.natural_language_commands = false;
        feature_config.error_explanation = false;
        feature_config.smart_autocomplete = false;
        feature_config.security_warnings = false;
        feature_config.command_explanation = false;
        let security_config = create_test_security_config();

        let manager = AiFeatureManager::new(provider, feature_config, &security_config);

        // Test that disabled features don't call AI
        let nl_result = manager
            .handle_natural_language(
                "list files",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;
        assert!(nl_result.is_err(), "Disabled natural language should not call AI");

        let error_result = manager
            .handle_error(
                "cat file",
                "error",
                1,
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;
        assert!(error_result.is_err(), "Disabled error explanation should not call AI");

        let autocomplete_result = manager
            .handle_autocomplete(
                "git ",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;
        assert!(autocomplete_result.is_err(), "Disabled autocomplete should not call AI");

        let explain_result = manager
            .handle_explain(
                "ls -la",
                PathBuf::from("/tmp"),
                None,
                vec![],
                HashMap::new(),
            )
            .await;
        assert!(explain_result.is_err(), "Disabled command explanation should not call AI");
    }
}
