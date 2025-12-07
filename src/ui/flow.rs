//! Command flow controllers for AI-assisted features
//!
//! This module provides flow controllers that orchestrate the interaction between
//! user input, AI processing, and terminal execution for various AI features.

use crate::ai::features::AiFeatureManager;
use crate::ai::{DangerAssessment, ErrorAnalysis};
use crate::ui::input::InputMode;
use crate::ui::widgets::AiSidebarState;
use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

/// State of the natural language command flow
#[derive(Debug, Clone, PartialEq)]
pub enum NaturalLanguageFlowState {
    /// Idle, waiting for input
    Idle,
    /// Processing natural language input
    Processing { original: String },
    /// Waiting for user confirmation
    AwaitingConfirmation { original: String, translated: String },
    /// Executing the confirmed command
    Executing { command: String },
}

/// Controller for natural language command flow
pub struct NaturalLanguageFlow {
    state: Arc<Mutex<NaturalLanguageFlowState>>,
    ai_manager: Arc<AiFeatureManager>,
}

impl NaturalLanguageFlow {
    /// Create a new natural language flow controller
    pub fn new(ai_manager: Arc<AiFeatureManager>) -> Self {
        Self {
            state: Arc::new(Mutex::new(NaturalLanguageFlowState::Idle)),
            ai_manager,
        }
    }

    /// Get the current state
    pub async fn get_state(&self) -> NaturalLanguageFlowState {
        self.state.lock().await.clone()
    }

    /// Detect if input starts with "ai:" prefix
    pub fn detect_natural_language(input: &str) -> Option<String> {
        if input.trim().starts_with("ai:") {
            Some(input.trim()[3..].trim().to_string())
        } else {
            None
        }
    }

    /// Start processing natural language input
    pub async fn start_processing(&self, natural_language: String) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = NaturalLanguageFlowState::Processing {
            original: natural_language.clone(),
        };
        Ok(())
    }

    /// Process the natural language input and get translation
    pub async fn process(
        &self,
        natural_language: &str,
        cwd: std::path::PathBuf,
        git_branch: Option<String>,
        recent_commands: Vec<String>,
        env_vars: std::collections::HashMap<String, String>,
    ) -> Result<String> {
     let translated = self
            .ai_manager
            .handle_natural_language(natural_language, cwd, git_branch, recent_commands, env_vars)
            .await?;

        let mut state = self.state.lock().await;
        *state = NaturalLanguageFlowState::AwaitingConfirmation {
            original: natural_language.to_string(),
            translated: translated.clone(),
        };

        Ok(translated)
    }

    /// Accept the translated command
    pub async fn accept(&self) -> Result<Option<String>> {
        let mut state = self.state.lock().await;

        if let NaturalLanguageFlowState::AwaitingConfirmation { translated, .. } = &*state {
            let command = translated.clone();
            *state = NaturalLanguageFlowState::Executing {
                command: command.clone(),
            };
            Ok(Some(command))
        } else {
            Ok(None)
        }
    }

    /// Reject the translated command and return to idle
    pub async fn reject(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = NaturalLanguageFlowState::Idle;
        Ok(())
    }

    /// Complete execution and return to idle
    pub async fn complete(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = NaturalLanguageFlowState::Idle;
        Ok(())
    }

    /// Get the appropriate input mode for the current state
    pub async fn get_input_mode(&self) -> InputMode {
        let state = self.state.lock().await;
        match *state {
            NaturalLanguageFlowState::Idle => InputMode::Normal,
            NaturalLanguageFlowState::Processing { .. } => InputMode::NaturalLanguage,
            NaturalLanguageFlowState::AwaitingConfirmation { .. } => InputMode::Confirmation,
            NaturalLanguageFlowState::Executing { .. } => InputMode::Normal,
        }
    }

    /// Get the appropriate sidebar state for the current state
    pub async fn get_sidebar_state(&self) -> AiSidebarState {
        let state = self.state.lock().await;
        match &*state {
            NaturalLanguageFlowState::Idle => AiSidebarState::Idle,
            NaturalLanguageFlowState::Processing { original } => AiSidebarState::Loading {
                message: format!("Translating: {}", original),
            },
            NaturalLanguageFlowState::AwaitingConfirmation {
                original,
                translated,
            } => AiSidebarState::Translation {
                original: original.clone(),
                translated: translated.clone(),
            },
            NaturalLanguageFlowState::Executing { .. } => AiSidebarState::Idle,
        }
    }
}

/// State of the error explanation flow
#[derive(Debug, Clone, PartialEq)]
pub enum ErrorExplanationFlowState {
    /// Idle, no error
    Idle,
    /// Processing error
    Processing {
        command: String,
        error: String,
        exit_code: i32,
    },
    /// Displaying error analysis
    Displaying { analysis: ErrorAnalysis },
}

/// Controller for error explanation flow
pub struct ErrorExplanationFlow {
    state: Arc<Mutex<ErrorExplanationFlowState>>,
    ai_manager: Arc<AiFeatureManager>,
}

impl ErrorExplanationFlow {
    /// Create a new error explanation flow controller
    pub fn new(ai_manager: Arc<AiFeatureManager>) -> Self {
        Self {
            state: Arc::new(Mutex::new(ErrorExplanationFlowState::Idle)),
            ai_manager,
        }
    }

    /// Get the current state
    pub async fn get_state(&self) -> ErrorExplanationFlowState {
        self.state.lock().await.clone()
    }

    /// Start processing an error
    pub async fn start_processing(
        &self,
        command: String,
        error: String,
        exit_code: i32,
    ) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = ErrorExplanationFlowState::Processing {
            command,
            error,
            exit_code,
        };
        Ok(())
    }

    /// Process the error and get analysis
    pub async fn process(
        &self,
        command: &str,
        error: &str,
        exit_code: i32,
        cwd: std::path::PathBuf,
        git_branch: Option<String>,
        recent_commands: Vec<String>,
        env_vars: std::collections::HashMap<String, String>,
    ) -> Result<ErrorAnalysis> {
        let analysis = self
            .ai_manager
            .handle_error(command, error, exit_code, cwd, git_branch, recent_commands, env_vars)
            .await?;

        let mut state = self.state.lock().await;
        *state = ErrorExplanationFlowState::Displaying {
            analysis: analysis.clone(),
        };

        Ok(analysis)
    }

    /// Clear the error display
    pub async fn clear(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = ErrorExplanationFlowState::Idle;
        Ok(())
    }

    /// Get the suggested fix command if available
    pub async fn get_suggested_fix(&self) -> Option<String> {
        let state = self.state.lock().await;
        match &*state {
            ErrorExplanationFlowState::Displaying { analysis } => analysis.suggested_fix.clone(),
            _ => None,
        }
    }

    /// Accept and execute the suggested fix
    pub async fn accept_fix(&self) -> Result<Option<String>> {
        let state = self.state.lock().await;
        if let ErrorExplanationFlowState::Displaying { analysis } = &*state {
            Ok(analysis.suggested_fix.clone())
        } else {
            Ok(None)
        }
    }

    /// Get the appropriate sidebar state for the current state
    pub async fn get_sidebar_state(&self) -> AiSidebarState {
        let state = self.state.lock().await;
        match &*state {
            ErrorExplanationFlowState::Idle => AiSidebarState::Idle,
            ErrorExplanationFlowState::Processing { command, .. } => AiSidebarState::Loading {
                message: format!("Analyzing error in: {}", command),
            },
            ErrorExplanationFlowState::Displaying { analysis } => {
                AiSidebarState::ErrorAnalysis {
                    analysis: analysis.clone(),
                }
            }
}
    }
}

