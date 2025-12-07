use crate::config::settings::SecurityConfig;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Data sanitizer for removing sensitive information before sending to AI
pub struct DataSanitizer {
    patterns: Vec<Regex>,
    directory_blacklist: HashSet<String>,
    command_blacklist: HashSet<String>,
    allowed_env_vars: HashSet<String>,
}

impl DataSanitizer {
    /// Create a new data sanitizer from security configuration
    pub fn new(config: &SecurityConfig) -> Self {
        let patterns = config
            .sensitive_patterns
            .iter()
            .filter_map(|pattern| Regex::new(pattern).ok())
            .collect();

        let directory_blacklist = config
            .directory_blacklist
            .iter()
            .map(|dir| Self::expand_tilde(dir))
            .collect();

        let command_blacklist = config.command_blacklist.iter().cloned().collect();

        let allowed_env_vars = config.allowed_env_vars.iter().cloned().collect();

        Self {
            patterns,
            directory_blacklist,
            command_blacklist,
            allowed_env_vars,
        }
    }

    /// Expand tilde (~) in paths to the user's home directory
    fn expand_tilde(path: &str) -> String {
        if path.starts_with('~') {
            if let Some(home) = dirs::home_dir() {
                return path.replacen('~', &home.to_string_lossy(), 1);
            }
        }
        path.to_string()
    }

    /// Sanitize a command by removing sensitive patterns
    pub fn sanitize_command(&self, cmd: &str) -> String {
        let mut sanitized = cmd.to_string();

        for pattern in &self.patterns {
            sanitized = pattern.replace_all(&sanitized, "[REDACTED]").to_string();
        }

        sanitized
    }

    /// Sanitize command history
    pub fn sanitize_history(&self, history: &[String]) -> Vec<String> {
        history
            .iter()
            .filter(|cmd| !self.is_blacklisted_command(cmd))
            .map(|cmd| self.sanitize_command(cmd))
            .collect()
    }

    /// Sanitize environment variables
    pub fn sanitize_env(&self, env: &HashMap<String, String>) -> HashMap<String, String> {
        env.iter()
            .filter(|(key, _)| self.allowed_env_vars.contains(key.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Check if a directory is in the sensitive directory blacklist
    pub fn is_sensitive_directory(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy();

        for blacklisted in &self.directory_blacklist {
            if path_str.starts_with(blacklisted) || path_str.contains(blacklisted) {
                return true;
            }
        }

        false
    }

    /// Check if a command is in the command blacklist
    fn is_blacklisted_command(&self, cmd: &str) -> bool {
        for blacklisted in &self.command_blacklist {
            if cmd.contains(blacklisted) {
                return true;
            }
        }
        false
    }

    /// Check if a command should be sent to AI (not blacklisted and not in sensitive directory)
    pub fn should_send_to_ai(&self, cmd: &str, cwd: &Path) -> bool {
        !self.is_blacklisted_command(cmd) && !self.is_sensitive_directory(cwd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn create_test_config() -> SecurityConfig {
        SecurityConfig {
            sensitive_patterns: vec![
                r"password\s*=\s*\S+".to_string(),
                r"api[_-]?key\s*=\s*\S+".to_string(),
                r"token\s*=\s*\S+".to_string(),
                r"--password\s+\S+".to_string(),
            ],
            directory_blacklist: vec![
                "~/.ssh".to_string(),
                "~/.aws".to_string(),
                "/etc/secrets".to_string(),
            ],
            command_blacklist: vec!["secret-command".to_string(), "private-tool".to_string()],
            allowed_env_vars: vec![
                "PATH".to_string(),
                "HOME".to_string(),
                "SHELL".to_string(),
                "USER".to_string(),
            ],
        }
    }

    #[test]
    fn test_sanitizer_creation() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        assert_eq!(sanitizer.patterns.len(), 4);
        assert!(sanitizer.directory_blacklist.len() >= 3);
        assert_eq!(sanitizer.command_blacklist.len(), 2);
        assert_eq!(sanitizer.allowed_env_vars.len(), 4);
    }

    #[test]
    fn test_sanitize_password() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        let cmd = "mysql -u root password=secret123";
        let sanitized = sanitizer.sanitize_command(cmd);

        assert!(sanitized.contains("[REDACTED]"));
        assert!(!sanitized.contains("secret123"));
    }

    #[test]
    fn test_sanitize_api_key() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        let cmd = "curl -H 'api_key=abc123' https://api.example.com";
        let sanitized = sanitizer.sanitize_command(cmd);

        assert!(sanitized.contains("[REDACTED]"));
        assert!(!sanitized.contains("abc123"));
    }

    #[test]
    fn test_sanitize_token() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        let cmd = "git push --token=ghp_1234567890";
        let sanitized = sanitizer.sanitize_command(cmd);

        assert!(sanitized.contains("[REDACTED]"));
        assert!(!sanitized.contains("ghp_1234567890"));
    }

    #[test]
    fn test_sanitize_password_flag() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        let cmd = "psql --password mypass123";
        let sanitized = sanitizer.sanitize_command(cmd);

        assert!(sanitized.contains("[REDACTED]"));
        assert!(!sanitized.contains("mypass123"));
    }

