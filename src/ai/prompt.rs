use crate::ai::CommandContext;
use std::env;

/// Prompt template builder for AI requests
pub struct PromptBuilder;

impl PromptBuilder {
    /// Build a prompt for natural language command translation
    pub fn translate_command(nl_text: &str, context: &CommandContext) -> String {
        let context_info = Self::build_context_section(context);

        format!(
            r#"You are a terminal command assistant. Translate the following natural language description into a shell command.

{context_info}

User Request: {nl_text}

Respond with ONLY the shell command, no explanations or additional text. The command should be safe and appropriate for the current context."#,
            context_info = context_info,
            nl_text = nl_text
        )
    }

    /// Build a prompt for command explanation
    pub fn explain_command(command: &str, context: &CommandContext) -> String {
        let context_info = Self::build_context_section(context);

        format!(
            r#"You are a terminal command assistant. Explain the following shell command in clear, concise language.

{context_info}

Command: {command}

Provide:
1. A brief overview of what the command does
2. Explanation of each flag and argument
3. Any potential side effects or warnings
4. Common use cases

Keep the explanation clear and educational."#,
            context_info = context_info,
            command = command
        )
    }

    /// Build a prompt for error analysis
    pub fn analyze_error(command: &str, error: &str, exit_code: i32, context: &CommandContext) -> String {
        let context_info = Self::build_context_section(context);

        format!(
            r#"You are a terminal command assistant. Analyze the following command error and provide helpful guidance.

{context_info}

Command: {command}
Exit Code: {exit_code}
Error Output:
{error}

Provide:
1. A clear explanation of what went wrong
2. The most likely cause of the error
3. A suggested fix or corrected command
4. Links to relevant documentation if applicable

Format your response as:
EXPLANATION: [your explanation]
SUGGESTED_FIX: [corrected command or fix]
DOCS: [relevant documentation links, one per line]"#,
            context_info = context_info,
            command = command,
            exit_code = exit_code,
            error = error
        )
    }

    /// Build a prompt for autocomplete suggestions
    pub fn suggest_completion(partial: &str, context: &CommandContext) -> String {
        let context_info = Self::build_context_section(context);

        format!(
            r#"You are a terminal command assistant. Suggest completions for the following partial command.

{context_info}

Partial Command: {partial}

Based on the context (current directory, git status, recent commands), suggest 3-5 relevant command completions.
Consider:
- Common commands used in this directory
- Git operations if in a repository
- File and directory names that might be relevant
- Command flags and options

Respond with one suggestion per line, no explanations. Each suggestion should be a complete, executable command."#,
            context_info = context_info,
            partial = partial
        )
    }

    /// Build a prompt for danger assessment
    pub fn assess_danger(command: &str) -> String {
        format!(
            r#"You are a terminal security assistant. Assess the danger level of the following command.

Command: {command}

Analyze the command for potential risks such as:
- Data loss (rm, dd, mkfs, etc.)
- System damage (chmod, chown on critical files)
- Security risks (exposing sensitive data, running untrusted code)
- Irreversible operations

Provide your assessment in this format:
DANGEROUS: [yes/no]
RISK_LEVEL: [safe/low/medium/high/critical]
CONSEQUENCES: [list potential consequences, one per line]
SAFER_ALTERNATIVE: [suggest a safer alternative if applicable]

Be conservative in your assessment - err on the side of caution."#,
            command = command
        )
    }

    /// Build the context section for prompts
    fn build_context_section(context: &CommandContext) -> String {
        let mut sections = Vec::new();

        // Operating system
        sections.push(format!("Operating System: {}", Self::get_os_name()));

        // Shell
        if let Ok(shell) = env::var("SHELL") {
            sections.push(format!("Shell: {}", shell));
        }

        // Current directory
        sections.push(format!("Current Directory: {}", context.cwd.display()));

        // Git branch
        if let Some(ref branch) = context.git_branch {
            sections.push(format!("Git Branch: {}", branch));
        }

        // Recent commands
        if !context.recent_commands.is_empty() {
            sections.push("Recent Commands:".to_string());
            for (i, cmd) in context.recent_commands.iter().take(5).enumerate() {
                sections.push(format!("  {}. {}", i + 1, cmd));
            }
        }

        // Environment variables (selected)
        if !context.env_vars.is_empty() {
            sections.push("Environment:".to_string());
            for (key, value) in context.env_vars.iter() {
                sections.push(format!("  {}={}", key, value));
            }
        }

        format!("Context:\n{}", sections.join("\n"))
    }