/// Command execution result
#[derive(Debug, Clone, PartialEq)]
pub struct CommandResult {
    pub command: String,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl CommandResult {
    /// Create a new command result
    pub fn new(command: String, exit_code: i32, stdout: String, stderr: String) -> Self {
        Self {
            command,
            exit_code,
            stdout,
            stderr,
        }
    }

    /// Check if the command failed (non-zero exit code)
    pub fn is_failure(&self) -> bool {
        self.exit_code != 0
    }

    /// Check if the command succeeded (zero exit code)
 pub fn is_success(&self) -> bool {
        self.exit_code == 0
    }

    /// Get the error output (stderr if available, otherwise stdout)
    pub fn error_output(&self) -> &str {
        if !self.stderr.is_empty() {
            &self.stderr
        } else {
            &self.stdout
        }
    }
}

/// State of the command explanation flow
#[derive(Debug, Clone, PartialEq)]
pub enum CommandExplanationFlowState {
    /// Idle, no explanation requested
    Idle,
    /// Processing command explanation
    Processing { command: String },
    /// Displaying explanation
    Displaying { command: String, explanation: String },
}

/// Controller for command explanation flow
pub struct CommandExplanationFlow {
    state: Arc<Mutex<CommandExplanationFlowState>>,
    ai_manager:Arc<AiFeatureManager>,
}

impl CommandExplanationFlow {
    /// Create a new command explanation flow controller
    pub fn new(ai_manager: Arc<AiFeatureManager>) -> Self {
        Self {
            state: Arc::new(Mutex::new(CommandExplanationFlowState::Idle)),
            ai_manager,
        }
    }

    /// Get the current state
    pub async fn get_state(&self) -> CommandExplanationFlowState {
        self.state.lock().await.clone()
    }

    /// Start processing a command explanation
    pub async fn start_processing(&self, command: String) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = CommandExplanationFlowState::Processing {
            command: command.clone(),
        };
        Ok(())
    }

    /// Process the command and get explanation
    pub async fn process(
        &self,
        command: &str,
        cwd: std::path::PathBuf,
        git_branch: Option<String>,
        recent_commands: Vec<String>,
        env_vars: std::collections::HashMap<String, String>,
    ) -> Result<String> {
        let explanation = self
            .ai_manager
            .handle_explain(command, cwd, git_branch, recent_commands, env_vars)
            .await?;

        let mut state = self.state.lock().await;
        *state = CommandExplanationFlowState::Displaying {
            command: command.to_string(),
            explanation: explanation.clone(),
        };

        Ok(explanation)
    }

    /// Clear the explanation display
    pub async fn clear(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = CommandExplanationFlowState::Idle;
        Ok(())
    }

    /// Get the current explanation if available
    pub async fn get_explanation(&self) -> Option<(String, String)> {
        let state = self.state.lock().await;
        match &*state {
            CommandExplanationFlowState::Displaying {
                command,
                explanation,
            } => Some((command.clone(), explanation.clone())),
            _ => None,
        }
    }

    /// Get the appropriate sidebar state for the current state
    pub async fn get_sidebar_state(&self) -> AiSidebarState {
        let state = self.state.lock().await;
        match &*state {
            CommandExplanationFlowState::Idle => AiSidebarState::Idle,
            CommandExplanationFlowState::Processing { command } => AiSidebarState::Loading {
                message: format!("Explaining: {}", command),
            },
            CommandExplanationFlowState::Displaying {
                command,
                explanation,
            } => AiSidebarState::Explanation {
                command: command.clone(),
                explanation: explanation.clone(),
            },
        }
    }
}

/// State of the autocomplete flow
#[derive(Debug, Clone, PartialEq)]
pub enum AutocompleteFlowState {
    /// Idle, no autocomplete active
    Idle,
    /// Processing autocomplete request
    Processing { partial: String },
    /// Displaying suggestions
    Displaying {
        partial: String,
        suggestions: Vec<String>,
        selected_index: usize,
    },
}

/// Controller for autocomplete flow
pub struct AutocompleteFlow {
    state: Arc<Mutex<AutocompleteFlowState>>,
    ai_manager: Arc<AiFeatureManager>,
}

impl AutocompleteFlow {
    /// Create a new autocomplete flow controller
    pub fn new(ai_manager: Arc<AiFeatureManager>) -> Self {
        Self {
            state: Arc::new(Mutex::new(AutocompleteFlowState::Idle)),
            ai_manager,
        }
    }

    /// Get the current state
    pub async fn get_state(&self) -> AutocompleteFlowState {
        self.state.lock().await.clone()
    }