    #[test]
    fn test_sanitize_history() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        let history = vec![
            "ls -la".to_string(),
            "mysql password=secret".to_string(),
            "git status".to_string(),
            "secret-command --flag".to_string(),
        ];

        let sanitized = sanitizer.sanitize_history(&history);

        // Should have 3 commands (one blacklisted)
        assert_eq!(sanitized.len(), 3);
        assert!(sanitized[0] == "ls -la");
        assert!(sanitized[1].contains("[REDACTED]"));
        assert!(sanitized[2] == "git status");
    }

    #[test]
    fn test_sanitize_env() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        let mut env = HashMap::new();
        env.insert("PATH".to_string(), "/usr/bin".to_string());
        env.insert("HOME".to_string(), "/home/user".to_string());
        env.insert("API_KEY".to_string(), "secret123".to_string());
        env.insert("AWS_SECRET".to_string(), "aws_secret".to_string());

        let sanitized = sanitizer.sanitize_env(&env);

        // Should only have allowed vars
        assert_eq!(sanitized.len(), 2);
        assert!(sanitized.contains_key("PATH"));
        assert!(sanitized.contains_key("HOME"));
        assert!(!sanitized.contains_key("API_KEY"));
        assert!(!sanitized.contains_key("AWS_SECRET"));
    }

    #[test]
    fn test_is_sensitive_directory() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        // Test with expanded paths
        if let Some(home) = dirs::home_dir() {
            let ssh_dir = home.join(".ssh");
            assert!(sanitizer.is_sensitive_directory(&ssh_dir));

            let aws_dir = home.join(".aws");
            assert!(sanitizer.is_sensitive_directory(&aws_dir));
        }

        let secrets_dir = Path::new("/etc/secrets");
        assert!(sanitizer.is_sensitive_directory(secrets_dir));

        let normal_dir = Path::new("/home/user/projects");
        assert!(!sanitizer.is_sensitive_directory(normal_dir));
    }

    #[test]
    fn test_is_blacklisted_command() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        assert!(sanitizer.is_blacklisted_command("secret-command --flag"));
        assert!(sanitizer.is_blacklisted_command("run private-tool"));
        assert!(!sanitizer.is_blacklisted_command("ls -la"));
        assert!(!sanitizer.is_blacklisted_command("git status"));
    }

    #[test]
    fn test_should_send_to_ai() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        let normal_dir = Path::new("/home/user/projects");
        assert!(sanitizer.should_send_to_ai("ls -la", normal_dir));

        // Blacklisted command
        assert!(!sanitizer.should_send_to_ai("secret-command", normal_dir));

        // Sensitive directory
        if let Some(home) = dirs::home_dir() {
            let ssh_dir = home.join(".ssh");
            assert!(!sanitizer.should_send_to_ai("ls -la", &ssh_dir));
        }
    }

    #[test]
    fn test_clean_command_not_modified() {
        let config = create_test_config();
        let sanitizer = DataSanitizer::new(&config);

        let cmd = "git status";
        let sanitized = sanitizer.sanitize_command(cmd);

        assert_eq!(sanitized, cmd);
    }
}


#[cfg(test)]
mod property_tests {
    use super::tests::create_test_config;
    use super::*;
    use proptest::prelude::*;

    // Generate random commands with potential sensitive data
    prop_compose! {
        fn command_with_secret()(
            cmd in "[a-z]{3,10}",
            secret_type in prop::sample::select(&["password", "api_key", "token"]),
            secret_value in "[a-zA-Z0-9]{8,16}"
        ) -> String {
            format!("{} {}={}", cmd, secret_type, secret_value)
        }
    }

    // Generate random environment variable names
    prop_compose! {
        fn env_var_name()(name in "[A-Z_]{3,15}") -> String {
            name
        }
    }

