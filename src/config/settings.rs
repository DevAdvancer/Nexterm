use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Main configuration structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub ai: AiConfig,
    pub features: FeatureConfig,
    pub ui: UiConfig,
    pub keybindings: KeyBindings,
    pub security: SecurityConfig,
}

/// AI provider configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AiConfig {
    pub provider: AiProviderType,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

fn default_timeout() -> u64 {
    10
}

/// AI provider type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AiProviderType {
    Ollama,
    Gemini,
}

/// Feature toggles
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FeatureConfig {
    #[serde(default = "default_true")]
    pub natural_language_commands: bool,
    #[serde(default = "default_true")]
    pub error_explanation: bool,
    #[serde(default = "default_true")]
    pub smart_autocomplete: bool,
    #[serde(default = "default_true")]
    pub security_warnings: bool,
    #[serde(default = "default_true")]
    pub command_explanation: bool,
}

fn default_true() -> bool {
    true
}

/// UI configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UiConfig {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_true")]
    pub show_ai_sidebar: bool,
    #[serde(default = "default_font_size")]
    pub font_size: u16,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: u16,
}

fn default_theme() -> String {
    "dracula".to_string()
}

fn default_font_size() -> u16 {
    14
}

fn default_sidebar_width() -> u16 {
    40
}

/// Keybindings configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct KeyBindings {
    #[serde(default = "default_ai_assist")]
    pub ai_assist: String,
    #[serde(default = "default_explain_command")]
    pub explain_command: String,
    #[serde(default = "default_toggle_sidebar")]
    pub toggle_sidebar: String,
}

fn default_ai_assist() -> String {
    "Ctrl+Space".to_string()
}

fn default_explain_command() -> String {
    "Ctrl+E".to_string()
}

fn default_toggle_sidebar() -> String {
    "Ctrl+B".to_string()
}

/// Security configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SecurityConfig {
    #[serde(default = "default_sensitive_patterns")]
    pub sensitive_patterns: Vec<String>,
    #[serde(default = "default_directory_blacklist")]
    pub directory_blacklist: Vec<String>,
    #[serde(default = "default_command_blacklist")]
    pub command_blacklist: Vec<String>,
    #[serde(default = "default_allowed_env_vars")]
    pub allowed_env_vars: Vec<String>,
}

fn default_sensitive_patterns() -> Vec<String> {
    vec![
        r"password\s*=".to_string(),
        r"api[_-]?key\s*=".to_string(),
        r"token\s*=".to_string(),
        r"secret\s*=".to_string(),
        r"--password".to_string(),
        r"-p\s+\S+".to_string(),
    ]
}

fn default_directory_blacklist() -> Vec<String> {
    vec![
        "~/.ssh".to_string(),
        "~/.aws".to_string(),
        "~/.gnupg".to_string(),
    ]
}

fn default_command_blacklist() -> Vec<String> {
    vec![]
}

fn default_allowed_env_vars() -> Vec<String> {
    vec![
        "PATH".to_string(),
        "HOME".to_string(),
        "SHELL".to_string(),
        "USER".to_string(),
        "LANG".to_string(),
        "PWD".to_string(),
    ]
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ai: AiConfig {
                provider: AiProviderType::Ollama,
                model: "gemma2:2b".to_string(),
                api_url: Some("http://localhost:11434".to_string()),
                api_key: None,
                timeout_seconds: 10,
            },
            features: FeatureConfig {
                natural_language_commands: true,
                error_explanation: true,
                smart_autocomplete: true,
                security_warnings: true,
                command_explanation: true,
            },
            ui: UiConfig {
                theme: "dracula".to_string(),
                show_ai_sidebar: true,
                font_size: 14,
                sidebar_width: 40,
            },
            keybindings: KeyBindings {
                ai_assist: "Ctrl+Space".to_string(),
                explain_command: "Ctrl+E".to_string(),
                toggle_sidebar: "Ctrl+B".to_string(),
            },
            security: SecurityConfig {
                sensitive_patterns: default_sensitive_patterns(),
                directory_blacklist: default_directory_blacklist(),
                command_blacklist: vec![],
                allowed_env_vars: default_allowed_env_vars(),
            },
        }
    }
}

/// Configuration manager
pub struct ConfigManager {
    config: Config,
    path: PathBuf,
}

impl ConfigManager {
    /// Load configuration from default location
    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;

        if !path.exists() {
            // Create default config if it doesn't exist
            let config = Config::default();
            Self::create_default_config(&path, &config)?;
            return Ok(Self { config, path });
        }

        let contents = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        let config: Config = toml::from_str(&contents)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;