    /// Get the operating system name
    fn get_os_name() -> &'static str {
        if cfg!(target_os = "linux") {
            "Linux"
        } else if cfg!(target_os = "macos") {
            "macOS"
        } else if cfg!(target_os = "windows") {
            "Windows"
        } else {
            "Unknown"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::path::PathBuf;

    fn create_test_context() -> CommandContext {
        let mut env_vars = HashMap::new();
        env_vars.insert("PATH".to_string(), "/usr/bin:/bin".to_string());
        env_vars.insert("HOME".to_string(), "/home/user".to_string());

        CommandContext::new(PathBuf::from("/home/user/project"))
            .with_git_branch(Some("main".to_string()))
            .with_recent_commands(vec![
                "git status".to_string(),
                "cargo build".to_string(),
                "ls -la".to_string(),
            ])
            .with_env_vars(env_vars)
    }

    #[test]
    fn test_translate_command_prompt() {
        let context = create_test_context();
        let prompt = PromptBuilder::translate_command("list all files", &context);

        assert!(prompt.contains("list all files"));
        assert!(prompt.contains("Context:"));
        assert!(prompt.contains("/home/user/project"));
        assert!(prompt.contains("main"));
        assert!(prompt.contains("git status"));
    }

    #[test]
    fn test_explain_command_prompt() {
        let context = create_test_context();
        let prompt = PromptBuilder::explain_command("ls -la", &context);

        assert!(prompt.contains("ls -la"));
        assert!(prompt.contains("Context:"));
        assert!(prompt.contains("Explain"));
        assert!(prompt.contains("flag"));
    }

    #[test]
    fn test_analyze_error_prompt() {
        let context = create_test_context();
        let prompt = PromptBuilder::analyze_error(
            "cat missing.txt",
            "No such file or directory",
            1,
            &context,
        );

        assert!(prompt.contains("cat missing.txt"));
        assert!(prompt.contains("No such file or directory"));
        assert!(prompt.contains("Exit Code: 1"));
        assert!(prompt.contains("EXPLANATION:"));
        assert!(prompt.contains("SUGGESTED_FIX:"));
    }

    #[test]
    fn test_suggest_completion_prompt() {
        let context = create_test_context();
        let prompt = PromptBuilder::suggest_completion("git ", &context);

        assert!(prompt.contains("git "));
        assert!(prompt.contains("Context:"));
        assert!(prompt.contains("main"));
        assert!(prompt.contains("completions"));
    }

    #[test]
    fn test_assess_danger_prompt() {
        let prompt = PromptBuilder::assess_danger("rm -rf /");

        assert!(prompt.contains("rm -rf /"));
        assert!(prompt.contains("DANGEROUS:"));
        assert!(prompt.contains("RISK_LEVEL:"));
        assert!(prompt.contains("CONSEQUENCES:"));
        assert!(prompt.contains("SAFER_ALTERNATIVE:"));
    }

    #[test]
    fn test_context_includes_os() {
        let context = create_test_context();
        let prompt = PromptBuilder::translate_command("test", &context);

        // Should include OS name
        assert!(
            prompt.contains("Linux") ||
            prompt.contains("macOS") ||
            prompt.contains("Windows")
        );
    }

    #[test]
    fn test_context_includes_git_branch() {
        let context = create_test_context();
        let prompt = PromptBuilder::translate_command("test", &context);

        assert!(prompt.contains("Git Branch: main"));
    }

    #[test]
    fn test_context_without_git_branch() {
        let context = CommandContext::new(PathBuf::from("/tmp"));
        let prompt = PromptBuilder::translate_command("test", &context);

        assert!(!prompt.contains("Git Branch:"));
    }

    #[test]
    fn test_context_includes_recent_commands() {
        let context = create_test_context();
        let prompt = PromptBuilder::translate_command("test", &context);

        assert!(prompt.contains("Recent Commands:"));
        assert!(prompt.contains("git status"));
        assert!(prompt.contains("cargo build"));
        assert!(prompt.contains("ls -la"));
    }

    #[test]
    fn test_context_includes_env_vars() {
        let context = create_test_context();
        let prompt = PromptBuilder::translate_command("test", &context);

        assert!(prompt.contains("Environment:"));
        assert!(prompt.contains("PATH="));
        assert!(prompt.contains("HOME="));
    }

    #[test]
    fn test_context_limits_recent_commands() {
        let mut context = CommandContext::new(PathBuf::from("/tmp"));
        let commands: Vec<String> = (0..10).map(|i| format!("command{}", i)).collect();
        context = context.with_recent_commands(commands);

        let prompt = PromptBuilder::translate_command("test", &context);

        // Should only include first 5 commands
        assert!(prompt.contains("command0"));
        assert!(prompt.contains("command4"));
        assert!(!prompt.contains("command5"));
    }

    #[test]
    fn test_danger_assessment_no_context() {
        let prompt = PromptBuilder::assess_danger("rm -rf /");

        // Danger assessment doesn't need context
        assert!(!prompt.contains("Context:"));
        assert!(prompt.contains("rm -rf /"));
    }

    #[test]
    fn test_prompt_format_consistency() {
        let context = create_test_context();

        // All prompts should have consistent structure
        let translate = PromptBuilder::translate_command("test", &context);
        let explain = PromptBuilder::explain_command("test", &context);
        let error = PromptBuilder::analyze_error("test", "error", 1, &context);
        let complete = PromptBuilder::suggest_completion("test", &context);

        // All should include context
        assert!(translate.contains("Context:"));
        assert!(explain.contains("Context:"));
        assert!(error.contains("Context:"));
        assert!(complete.contains("Context:"));
    }

    #[test]
    fn test_empty_context() {
        let context = CommandContext::new(PathBuf::from("/tmp"));
        let prompt = PromptBuilder::translate_command("test", &context);

        // Should still work with minimal context
        assert!(prompt.contains("Context:"));
        assert!(prompt.contains("/tmp"));
        assert!(!prompt.contains("Git Branch:"));
        assert!(!prompt.contains("Recent Commands:"));
    }
}