    // **Feature: nexterm, Property 24: Sensitive data is sanitized**
    // **Validates: Requirements 10.1**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_sensitive_patterns_are_removed(data in command_with_secret()) {
            let config = create_test_config();
            let sanitizer = DataSanitizer::new(&config);

            let sanitized = sanitizer.sanitize_command(&data);

            // The sanitized command should contain [REDACTED]
            prop_assert!(
                sanitized.contains("[REDACTED]"),
                "Sensitive data should be redacted in: {}",
                data
            );

            // The original secret value should not be present
            // Extract the secret value from the original command
            if let Some(equals_pos) = data.rfind('=') {
                let secret_value = &data[equals_pos + 1..];
                prop_assert!(
                    !sanitized.contains(secret_value),
                    "Secret value '{}' should not appear in sanitized output",
                    secret_value
                );
            }
        }
    }

    // **Feature: nexterm, Property 26: Sensitive environment variables are filtered**
    // **Validates: Requirements 10.4**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_env_vars_filtered(
            allowed_count in 1usize..5usize,
            disallowed_count in 1usize..5usize
        ) {
            let config = create_test_config();
            let sanitizer = DataSanitizer::new(&config);

            let mut env = HashMap::new();

            // Add allowed vars
            let allowed_vars = vec!["PATH", "HOME", "SHELL", "USER"];
            for i in 0..allowed_count.min(allowed_vars.len()) {
                env.insert(allowed_vars[i].to_string(), format!("value{}", i));
            }

            // Add disallowed vars
            for i in 0..disallowed_count {
                env.insert(format!("SECRET_{}", i), format!("secret{}", i));
            }

            let sanitized = sanitizer.sanitize_env(&env);

            // All keys in sanitized should be in allowed list
            for key in sanitized.keys() {
                prop_assert!(
                    config.allowed_env_vars.contains(key),
                    "Key '{}' should not be in sanitized env",
                    key
                );
      }

            // No disallowed keys should be present
            for i in 0..disallowed_count {
                let key = format!("SECRET_{}", i);
                prop_assert!(
                    !sanitized.contains_key(&key),
                    "Disallowed key '{}' should not be in sanitized env",
                    key
                );
            }
        }
    }

    // **Feature: nexterm, Property 27: Blacklisted commands are never sent to AI**
    // **Validates: Requirements 10.5**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_blacklisted_commands_filtered(
            prefix in "[a-z]{2,8}",
            suffix in "[a-z]{2,8}"
        ) {
            let config = SecurityConfig {
                sensitive_patterns: vec![],
                directory_blacklist: vec![],
                command_blacklist: vec!["blacklisted".to_string()],
                allowed_env_vars: vec![],
            };
            let sanitizer = DataSanitizer::new(&config);

            // Command containing blacklisted term
            let blacklisted_cmd = format!("{} blacklisted {}", prefix, suffix);
            prop_assert!(
                !sanitizer.should_send_to_ai(&blacklisted_cmd, Path::new("/tmp")),
   "Blacklisted command should not be sent to AI"
            );

            // Command not containing blacklisted term
            let normal_cmd = format!("{} normal {}", prefix, suffix);
            prop_assert!(
                sanitizer.should_send_to_ai(&normal_cmd, Path::new("/tmp")),
                "Normal command should be sent to AI"
            );
        }
    }

    // **Feature: nexterm, Property 25: Blacklisted directories disable AI**
    // **Validates: Requirements 10.2**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_blacklisted_directories_disable_ai(
            cmd in "[a-z]{3,10}( [a-z]{3,10}){0,2}"
        ) {
            let config = SecurityConfig {
                sensitive_patterns: vec![],
                directory_blacklist: vec!["/sensitive".to_string()],
                command_blacklist: vec![],
                allowed_env_vars: vec![],
            };
            let sanitizer = DataSanitizer::new(&config);

            // In sensitive directory
            let sensitive_dir = Path::new("/sensitive/subdir");
            prop_assert!(
                sanitizer.is_sensitive_directory(sensitive_dir),
                "Directory should be marked as sensitive"
            );
            prop_assert!(
                !sanitizer.should_send_to_ai(&cmd, sensitive_dir),
                "Commands in sensitive directory should not be sent to AI"
            );

            // In normal directory
            let normal_dir = Path::new("/home/user/projects");
            prop_assert!(
                !sanitizer.is_sensitive_directory(normal_dir),
                "Directory should not be marked as sensitive"
            );
            prop_assert!(
                sanitizer.should_send_to_ai(&cmd, normal_dir),
                "Commands in normal directory should be sent to AI"
            );
        }
    }
}