        Ok(Self { config, path })
    }

    /// Load configuration from a specific path
    pub fn load_from_path(path: PathBuf) -> Result<Self> {
        if !path.exists() {
            anyhow::bail!("Config file does not exist: {}", path.display());
        }

        let contents = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        let config: Config = toml::from_str(&contents)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;

        Ok(Self { config, path })
    }

    /// Get the configuration file path
    fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Failed to determine config directory")?
            .join("nexterm");

        Ok(config_dir.join("config.toml"))
    }

    /// Create default configuration file with comments
    fn create_default_config(path: &PathBuf, config: &Config) -> Result<()> {
        // Ensure config directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create config directory: {}", parent.display()))?;
        }

        let toml_string = toml::to_string_pretty(config)
            .context("Failed to serialize default config")?;

        // Add comprehensive comments to the config file
        let commented_config = format!(
            r#"# ============================================================================
# Nexterm Configuration File
# ============================================================================
# This file is automatically generated with default values.
# Edit this file to customize your Nexterm experience.
#
# Configuration file location: {}
# ============================================================================

{}

# ============================================================================
# AI Provider Configuration
# ============================================================================
#
# Nexterm supports two AI providers:
#
# 1. Ollama (Local AI - Privacy-focused)
#    - Runs locally on your machine
#    - No data sent to external servers
#    - Requires Ollama to be installed and running
#    - Installation: https://ollama.ai
#    - Start Ollama: ollama serve
#    - Available models: gemma2:2b, codellama, mistral, phi, etc.
#    - Example configuration:
#      [ai]
#      provider = "ollama"
#      model = "gemma2:2b"
#      api_url = "http://localhost:11434"
#      timeout_seconds = 10
#
# 2. Gemini (Google Cloud AI)
#    - Cloud-based AI service
#    - Requires Google API key
#    - Get API key: https://makersuite.google.com/app/apikey
#    - Example configuration:
#      [ai]
#      provider = "gemini"
#      model = "gemini-pro"
#      api_key = "your-api-key-here"
#      timeout_seconds = 10
#
# ============================================================================
# Feature Toggles
# ============================================================================
#
# Enable or disable specific AI features:
#
# - natural_language_commands: Type "ai: <description>" to translate to shell commands
#   Example: "ai: list all files larger than 1MB"
#
# - error_explanation: Automatically explain command errors and suggest fixes
#   Triggers when a command exits with non-zero status
#
# - smart_autocomplete: Context-aware command suggestions
#   Includes current directory, git status, and recent commands
#
# - security_warnings: Warn about potentially dangerous commands
#   Detects patterns like "rm -rf", "chmod 777", "dd", etc.
#
# - command_explanation: Explain commands before execution (Ctrl+E)
#   Shows what each flag and argument does
#
# Set any feature to false to disable it:
# [features]
# natural_language_commands = false
#
# ============================================================================
# UI Configuration
# ============================================================================
#
# Customize the terminal appearance:
#
# - theme: Color scheme for the terminal
#   Available themes: "dracula", "solarized", "monokai", "gruvbox"
#
# - show_ai_sidebar: Show/hide the AI assistance sidebar
#   Toggle with Ctrl+B (configurable in keybindings)
#
# - font_size: Terminal font size (8-72)
#   Adjust for readability
#
# - sidebar_width: Width of AI sidebar in columns (20-100)
#   Adjust based on your screen size
#
# ============================================================================
# Keybindings
# ============================================================================
#
# Customize keyboard shortcuts:
#
# Format: "Ctrl+Key", "Alt+Key", "Shift+Key", or combinations
# Examples: "Ctrl+Space", "Alt+E", "Ctrl+Shift+B"
#
# Available keybindings:
# - ai_assist: Trigger AI natural language translation
# - explain_command: Explain the current command
# - toggle_sidebar: Show/hide the AI sidebar
#
# Note: Avoid conflicts with common terminal shortcuts
# (Ctrl+C, Ctrl+D, Ctrl+Z, etc.)
#
# ============================================================================
# Security Configuration
# ============================================================================
#
# Control what data is sent to AI providers:
#
# - sensitive_patterns: Regex patterns to filter from AI requests
#   Default patterns detect passwords, API keys, tokens, secrets
#   Add custom patterns to protect your sensitive data
#
# - directory_blacklist: Directories where AI features are disabled
#   Default: ~/.ssh, ~/.aws, ~/.gnupg
#   Add directories containing sensitive files
#
# - command_blacklist: Commands that are never sent to AI
#   Add commands that might contain sensitive information
#
# - allowed_env_vars: Environment variables that can be sent to AI
#   Default: PATH, HOME, SHELL, USER, LANG, PWD
#   Only these variables are included in AI context
#
# Example:
# [security]
# directory_blacklist = ["~/.ssh", "~/.aws", "~/.gnupg", "~/secrets"]
# command_blacklist = ["vault", "pass"]
# sensitive_patterns = ["password\\s*=", "api[_-]?key\\s*=", "token\\s*="]
#
# ============================================================================
# Troubleshooting
# ============================================================================
#
# If Nexterm is not working as expected:
#
# 1. Check AI provider is running (for Ollama: ollama serve)
# 2. Verify API key is correct (for Gemini)
# 3. Check network connectivity
# 4. Review logs in ~/.config/nexterm/nexterm.log
# 5. Try increasing timeout_seconds if requests are timing out
# 6. Ensure your shell is properly configured
#
# For more help, visit: https://github.com/nexterm/nexterm
# ============================================================================
"#,
            path.display(),
            toml_string
        );

        fs::write(path, commented_config)
            .with_context(|| format!("Failed to write config file: {}", path.display()))?;

        Ok(())
    }

    /// Save current configuration to file
    pub fn save(&self) -> Result<()> {
        let toml_string = toml::to_string_pretty(&self.config)
            .context("Failed to serialize config")?;

        fs::write(&self.path, toml_string)
            .with_context(|| format!("Failed to write config file: {}", self.path.display()))?;

        Ok(())
    }

    /// Reload configuration from file
    pub fn reload(&mut self) -> Result<()> {
        let contents = fs::read_to_string(&self.path)
            .with_context(|| format!("Failed to read config file: {}", self.path.display()))?;

        self.config = toml::from_str(&contents)
            .with_context(|| format!("Failed to parse config file: {}", self.path.display()))?;

        Ok(())
    }

    /// Get reference to current configuration
    pub fn get_config(&self) -> &Config {
        &self.config
    }

    /// Get mutable reference to current configuration
    pub fn get_config_mut(&mut self) -> &mut Config {
        &mut self.config
    }

    /// Get the config file path
    pub fn path(&self) -> &PathBuf {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.ai.provider, AiProviderType::Ollama);
        assert_eq!(config.ai.model, "gemma2:2b");
        assert!(config.features.natural_language_commands);
        assert!(config.features.error_explanation);
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let toml_string = toml::to_string(&config).unwrap();
        let deserialized: Config = toml::from_str(&toml_string).unwrap();

        assert_eq!(config.ai.provider, deserialized.ai.provider);
        assert_eq!(config.ai.model, deserialized.ai.model);
    }

    #[test]
    fn test_default_config_file_creation() {
        use tempfile::TempDir;

        // Create a temporary directory
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        // Create default config
        let config = Config::default();
        ConfigManager::create_default_config(&config_path, &config).unwrap();

        // Verify file was created
        assert!(config_path.exists());

        // Verify file can be read and parsed
        let contents = fs::read_to_string(&config_path).unwrap();
        assert!(!contents.is_empty());

        // Verify it contains comments
        assert!(contents.contains("Nexterm Configuration File"));
        assert!(contents.contains("AI Provider Configuration"));
        assert!(contents.contains("Feature Toggles"));
        assert!(contents.contains("Security Configuration"));
    assert!(contents.contains("Keybindings"));

        // Verify the TOML can be parsed
        let parsed: Config = toml::from_str(&contents).unwrap();
        assert_eq!(parsed.ai.provider, AiProviderType::Ollama);
        assert_eq!(parsed.ai.model, "gemma2:2b");
    }

    #[test]
    fn test_config_directory_creation() {
        use tempfile::TempDir;

        // Create a temporary directory
        let temp_dir = TempDir::new().unwrap();
        let nested_path = temp_dir.path().join("nested").join("dir").join("config.toml");

        // Verify parent directories don't exist
        assert!(!nested_path.parent().unwrap().exists());

        // Create default config (should create parent directories)
        let config = Config::default();
        ConfigManager::create_default_config(&nested_path, &config).unwrap();

        // Verify parent directories were created
        assert!(nested_path.parent().unwrap().exists());
        assert!(nested_path.exists());
    }

    #[test]
    fn test_default_config_values() {
        let config = Config::default();

        // Test AI config defaults
        assert_eq!(config.ai.provider, AiProviderType::Ollama);
        assert_eq!(config.ai.model, "gemma2:2b");
        assert_eq!(config.ai.api_url, Some("http://localhost:11434".to_string()));
        assert_eq!(config.ai.api_key, None);
        assert_eq!(config.ai.timeout_seconds, 10);

        // Test feature config defaults
        assert!(config.features.natural_language_commands);
        assert!(config.features.error_explanation);
        assert!(config.features.smart_autocomplete);
        assert!(config.features.security_warnings);
        assert!(config.features.command_explanation);

        // Test UI config defaults
        assert_eq!(config.ui.theme, "dracula");
        assert!(config.ui.show_ai_sidebar);
        assert_eq!(config.ui.font_size, 14);
        assert_eq!(config.ui.sidebar_width, 40);

        // Test keybindings defaults
        assert_eq!(config.keybindings.ai_assist, "Ctrl+Space");
        assert_eq!(config.keybindings.explain_command, "Ctrl+E");
        assert_eq!(config.keybindings.toggle_sidebar, "Ctrl+B");

        // Test security config defaults
        assert!(!config.security.sensitive_patterns.is_empty());
        assert!(!config.security.directory_blacklist.is_empty());
        assert!(config.security.command_blacklist.is_empty());
        assert!(!config.security.allowed_env_vars.is_empty());
    }

    #[test]
    fn test_config_file_contains_examples() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let config = Config::default();
        ConfigManager::create_default_config(&config_path, &config).unwrap();

        let contents = fs::read_to_string(&config_path).unwrap();

        // Verify Ollama examples are present
        assert!(contents.contains("ollama"));
        assert!(contents.contains("http://localhost:11434"));
        assert!(contents.contains("gemma2:2b"));

        // Verify Gemini examples are present
        assert!(contents.contains("gemini"));
        assert!(contents.contains("api_key"));

        // Verify feature descriptions are present
        assert!(contents.contains("natural_language_commands"));
        assert!(contents.contains("error_explanation"));
        assert!(contents.contains("smart_autocomplete"));

        // Verify security documentation is present
        assert!(contents.contains("sensitive_patterns"));
        assert!(contents.contains("directory_blacklist"));
        assert!(contents.contains("command_blacklist"));

        // Verify troubleshooting section is present
        assert!(contents.contains("Troubleshooting"));
    }

    // Property-based test generators
    prop_compose! {
        fn arb_ai_provider()(provider in prop::sample::select(&[AiProviderType::Ollama, AiProviderType::Gemini])) -> AiProviderType {
            provider
        }
    }

    prop_compose! {
        fn arb_ai_config()(
            provider in arb_ai_provider(),
            model in "[a-z0-9]{3,15}",
            timeout in 1u64..=300u64
        ) -> AiConfig {
            let (api_url, api_key) = match provider {
                AiProviderType::Ollama => (Some("http://localhost:11434".to_string()), None),
                AiProviderType::Gemini => (None, Some("test-api-key".to_string())),
            };
            AiConfig {
                provider,
                model,
                api_url,
                api_key,
                timeout_seconds: timeout,
            }
        }
    }

    prop_compose! {
        fn arb_feature_config()(
            nl in prop::bool::ANY,
            err in prop::bool::ANY,
            auto in prop::bool::ANY,
            sec in prop::bool::ANY,
            cmd in prop::bool::ANY
        ) -> FeatureConfig {
            FeatureConfig {
                natural_language_commands: nl,
                error_explanation: err,
                smart_autocomplete: auto,
                security_warnings: sec,
                command_explanation: cmd,
            }
        }
    }

    prop_compose! {
        fn arb_ui_config()(
            theme in "[a-z]{5,15}",
            show_sidebar in prop::bool::ANY,
            font_size in 8u16..=72u16,
            sidebar_width in 20u16..=100u16
        ) -> UiConfig {
            UiConfig {
                theme,
                show_ai_sidebar: show_sidebar,
                font_size,
                sidebar_width,
            }
        }
    }

    prop_compose! {
        fn arb_keybindings()(
            ai_assist in "Ctrl\\+[A-Z]",
            explain in "Ctrl\\+[A-Z]",
            toggle in "Ctrl\\+[A-Z]"
        ) -> KeyBindings {
            KeyBindings {
                ai_assist,
                explain_command: explain,
                toggle_sidebar: toggle,
            }
        }
    }

    fn arb_security_config() -> impl Strategy<Value = SecurityConfig> {
        Just(SecurityConfig {
            sensitive_patterns: default_sensitive_patterns(),
            directory_blacklist: default_directory_blacklist(),
            command_blacklist: vec![],
            allowed_env_vars: default_allowed_env_vars(),
        })
    }

    prop_compose! {
        fn arb_config()(
            ai in arb_ai_config(),
            features in arb_feature_config(),
            ui in arb_ui_config(),
            keybindings in arb_keybindings(),
            security in arb_security_config()
        ) -> Config {
            Config {
                ai,
                features,
                ui,
                keybindings,
                security,
            }
        }
    }

    // **Feature: nexterm, Property 44: Config serialization round-trip**
    // **Validates: Requirements 15.4**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_config_serialization_round_trip(config in arb_config()) {
            // Serialize to TOML
            let toml_string = toml::to_string(&config).unwrap();

            // Deserialize back
            let deserialized: Config = toml::from_str(&toml_string).unwrap();

            // Verify equivalence
            assert_eq!(config.ai.provider, deserialized.ai.provider);
            assert_eq!(config.ai.model, deserialized.ai.model);
            assert_eq!(config.ai.timeout_seconds, deserialized.ai.timeout_seconds);
            assert_eq!(config.features.natural_language_commands, deserialized.features.natural_language_commands);
            assert_eq!(config.features.error_explanation, deserialized.features.error_explanation);
            assert_eq!(config.ui.theme, deserialized.ui.theme);
            assert_eq!(config.ui.font_size, deserialized.ui.font_size);
            assert_eq!(config.ui.sidebar_width, deserialized.ui.sidebar_width);
            assert_eq!(config.keybindings.ai_assist, deserialized.keybindings.ai_assist);
        }

        // **Feature: nexterm, Property 7: Config reload applies changes**
        // **Validates: Requirements 3.5**
        #[test]
        fn test_config_reload_applies_changes(
            initial_config in arb_config(),
            modified_config in arb_config()
        ) {
            use std::io::Write;

            // Create a temporary config file
            let temp_dir = tempfile::tempdir().unwrap();
            let config_path = temp_dir.path().join("config.toml");

            // Write initial config
            let initial_toml = toml::to_string_pretty(&initial_config).unwrap();
            let mut file = fs::File::create(&config_path).unwrap();
            file.write_all(initial_toml.as_bytes()).unwrap();
            drop(file);

            // Create config manager with initial config
            let mut manager = ConfigManager {
                config: initial_config.clone(),
                path: config_path.clone(),
            };

            // Verify initial state
            assert_eq!(manager.get_config().ai.model, initial_config.ai.model);

            // Modify the config file
            let modified_toml = toml::to_string_pretty(&modified_config).unwrap();
            fs::write(&config_path, modified_toml).unwrap();

            // Reload configuration
            manager.reload().unwrap();

            // Verify changes were applied
            assert_eq!(manager.get_config().ai.provider, modified_config.ai.provider);
            assert_eq!(manager.get_config().ai.model, modified_config.ai.model);
            assert_eq!(manager.get_config().ui.theme, modified_config.ui.theme);
            assert_eq!(manager.get_config().ui.font_size, modified_config.ui.font_size);
        }
    }
}