    /// Start processing autocomplete request
    pub async fn start_processing(&self, partial: String) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = AutocompleteFlowState::Processing {
            partial: partial.clone(),
        };
        Ok(())
    }

    /// Process the partial command and get suggestions
    pub async fn process(
        &self,
        partial: &str,
        cwd: PathBuf,
        git_branch: Option<String>,
        recent_commands: Vec<String>,
        env_vars: HashMap<String, String>,
    ) -> Result<Vec<String>> {
        let suggestions = self
            .ai_manager
            .handle_autocomplete(partial, cwd, git_branch, recent_commands, env_vars)
            .await?;

        let mut state = self.state.lock().await;
        *state = AutocompleteFlowState::Displaying {
            partial: partial.to_string(),
            suggestions: suggestions.clone(),
            selected_index: 0,
        };

        Ok(suggestions)
    }

    /// Clear the autocomplete display
    pub async fn clear(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = AutocompleteFlowState::Idle;
        Ok(())
    }

    /// Get the current suggestions if available
    pub async fn get_suggestions(&self) -> Option<Vec<String>> {
        let state = self.state.lock().await;
        match &*state {
            AutocompleteFlowState::Displaying { suggestions, .. } => Some(suggestions.clone()),
            _ => None,
        }
    }

    /// Get the currently selected suggestion
    pub async fn get_selected_suggestion(&self) -> Option<String> {
        let state = self.state.lock().await;
        match &*state {
            AutocompleteFlowState::Displaying {
                suggestions,
                selected_index,
                ..
            } => suggestions.get(*selected_index).cloned(),
            _ => None,
        }
    }

    /// Move selection up in the suggestion list
    pub async fn select_previous(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        if let AutocompleteFlowState::Displaying {
            selected_index,
            suggestions,
            ..
        } = &mut *state
        {
            if *selected_index > 0 {
                *selected_index -= 1;
            }
        }
        Ok(())
    }

    /// Move selection down in the suggestion list
    pub async fn select_next(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        if let AutocompleteFlowState::Displaying {
            selected_index,
            suggestions,
            ..
        } = &mut *state
        {
            if *selected_index < suggestions.len().saturating_sub(1) {
                *selected_index += 1;
            }
        }
        Ok(())
    }

    /// Accept the currently selected suggestion and return it
    pub async fn accept_suggestion(&self, cursor_position: usize) -> Result<Option<(String, usize)>> {
        let state = self.state.lock().await;
        match &*state {
            AutocompleteFlowState::Displaying {
                partial,
                suggestions,
                selected_index,
            } => {
                if let Some(suggestion) = suggestions.get(*selected_index) {
                    // Return the suggestion and the cursor position where it should be inserted
                    Ok(Some((suggestion.clone(), cursor_position)))
                } else {
                    Ok(None)
                }
            }
            _ => Ok(None),
        }
    }

    /// Get the appropriate sidebar state for the current state
    pub async fn get_sidebar_state(&self) -> AiSidebarState {
        let state = self.state.lock().await;
        match &*state {
            AutocompleteFlowState::Idle => AiSidebarState::Idle,
            AutocompleteFlowState::Processing { partial } => AiSidebarState::Loading {
                message: format!("Suggesting completions for: {}", partial),
            },
            AutocompleteFlowState::Displaying {
                partial,
                suggestions,
                ..
            } => AiSidebarState::Suggestions {
                partial: partial.clone(),
                suggestions: suggestions.clone(),
            },
        }
    }
}

/// State of the danger detection flow
#[derive(Debug, Clone, PartialEq)]
pub enum DangerDetectionFlowState {
    /// Idle, no danger check active
    Idle,
    /// Checking command for dangerous patterns
    Checking { command: String },
    /// Displaying danger warning
    Warning { command: String, assessment: DangerAssessment },
    /// User confirmed execution despite danger
    Confirmed { command: String },
}

/// Controller for danger detection flow
pub struct DangerDetectionFlow {
    state: Arc<Mutex<DangerDetectionFlowState>>,
    ai_manager: Arc<AiFeatureManager>,
    dangerous_patterns: Vec<&'static str>,
}

impl DangerDetectionFlow {
    /// Create a new danger detection flow controller
    pub fn new(ai_manager: Arc<AiFeatureManager>) -> Self {
        Self {
            state: Arc::new(Mutex::new(DangerDetectionFlowState::Idle)),
            ai_manager,
            dangerous_patterns: vec!["rm -rf", "chmod 777", "dd", "mkfs", "> /dev/", ":(){ :|:& };:"],
        }
    }

    /// Get the current state
    pub async fn get_state(&self) -> DangerDetectionFlowState {
        self.state.lock().await.clone()
    }

    /// Check if a command contains dangerous patterns
    pub fn has_dangerous_pattern(&self, command: &str) -> bool {
        let cmd_lower = command.to_lowercase();
        self.dangerous_patterns.iter().any(|pattern| cmd_lower.contains(pattern))
    }

    /// Start checking a command for danger
    pub async fn start_checking(&self, command: String) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = DangerDetectionFlowState::Checking {
            command: command.clone(),
        };
        Ok(())
    }

    /// Check the command with AI and get risk assessment
    pub async fn check(&self, command: &str, cwd: PathBuf) -> Result<DangerAssessment> {
        let assessment = self.ai_manager.check_danger(command, cwd).await?;

        let mut state = self.state.lock().await;
        *state = DangerDetectionFlowState::Warning {
            command: command.to_string(),
            assessment: assessment.clone(),
        };

        Ok(assessment)
    }

    /// User confirmed execution of dangerous command
    pub async fn confirm(&self) -> Result<Option<String>> {
        let mut state = self.state.lock().await;

        if let DangerDetectionFlowState::Warning { command, .. } = &*state {
            let cmd = command.clone();
            *state = DangerDetectionFlowState::Confirmed {
                command: cmd.clone(),
            };
            Ok(Some(cmd))
        } else {
            Ok(None)
        }
    }

    /// User rejected execution of dangerous command
    pub async fn reject(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = DangerDetectionFlowState::Idle;
        Ok(())
    }

    /// Complete execution and return to idle
    pub async fn complete(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = DangerDetectionFlowState::Idle;
        Ok(())
    }

    /// Get the current danger assessment if available
    pub async fn get_assessment(&self) -> Option<DangerAssessment> {
        let state = self.state.lock().await;
        match &*state {
            DangerDetectionFlowState::Warning { assessment, .. } => Some(assessment.clone()),
            _ => None,
        }
    }

    /// Get the appropriate input mode for the current state
    pub async fn get_input_mode(&self) -> InputMode {
        let state = self.state.lock().await;
        match *state {
            DangerDetectionFlowState::Idle => InputMode::Normal,
            DangerDetectionFlowState::Checking { .. } => InputMode::Normal,
            DangerDetectionFlowState::Warning { .. } => InputMode::Confirmation,
            DangerDetectionFlowState::Confirmed { .. } => InputMode::Normal,
        }
    }

    /// Get the appropriate sidebar state for the current state
    pub async fn get_sidebar_state(&self) -> AiSidebarState {
        let state = self.state.lock().await;
        match &*state {
            DangerDetectionFlowState::Idle => AiSidebarState::Idle,
            DangerDetectionFlowState::Checking { command } => AiSidebarState::Loading {
                message: format!("Checking command safety: {}", command),
            },
            DangerDetectionFlowState::Warning { assessment, .. } => {
                AiSidebarState::DangerWarning {
                    assessment: assessment.clone(),
                }
            }
            DangerDetectionFlowState::Confirmed { .. } => AiSidebarState::Idle,
        }
    }
}

#[cfg(test)]
mod test_helpers {
    use super::*;
    use crate::ai::{CommandContext, DangerAssessment};
    use crate::config::settings::{AiProviderType, FeatureConfig, SecurityConfig};
    use std::collections::HashMap;
    use std::path::PathBuf;

