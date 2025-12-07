use clap::Parser;
use std::path::PathBuf;

/// Nexterm - AI-Powered Terminal Emulator
#[derive(Parser, Debug)]
#[command(name = "nexterm")]
#[command(author = "Nexterm Contributors")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "A modern terminal emulator with AI-powered assistance", long_about = None)]
struct Cli {
    /// Path to custom configuration file
    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,

    /// Shell to use (overrides default shell detection)
    #[arg(short, long, value_name = "SHELL")]
    shell: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn test_cli_no_arguments() {
        // Test that CLI can be created with no arguments
        let cli = Cli::try_parse_from(&["nexterm"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert!(cli.config.is_none());
        assert!(cli.shell.is_none());
    }

    #[test]
    fn test_cli_config_flag() {
        // Test --config flag
        let cli = Cli::try_parse_from(&["nexterm", "--config", "/path/to/config.toml"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/path/to/config.toml")));
        assert!(cli.shell.is_none());
    }

    #[test]
    fn test_cli_config_flag_short() {
        // Test -c flag (short form)
        let cli = Cli::try_parse_from(&["nexterm", "-c", "/path/to/config.toml"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/path/to/config.toml")));
    }

    #[test]
    fn test_cli_shell_flag() {
        // Test --shell flag
        let cli = Cli::try_parse_from(&["nexterm", "--shell", "/bin/zsh"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert!(cli.config.is_none());
        assert_eq!(cli.shell, Some("/bin/zsh".to_string()));
    }

    #[test]
    fn test_cli_shell_flag_short() {
        // Test -s flag (short form)
        let cli = Cli::try_parse_from(&["nexterm", "-s", "/bin/bash"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.shell, Some("/bin/bash".to_string()));
    }

    #[test]
    fn test_cli_both_flags() {
        // Test both --config and --shell flags together
        let cli = Cli::try_parse_from(&[
            "nexterm",
            "--config", "/path/to/config.toml",
            "--shell", "/bin/fish"
        ]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/path/to/config.toml")));
        assert_eq!(cli.shell, Some("/bin/fish".to_string()));
    }

    #[test]
    fn test_cli_version_flag() {
        // Test --version flag
        let result = Cli::try_parse_from(&["nexterm", "--version"]);
        // Version flag causes early exit, so this will be an error
        assert!(result.is_err());

        let err = result.unwrap_err();
        // Check that it's a display help/version error (not a parsing error)
        assert_eq!(err.kind(), clap::error::ErrorKind::DisplayVersion);
    }

    #[test]
    fn test_cli_help_flag() {
        // Test --help flag
        let result = Cli::try_parse_from(&["nexterm", "--help"]);
        assert!(result.is_err());

        let err = result.unwrap_err();
        // Check that it's a display help error
        assert_eq!(err.kind(), clap::error::ErrorKind::DisplayHelp);
    }

    #[test]
    fn test_cli_invalid_flag() {
        // Test invalid flag
        let result = Cli::try_parse_from(&["nexterm", "--invalid-flag"]);
        assert!(result.is_err());

        let err = result.unwrap_err();
        // Check that it's an unknown argument error
        assert_eq!(err.kind(), clap::error::ErrorKind::UnknownArgument);
    }

    #[test]
    fn test_cli_command_metadata() {
        // Test that command metadata is set correctly
        let cmd = Cli::command();

        assert_eq!(cmd.get_name(), "nexterm");
        assert!(cmd.get_version().is_some());
        assert!(cmd.get_about().is_some());
    }

    #[test]
    fn test_cli_config_flag_requires_value() {
        // Test that --config requires a value
        let result = Cli::try_parse_from(&["nexterm", "--config"]);
        assert!(result.is_err());

        let err = result.unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn test_cli_shell_flag_requires_value() {
        // Test that --shell requires a value
        let result = Cli::try_parse_from(&["nexterm", "--shell"]);
        assert!(result.is_err());

        let err = result.unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn test_cli_config_with_spaces_in_path() {
        // Test config path with spaces
        let cli = Cli::try_parse_from(&["nexterm", "--config", "/path/to/my config.toml"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/path/to/my config.toml")));
    }

    #[test]
    fn test_cli_shell_with_arguments() {
        // Test shell with arguments (should be treated as a single string)
        let cli = Cli::try_parse_from(&["nexterm", "--shell", "/bin/bash -l"]);
        assert!(cli.is_ok());

        let cli = cli.unwrap();
        assert_eq!(cli.shell, Some("/bin/bash -l".to_string()));
    }
}