impl ConfigManager {
    /// Validate configuration settings
    fn validate_config(config: &Config) -> Result<()> {
        // Validate timeout is reasonable
        if config.ai.timeout_seconds == 0 {
            anyhow::bail!("AI timeout_seconds must be greater than 0");
        }

        if config.ai.timeout_seconds > 300 {
            anyhow::bail!("AI timeout_seconds must be less than or equal to 300 (5 minutes)");
        }

        // Validate font size
        if config.ui.font_size < 8 || config.ui.font_size > 72 {
            anyhow::bail!("UI font_size must be between 8 and 72");
        }

        // Validate sidebar width
        if config.ui.sidebar_width < 20 || config.ui.sidebar_width > 100 {
            anyhow::bail!("UI sidebar_width must be between 20 and 100");
        }

        // Validate keybindings are not empty
        if config.keybindings.ai_assist.is_empty() {
            anyhow::bail!("Keybinding ai_assist cannot be empty");
        }
        if config.keybindings.explain_command.is_empty() {
            anyhow::bail!("Keybinding explain_command cannot be empty");
        }
        if config.keybindings.toggle_sidebar.is_empty() {
            anyhow::bail!("Keybinding toggle_sidebar cannot be empty");
        }

        // Validate API URL for Ollama
        if config.ai.provider == AiProviderType::Ollama && config.ai.api_url.is_none() {
            anyhow::bail!("API URL is required for Ollama provider");
        }

        // Validate API key for Gemini
        if config.ai.provider == AiProviderType::Gemini && config.ai.api_key.is_none() {
            anyhow::bail!("API key is required for Gemini provider");
        }

        Ok(())
    }

    /// Load configuration with validation
    pub fn load_with_validation() -> Result<Self> {
        let manager = Self::load()?;
        Self::validate_config(&manager.config)?;
        Ok(manager)
    }
}