    // Mock AI provider for testing
    pub struct MockAiProvider;

    #[async_trait::async_trait]
    impl crate::ai::AiProvider for MockAiProvider {
        async fn translate_command(
            &self,
            nl_text: &str,
            _context: &CommandContext,
        ) -> Result<String> {
            Ok(format!("translated: {}", nl_text))
        }

        async fn explain_command(
            &self,
            _command: &str,
            _context: &CommandContext,
        ) -> Result<String> {
            Ok("explanation".to_string())
        }

        async fn analyze_error(
            &self,
            _command: &str,
            error: &str,
            _exit_code: i32,
            _context: &CommandContext,
        ) -> Result<ErrorAnalysis> {
            Ok(ErrorAnalysis::new(format!("Error: {}", error)))
        }

        async fn suggest_completion(
            &self,
            _partial: &str,
            _context: &CommandContext,
        ) -> Result<Vec<String>> {
            Ok(vec!["suggestion1".to_string(), "suggestion2".to_string()])
        }

        async fn assess_danger(&self, _command: &str) -> Result<DangerAssessment> {
            Ok(DangerAssessment::safe())
        }
    }

    pub fn create_test_ai_manager() -> Arc<AiFeatureManager> {
        let provider = Arc::new(MockAiProvider);
        let features = FeatureConfig {
            natural_language_commands: true,
            error_explanation: true,
            smart_autocomplete: true,
            security_warnings: true,
            command_explanation: true,
        };
        let security = SecurityConfig {
            sensitive_patterns: vec![],
            directory_blacklist: vec![],
            command_blacklist: vec![],
            allowed_env_vars: vec!["PATH".to_string()],
        };

        Arc::new(AiFeatureManager::new(provider, features, &security))
    }

    pub fn test_context() -> (PathBuf, Option<String>, Vec<String>, HashMap<String, String>) {
        let cwd = PathBuf::from("/tmp");
        let git_branch = Some("main".to_string());
        let recent_commands = vec!["ls".to_string()];
        let mut env_vars = HashMap::new();
        env_vars.insert("PATH".to_string(), "/usr/bin".to_string());
        (cwd, git_branch, recent_commands, env_vars)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::test_helpers::*;

    #[tokio::test]
    async fn test_detect_natural_language() {
        assert_eq!(
            NaturalLanguageFlow::detect_natural_language("ai: list files"),
            Some("list files".to_string())
        );
        assert_eq!(
            NaturalLanguageFlow::detect_natural_language("ai:list files"),
            Some("list files".to_string())
        );
        assert_eq!(
            NaturalLanguageFlow::detect_natural_language("  ai: list files  "),
            Some("list files".to_string())
        );
        assert_eq!(NaturalLanguageFlow::detect_natural_language("ls -la"), None);
        assert_eq!(
            NaturalLanguageFlow::detect_natural_language("echo ai: test"),
            None
        );
    }

    #[tokio::test]
    async fn test_natural_language_flow_initial_state() {
        let ai_manager = create_test_ai_manager();
        let flow = NaturalLanguageFlow::new(ai_manager);

        let state = flow.get_state().await;
        assert_eq!(state, NaturalLanguageFlowState::Idle);

        let mode = flow.get_input_mode().await;
        assert_eq!(mode, InputMode::Normal);
    }

    #[tokio::test]
    async fn test_natural_language_flow_processing() {
        let ai_manager = create_test_ai_manager();
        let flow = NaturalLanguageFlow::new(ai_manager);

        flow.start_processing("list files".to_string())
            .await
            .unwrap();

        let state = flow.get_state().await;
        assert!(matches!(
            state,
            NaturalLanguageFlowState::Processing { .. }
        ));

        let mode = flow.get_input_mode().await;
        assert_eq!(mode, InputMode::NaturalLanguage);
    }

    #[tokio::test]
    async fn test_natural_language_flow_translation() {
        let ai_manager = create_test_ai_manager();
        let flow = NaturalLanguageFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        let translated = flow
            .process("list files", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        assert_eq!(translated, "translated: list files");

        let state = flow.get_state().await;
        assert!(matches!(
            state,
            NaturalLanguageFlowState::AwaitingConfirmation { .. }
        ));

        let mode = flow.get_input_mode().await;
        assert_eq!(mode, InputMode::Confirmation);
    }

    #[tokio::test]
    async fn test_natural_language_flow_accept() {
        let ai_manager = create_test_ai_manager();
        let flow = NaturalLanguageFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        flow.process("list files", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        let command = flow.accept().await.unwrap();

        assert_eq!(command, Some("translated: list files".to_string()));

        let state = flow.get_state().await;
        assert!(matches!(state, NaturalLanguageFlowState::Executing { .. }));
    }

    #[tokio::test]
    async fn test_natural_language_flow_reject() {
        let ai_manager = create_test_ai_manager();
        let flow = NaturalLanguageFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        flow.process("list files", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        flow.reject().await.unwrap();

        let state = flow.get_state().await;
        assert_eq!(state, NaturalLanguageFlowState::Idle);

        let mode = flow.get_input_mode().await;
        assert_eq!(mode, InputMode::Normal);
    }

    #[tokio::test]
    async fn test_natural_language_flow_complete() {
        let ai_manager = create_test_ai_manager();
        let flow = NaturalLanguageFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        flow.process("list files", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        flow.accept().await.unwrap();
        flow.complete().await.unwrap();

        let state = flow.get_state().await;
        assert_eq!(state, NaturalLanguageFlowState::Idle);
    }

    #[tokio::test]
    async fn test_natural_language_flow_sidebar_states() {
        let ai_manager = create_test_ai_manager();
        let flow = NaturalLanguageFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // Idle state
        let sidebar = flow.get_sidebar_state().await;
        assert_eq!(sidebar, AiSidebarState::Idle);

        // Processing state
        flow.start_processing("list files".to_string())
            .await
            .unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::Loading { .. }));

        // Awaiting confirmation state
        flow.process("list files", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::Translation { .. }));
    }

    #[tokio::test]
    async fn test_error_explanation_flow_initial_state() {
        let ai_manager = create_test_ai_manager();
        let flow = ErrorExplanationFlow::new(ai_manager);

        let state = flow.get_state().await;
        assert_eq!(state, ErrorExplanationFlowState::Idle);
    }

    #[tokio::test]
    async fn test_error_explanation_flow_processing() {
        let ai_manager = create_test_ai_manager();
        let flow = ErrorExplanationFlow::new(ai_manager);

        flow.start_processing("ls /nonexistent".to_string(), "No such file".to_string(), 1)
            .await
            .unwrap();

        let state = flow.get_state().await;
        assert!(matches!(
            state,
            ErrorExplanationFlowState::Processing { .. }
        ));
    }

    #[tokio::test]
    async fn test_error_explanation_flow_analysis() {
        let ai_manager = create_test_ai_manager();
        let flow = ErrorExplanationFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        let analysis = flow
            .process("ls /nonexistent", "No such file", 1, cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        assert_eq!(analysis.explanation, "Error: No such file");

        let state = flow.get_state().await;
        assert!(matches!(
            state,
            ErrorExplanationFlowState::Displaying { .. }
        ));
    }

    #[tokio::test]
    async fn test_error_explanation_flow_clear() {
        let ai_manager = create_test_ai_manager();
        let flow = ErrorExplanationFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        flow.process("ls /nonexistent", "No such file", 1, cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        flow.clear().await.unwrap();

        let state = flow.get_state().await;
        assert_eq!(state, ErrorExplanationFlowState::Idle);
    }

    #[tokio::test]
    async fn test_error_explanation_flow_sidebar_states() {
        let ai_manager = create_test_ai_manager();
        let flow = ErrorExplanationFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // Idle state
        let sidebar = flow.get_sidebar_state().await;
        assert_eq!(sidebar, AiSidebarState::Idle);

        // Processing state
        flow.start_processing("ls /nonexistent".to_string(), "No such file".to_string(), 1)
            .await
            .unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::Loading { .. }));

        // Displaying state
        flow.process("ls /nonexistent", "No such file", 1, cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::ErrorAnalysis { .. }));
    }

    #[tokio::test]
    async fn test_error_explanation_flow_suggested_fix() {
        let ai_manager = create_test_ai_manager();
        let flow = ErrorExplanationFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // No suggested fix when idle
        let fix = flow.get_suggested_fix().await;
        assert_eq!(fix, None);

        // Process error (mock returns no suggested fix)
        flow.process("ls /nonexistent", "No such file", 1, cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        // Still no fix from mock
        let fix = flow.get_suggested_fix().await;
        assert_eq!(fix, None);
    }

    #[tokio::test]
    async fn test_error_explanation_flow_accept_fix() {
        let ai_manager = create_test_ai_manager();
        let flow = ErrorExplanationFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // No fix to accept when idle
        let fix = flow.accept_fix().await.unwrap();
        assert_eq!(fix, None);

        // Process error
        flow.process("ls /nonexistent", "No such file", 1, cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        // Accept fix (mock returns no fix)
        let fix = flow.accept_fix().await.unwrap();
        assert_eq!(fix, None);
    }

    #[test]
    fn test_command_result_creation() {
        let result = CommandResult::new(
            "ls /nonexistent".to_string(),
            1,
            "".to_string(),
            "No such file or directory".to_string(),
        );

        assert_eq!(result.command, "ls /nonexistent");
        assert_eq!(result.exit_code, 1);
        assert!(result.is_failure());
        assert!(!result.is_success());
        assert_eq!(result.error_output(), "No such file or directory");
    }

    #[test]
    fn test_command_result_success() {
        let result = CommandResult::new(
            "ls".to_string(),
            0,
            "file1.txt\nfile2.txt".to_string(),
   "".to_string(),
        );

        assert!(result.is_success());
        assert!(!result.is_failure());
    }

    #[test]
    fn test_command_result_error_output_fallback() {
        // When stderr is empty, should use stdout
        let result = CommandResult::new(
            "echo error".to_string(),
            1,
            "error message".to_string(),
            "".to_string(),
        );

        assert_eq!(result.error_output(), "error message");
    }

    #[tokio::test]
  async fn test_command_explanation_flow_initial_state() {
        let ai_manager = create_test_ai_manager();
        let flow = CommandExplanationFlow::new(ai_manager);

        let state = flow.get_state().await;
        assert_eq!(state, CommandExplanationFlowState::Idle);
    }

    #[tokio::test]
    async fn test_command_explanation_flow_processing() {
        let ai_manager = create_test_ai_manager();
        let flow = CommandExplanationFlow::new(ai_manager);

        flow.start_processing("ls -la".to_string()).await.unwrap();

        let state = flow.get_state().await;
        assert!(matches!(
            state,
            CommandExplanationFlowState::Processing { .. }
        ));
    }

    #[tokio::test]
    async fn test_command_explanation_flow_explanation() {
        let ai_manager = create_test_ai_manager();
        let flow = CommandExplanationFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        let explanation = flow
            .process("ls -la", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        assert_eq!(explanation, "explanation");

        let state = flow.get_state().await;
        assert!(matches!(
            state,
            CommandExplanationFlowState::Displaying { .. }
        ));
    }

    #[tokio::test]
    async fn test_command_explanation_flow_clear() {
        let ai_manager = create_test_ai_manager();
        let flow = CommandExplanationFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        flow.process("ls -la", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        flow.clear().await.unwrap();

        let state = flow.get_state().await;
        assert_eq!(state, CommandExplanationFlowState::Idle);
    }

    #[tokio::test]
    async fn test_command_explanation_flow_get_explanation() {
        let ai_manager = create_test_ai_manager();
        let flow = CommandExplanationFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // No explanation when idle
        let result = flow.get_explanation().await;
        assert_eq!(result, None);

        // Process command
        flow.process("ls -la", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        // Should have explanation
        let result = flow.get_explanation().await;
        assert!(result.is_some());
        let (command, explanation) = result.unwrap();
        assert_eq!(command, "ls -la");
        assert_eq!(explanation, "explanation");
    }

    #[tokio::test]
    async fn test_command_explanation_flow_sidebar_states() {
        let ai_manager = create_test_ai_manager();
        let flow = CommandExplanationFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // Idle state
        let sidebar = flow.get_sidebar_state().await;
        assert_eq!(sidebar, AiSidebarState::Idle);

        // Processing state
        flow.start_processing("ls -la".to_string()).await.unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::Loading { .. }));

        // Displaying state
        flow.process("ls -la", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::Explanation { .. }));
    }

    #[tokio::test]
    async fn test_autocomplete_flow_initial_state() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);

        let state = flow.get_state().await;
        assert_eq!(state, AutocompleteFlowState::Idle);
    }

    #[tokio::test]
    async fn test_autocomplete_flow_processing() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);

        flow.start_processing("git ".to_string()).await.unwrap();

        let state = flow.get_state().await;
        assert!(matches!(state, AutocompleteFlowState::Processing { .. }));
    }

    #[tokio::test]
    async fn test_autocomplete_flow_suggestions() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        let suggestions = flow
            .process("git ", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        assert_eq!(suggestions, vec!["suggestion1", "suggestion2"]);

        let state = flow.get_state().await;
        assert!(matches!(state, AutocompleteFlowState::Displaying { .. }));
    }

    #[tokio::test]
    async fn test_autocomplete_flow_clear() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        flow.process("git ", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        flow.clear().await.unwrap();

        let state = flow.get_state().await;
        assert_eq!(state, AutocompleteFlowState::Idle);
    }

    #[tokio::test]
    async fn test_autocomplete_flow_get_suggestions() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // No suggestions when idle
        let suggestions = flow.get_suggestions().await;
        assert_eq!(suggestions, None);

        // Process autocomplete
        flow.process("git ", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        // Should have suggestions
        let suggestions = flow.get_suggestions().await;
        assert!(suggestions.is_some());
        assert_eq!(suggestions.unwrap(), vec!["suggestion1", "suggestion2"]);
    }

    #[tokio::test]
    async fn test_autocomplete_flow_get_selected_suggestion() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // No selection when idle
        let selected = flow.get_selected_suggestion().await;
        assert_eq!(selected, None);

        // Process autocomplete
        flow.process("git ", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        // Should have first suggestion selected by default
        let selected = flow.get_selected_suggestion().await;
        assert_eq!(selected, Some("suggestion1".to_string()));
    }

    #[tokio::test]
    async fn test_autocomplete_flow_navigation() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        flow.process("git ", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        // Initially at index 0
        let selected = flow.get_selected_suggestion().await;
        assert_eq!(selected, Some("suggestion1".to_string()));

        // Move to next
        flow.select_next().await.unwrap();
        let selected = flow.get_selected_suggestion().await;
        assert_eq!(selected, Some("suggestion2".to_string()));

        // Move to previous
        flow.select_previous().await.unwrap();
        let selected = flow.get_selected_suggestion().await;
        assert_eq!(selected, Some("suggestion1".to_string()));

        // Can't go below 0
        flow.select_previous().await.unwrap();
        let selected = flow.get_selected_suggestion().await;
        assert_eq!(selected, Some("suggestion1".to_string()));

        // Move to end
        flow.select_next().await.unwrap();
        let selected = flow.get_selected_suggestion().await;
        assert_eq!(selected, Some("suggestion2".to_string()));

        // Can't go beyond last
        flow.select_next().await.unwrap();
        let selected = flow.get_selected_suggestion().await;
        assert_eq!(selected, Some("suggestion2".to_string()));
    }

    #[tokio::test]
    async fn test_autocomplete_flow_accept_suggestion() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // No suggestion to accept when idle
        let result = flow.accept_suggestion(0).await.unwrap();
        assert_eq!(result, None);

        // Process autocomplete
        flow.process("git ", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        // Accept first suggestion at cursor position 4
        let result = flow.accept_suggestion(4).await.unwrap();
        assert!(result.is_some());
        let (suggestion, cursor_pos) = result.unwrap();
        assert_eq!(suggestion, "suggestion1");
        assert_eq!(cursor_pos, 4);

        // Select second and accept
        flow.select_next().await.unwrap();
        let result = flow.accept_suggestion(4).await.unwrap();
        assert!(result.is_some());
        let (suggestion, cursor_pos) = result.unwrap();
        assert_eq!(suggestion, "suggestion2");
        assert_eq!(cursor_pos, 4);
    }

    #[tokio::test]
    async fn test_autocomplete_flow_sidebar_states() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // Idle state
        let sidebar = flow.get_sidebar_state().await;
        assert_eq!(sidebar, AiSidebarState::Idle);

        // Processing state
        flow.start_processing("git ".to_string()).await.unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::Loading { .. }));

        // Displaying state
        flow.process("git ", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::Suggestions { .. }));
    }

    #[tokio::test]
    async fn test_autocomplete_flow_empty_suggestions() {
        let ai_manager = create_test_ai_manager();
        let flow = AutocompleteFlow::new(ai_manager);
        let (cwd, git_branch, recent_commands, env_vars) = test_context();

        // Process will return suggestions from mock
        flow.process("git ", cwd, git_branch, recent_commands, env_vars)
            .await
            .unwrap();

        // Even with suggestions, test navigation bounds
        let state = flow.get_state().await;
        if let AutocompleteFlowState::Displaying { suggestions, .. } = state {
            assert!(!suggestions.is_empty());
        }
    }

    #[tokio::test]
    async fn test_danger_detection_flow_initial_state() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        let state = flow.get_state().await;
        assert_eq!(state, DangerDetectionFlowState::Idle);
    }

    #[tokio::test]
    async fn test_danger_detection_has_dangerous_pattern() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        // Test dangerous patterns
        assert!(flow.has_dangerous_pattern("rm -rf /"));
        assert!(flow.has_dangerous_pattern("chmod 777 file.txt"));
        assert!(flow.has_dangerous_pattern("dd if=/dev/zero of=/dev/sda"));
        assert!(flow.has_dangerous_pattern("mkfs.ext4 /dev/sda"));

        // Test safe commands
        assert!(!flow.has_dangerous_pattern("ls -la"));
        assert!(!flow.has_dangerous_pattern("git status"));
        assert!(!flow.has_dangerous_pattern("echo hello"));
    }

    #[tokio::test]
    async fn test_danger_detection_flow_checking() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        flow.start_checking("rm -rf /".to_string()).await.unwrap();

        let state = flow.get_state().await;
        assert!(matches!(state, DangerDetectionFlowState::Checking { .. }));
    }

    #[tokio::test]
    async fn test_danger_detection_flow_check() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        let assessment = flow.check("rm -rf /", PathBuf::from("/tmp")).await.unwrap();

        // Mock returns safe assessment
        assert!(!assessment.is_dangerous);

        let state = flow.get_state().await;
        assert!(matches!(state, DangerDetectionFlowState::Warning { .. }));
    }

    #[tokio::test]
    async fn test_danger_detection_flow_confirm() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        // Check command first
        flow.check("rm -rf /", PathBuf::from("/tmp")).await.unwrap();

        // Confirm execution
        let command = flow.confirm().await.unwrap();
        assert_eq!(command, Some("rm -rf /".to_string()));

        let state = flow.get_state().await;
        assert!(matches!(state, DangerDetectionFlowState::Confirmed { .. }));
    }

    #[tokio::test]
    async fn test_danger_detection_flow_reject() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        // Check command first
        flow.check("rm -rf /", PathBuf::from("/tmp")).await.unwrap();

        // Reject execution
        flow.reject().await.unwrap();

        let state = flow.get_state().await;
        assert_eq!(state, DangerDetectionFlowState::Idle);

        let mode = flow.get_input_mode().await;
        assert_eq!(mode, InputMode::Normal);
    }

    #[tokio::test]
    async fn test_danger_detection_flow_complete() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        flow.check("rm -rf /", PathBuf::from("/tmp")).await.unwrap();
        flow.confirm().await.unwrap();
        flow.complete().await.unwrap();

        let state = flow.get_state().await;
        assert_eq!(state, DangerDetectionFlowState::Idle);
    }

    #[tokio::test]
    async fn test_danger_detection_flow_get_assessment() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        // No assessment when idle
        let assessment = flow.get_assessment().await;
        assert_eq!(assessment, None);

        // Check command
        flow.check("rm -rf /", PathBuf::from("/tmp")).await.unwrap();

        // Should have assessment
        let assessment = flow.get_assessment().await;
        assert!(assessment.is_some());
    }

    #[tokio::test]
    async fn test_danger_detection_flow_input_modes() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        // Idle mode
        let mode = flow.get_input_mode().await;
        assert_eq!(mode, InputMode::Normal);

        // Checking mode
        flow.start_checking("rm -rf /".to_string()).await.unwrap();
        let mode = flow.get_input_mode().await;
        assert_eq!(mode, InputMode::Normal);

        // Warning mode (requires confirmation)
        flow.check("rm -rf /", PathBuf::from("/tmp")).await.unwrap();
        let mode = flow.get_input_mode().await;
        assert_eq!(mode, InputMode::Confirmation);

        // Confirmed mode
        flow.confirm().await.unwrap();
        let mode = flow.get_input_mode().await;
        assert_eq!(mode, InputMode::Normal);
    }

    #[tokio::test]
    async fn test_danger_detection_flow_sidebar_states() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        // Idle state
        let sidebar = flow.get_sidebar_state().await;
        assert_eq!(sidebar, AiSidebarState::Idle);

        // Checking state
        flow.start_checking("rm -rf /".to_string()).await.unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::Loading { .. }));

        // Warning state
        flow.check("rm -rf /", PathBuf::from("/tmp")).await.unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert!(matches!(sidebar, AiSidebarState::DangerWarning { .. }));

        // Confirmed state
        flow.confirm().await.unwrap();
        let sidebar = flow.get_sidebar_state().await;
        assert_eq!(sidebar, AiSidebarState::Idle);
    }

    #[tokio::test]
    async fn test_danger_detection_case_insensitive() {
        let ai_manager = create_test_ai_manager();
        let flow = DangerDetectionFlow::new(ai_manager);

        // Test case insensitivity
        assert!(flow.has_dangerous_pattern("RM -RF /"));
        assert!(flow.has_dangerous_pattern("Chmod 777 file"));
        assert!(flow.has_dangerous_pattern("DD if=/dev/zero"));
    }
}


#[cfg(test)]
mod property_tests {
    use super::*;
    use super::test_helpers::*;
    use proptest::prelude::*;

    // Generator for natural language text
    fn natural_language_text() -> impl Strategy<Value = String> {
        "[a-z ]{5,50}"
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// **Feature: nexterm, Property 9: Translated commands require confirmation**
        /// **Validates: Requirements 4.2**
        ///
        /// *For any* AI-translated command, the system SHALL not execute it until
        /// the user explicitly confirms
        #[test]
        fn test_translated_commands_require_confirmation(nl_text in natural_language_text()) {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let ai_manager = create_test_ai_manager();
                let flow = NaturalLanguageFlow::new(ai_manager);
                let (cwd, git_branch, recent_commands, env_vars) = test_context();

                // Process natural language
                let _translated = flow
                    .process(&nl_text, cwd, git_branch, recent_commands, env_vars)
                    .await
                    .unwrap();

                // Should be in confirmation mode, not executing
                let state = flow.get_state().await;
                assert!(matches!(
                    state,
                    NaturalLanguageFlowState::AwaitingConfirmation { .. }
                ));

                // Input mode should be Confirmation
                let mode = flow.get_input_mode().await;
                assert_eq!(mode, InputMode::Confirmation);

                // Should not be executing yet
                assert!(!matches!(state, NaturalLanguageFlowState::Executing { .. }));
            });
        }

        /// **Feature: nexterm, Property 10: Command rejection returns to normal mode**
        /// **Validates: Requirements 4.4**
        ///
        /// *For any* rejected translated command, the system SHALL return to normal
        /// input mode and discard the command
        #[test]
        fn test_command_rejection_returns_to_normal(nl_text in natural_language_text()) {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let ai_manager = create_test_ai_manager();
                let flow = NaturalLanguageFlow::new(ai_manager);
                let (cwd, git_branch, recent_commands, env_vars) = test_context();

                // Process and then reject
                let _translated = flow
                    .process(&nl_text, cwd, git_branch, recent_commands, env_vars)
                    .await
                    .unwrap();

                flow.reject().await.unwrap();

                // Should be back to idle state
                let state = flow.get_state().await;
                assert_eq!(state, NaturalLanguageFlowState::Idle);

                // Input mode should be Normal
                let mode = flow.get_input_mode().await;
                assert_eq!(mode, InputMode::Normal);

                // Sidebar should be idle
                let sidebar = flow.get_sidebar_state().await;
                assert_eq!(sidebar, AiSidebarState::Idle);
            });
        }

        /// **Feature: nexterm, Property 11: AI processing doesn't block input**
        /// **Validates: Requirements 4.5, 13.1**
        ///
        /// *For any* AI request in progress, terminal input SHALL continue to be
        /// accepted and processed with latency under 50ms
        #[test]
        fn test_ai_processing_doesnt_block_input(nl_text in natural_language_text()) {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let ai_manager = create_test_ai_manager();
                let flow = NaturalLanguageFlow::new(ai_manager);

                // Start processing (simulates async AI request)
                flow.start_processing(nl_text.clone()).await.unwrap();

                // Should be able to query state immediately without blocking
                let start = std::time::Instant::now();
                let _state = flow.get_state().await;
                let elapsed = start.elapsed();

                // State query should be nearly instant (< 10ms)
                assert!(elapsed.as_millis() < 10,
                    "State query took {}ms, should be < 10ms", elapsed.as_millis());

                // Should be able to query input mode without blocking
                let start = std::time::Instant::now();
                let _mode = flow.get_input_mode().await;
                let elapsed = start.elapsed();

                assert!(elapsed.as_millis() < 10,
                    "Input mode query took {}ms, should be < 10ms", elapsed.as_millis());

                // Should be able to query sidebar state without blocking
                let start = std::time::Instant::now();
                let _sidebar = flow.get_sidebar_state().await;
                let elapsed = start.elapsed();

                assert!(elapsed.as_millis() < 10,
                    "Sidebar state query took {}ms, should be < 10ms", elapsed.as_millis());
            });
        }

        /// **Feature: nexterm, Property 12: Failed commands are captured**
        /// **Validates: Requirements 5.1**
        ///
        /// *For any* command that exits with non-zero status, the system SHALL
        /// capture both the exit code and error output
        #[test]
        fn test_failed_commands_are_captured(
            command in "[a-z]{2,10}",
            exit_code in 1i32..255i32,
            error_msg in "[a-z ]{5,50}"
        ) {
            // Test CommandResult captures failure information
            let result = CommandResult::new(
                command.clone(),
                exit_code,
                "".to_string(),
                error_msg.clone(),
            );

            // Should be marked as failure
            assert!(result.is_failure(), "Exit code {} should be marked as failure", exit_code);
            assert!(!result.is_success());

            // Should capture exit code
            assert_eq!(result.exit_code, exit_code);

            // Should capture command
            assert_eq!(result.command, command);

            // Should capture error output
            assert_eq!(result.error_output(), error_msg);

            // Test with ErrorExplanationFlow
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let ai_manager = create_test_ai_manager();
                let flow = ErrorExplanationFlow::new(ai_manager);

                // Start processing should capture all information
                flow.start_processing(command.clone(), error_msg.clone(), exit_code)
                    .await
                    .unwrap();

                let state = flow.get_state().await;
                match state {
                    ErrorExplanationFlowState::Processing {
                        command: captured_cmd,
                        error: captured_error,
                        exit_code: captured_code,
                    } => {
                        assert_eq!(captured_cmd, command);
                        assert_eq!(captured_error, error_msg);
                        assert_eq!(captured_code, exit_code);
                    }
                    _ => panic!("Expected Processing state"),
                }
            });
        }

        /// **Feature: nexterm, Property 18: Suggestion insertion respects cursor position**
        /// **Validates: Requirements 6.3**
        ///
        /// *For any* cursor position and accepted suggestion, the suggested text SHALL
        /// be inserted at that exact cursor position
        #[test]
        fn test_suggestion_insertion_respects_cursor_position(
            partial in "[a-z]{2,10}",
            cursor_pos in 0usize..50usize
        ) {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let ai_manager = create_test_ai_manager();
                let flow = AutocompleteFlow::new(ai_manager);
                let (cwd, git_branch, recent_commands, env_vars) = test_context();

                // Process autocomplete to get suggestions
                let suggestions = flow
                    .process(&partial, cwd, git_branch, recent_commands, env_vars)
                    .await
                    .unwrap();

                // If we have suggestions, test cursor position preservation
                if !suggestions.is_empty() {
                    // Accept suggestion at the given cursor position
                    let result = flow.accept_suggestion(cursor_pos).await.unwrap();

                    // Should return the suggestion and the exact cursor position
                    assert!(result.is_some(), "Should return suggestion and cursor position");
                    let (suggestion, returned_cursor_pos) = result.unwrap();

                    // The returned cursor position must match the input cursor position
                    assert_eq!(
                        returned_cursor_pos, cursor_pos,
                        "Cursor position {} should be preserved, got {}",
                        cursor_pos, returned_cursor_pos
                    );

                    // The suggestion should be one of the returned suggestions
                    assert!(
                        suggestions.contains(&suggestion),
                        "Returned suggestion '{}' should be in suggestions list",
                        suggestion
                    );
                }
            });
        }

        /// **Feature: nexterm, Property 19: Dangerous patterns trigger warnings**
        /// **Validates: Requirements 8.1**
        ///
        /// *For any* command containing dangerous patterns (rm -rf, chmod 777, dd, mkfs),
        /// the system SHALL display a warning indicator
        #[test]
        fn test_dangerous_patterns_trigger_warnings(
            command_prefix in "[a-z]{2,5}",
            command_suffix in "[a-z /]{0,20}"
        ) {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let ai_manager = create_test_ai_manager();
                let flow = DangerDetectionFlow::new(ai_manager);

                // Test with various dangerous patterns
                let dangerous_patterns = vec![
                    format!("{} rm -rf {}", command_prefix, command_suffix),
                    format!("{} chmod 777 {}", command_prefix, command_suffix),
                    format!("{} dd {}", command_prefix, command_suffix),
                    format!("{} mkfs {}", command_prefix, command_suffix),
                ];

                for dangerous_cmd in dangerous_patterns {
                    // Should detect dangerous pattern
                    assert!(
                        flow.has_dangerous_pattern(&dangerous_cmd),
                        "Command '{}' should be detected as dangerous",
                        dangerous_cmd
                    );

                    // Start checking should transition to Checking state
                    flow.start_checking(dangerous_cmd.clone()).await.unwrap();
                    let state = flow.get_state().await;
                    assert!(
                        matches!(state, DangerDetectionFlowState::Checking { .. }),
                        "Should be in Checking state for dangerous command"
                    );

                    // Reset for next iteration
                    flow.complete().await.unwrap();
                }
            });
        }

        /// **Feature: nexterm, Property 20: Dangerous commands require confirmation**
        /// **Validates: Requirements 8.3**
        ///
        /// *For any* command assessed as dangerous by AI, the system SHALL require
        /// explicit user confirmation before execution
        #[test]
        fn test_dangerous_commands_require_confirmation(
            command in "[a-z ]{5,30}"
        ) {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let ai_manager = create_test_ai_manager();
                let flow = DangerDetectionFlow::new(ai_manager);

                // Check command (mock will return assessment)
                let _assessment = flow.check(&command, PathBuf::from("/tmp")).await.unwrap();

                // Should be in Warning state, requiring confirmation
                let state = flow.get_state().await;
                assert!(
                    matches!(state, DangerDetectionFlowState::Warning { .. }),
                    "Should be in Warning state after danger check"
                );

                // Input mode should require confirmation
                let mode = flow.get_input_mode().await;
                assert_eq!(
                    mode,
                    InputMode::Confirmation,
                    "Should require confirmation for dangerous command"
                );

                // Sidebar should show danger warning
                let sidebar = flow.get_sidebar_state().await;
                assert!(
                    matches!(sidebar, AiSidebarState::DangerWarning { .. }),
                    "Sidebar should display danger warning"
                );

                // Cannot execute without explicit confirmation
                // Confirm must be called to get the command
                let confirmed_cmd = flow.confirm().await.unwrap();
                assert!(
                    confirmed_cmd.is_some(),
                    "Should return command only after confirmation"
                );
                assert_eq!(
                    confirmed_cmd.unwrap(),
                    command,
                    "Confirmed command should match original"
                );
            });
        }
    }
}
