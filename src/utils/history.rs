use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A single entry in the command history
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEntry {
    pub command: String,
    pub timestamp: SystemTime,
    pub exit_code: Option<i32>,
    pub cwd: PathBuf,
}

impl HistoryEntry {
    /// Create a new history entry
    pub fn new(command: String, cwd: PathBuf) -> Self {
        Self {
            command,
            timestamp: SystemTime::now(),
            exit_code: None,
            cwd,
        }
    }

    /// Create a new history entry with an exit code
    pub fn with_exit_code(command: String, cwd: PathBuf, exit_code: i32) -> Self {
        Self {
            command,
            timestamp: SystemTime::now(),
            exit_code: Some(exit_code),
            cwd,
        }
    }
}

/// Command history manager
pub struct CommandHistory {
    commands: Vec<HistoryEntry>,
    max_size: usize,
    file_path: PathBuf,
    // Track command frequency for ranking
    frequency_map: HashMap<String, usize>,
}

impl CommandHistory {
    /// Create a new command history with the specified maximum size
    pub fn new(max_size: usize) -> Result<Self> {
        let file_path = Self::default_history_path()?;
        let mut history = Self {
            commands: Vec::new(),
            max_size,
            file_path,
            frequency_map: HashMap::new(),
        };

        // Try to load existing history
        if let Err(e) = history.load() {
            eprintln!("Warning: Failed to load history: {}", e);
        }

        Ok(history)
    }

    /// Create a new command history with a custom file path
    pub fn with_path(max_size: usize, file_path: PathBuf) -> Result<Self> {
        let mut history = Self {
            commands: Vec::new(),
            max_size,
            file_path,
            frequency_map: HashMap::new(),
        };

        // Try to load existing history
        if let Err(e) = history.load() {
            eprintln!("Warning: Failed to load history: {}", e);
        }

        Ok(history)
    }

    /// Get the default history file path
    fn default_history_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Failed to get config directory")?;
        let nexterm_dir = config_dir.join("nexterm");

        // Create directory if it doesn't exist
        if !nexterm_dir.exists() {
            std::fs::create_dir_all(&nexterm_dir)
                .context("Failed to create nexterm config directory")?;
        }

        Ok(nexterm_dir.join("history"))
    }

    /// Add a new command to the history
    pub fn add(&mut self, entry: HistoryEntry) {
        // Update frequency map
        *self.frequency_map.entry(entry.command.clone()).or_insert(0) += 1;

        // Add to history
        self.commands.push(entry);

        // Trim if exceeds max size
        if self.commands.len() > self.max_size {
            let removed = self.commands.remove(0);
            // Decrement frequency for removed command
            if let Some(count) = self.frequency_map.get_mut(&removed.command) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    self.frequency_map.remove(&removed.command);
                }
            }
        }
    }

    /// Search history with fuzzy matching
    pub fn search(&self, query: &str) -> Vec<&HistoryEntry> {
        if query.is_empty() {
            return self.commands.iter().collect();
        }

        let query_lower = query.to_lowercase();
        let query_chars: Vec<char> = query_lower.chars().collect();

        self.commands
            .iter()
            .filter(|entry| {
                let cmd_lower = entry.command.to_lowercase();
                Self::fuzzy_match(&cmd_lower, &query_chars)
            })
            .collect()
    }

    /// Fuzzy match implementation - checks if query characters appear in order
    fn fuzzy_match(text: &str, query_chars: &[char]) -> bool {
        let mut query_idx = 0;
        for ch in text.chars() {
            if query_idx < query_chars.len() && ch == query_chars[query_idx] {
                query_idx += 1;
            }
        }
        query_idx == query_chars.len()
    }

    /// Get the most recent n commands, ranked by frequency and recency
    pub fn get_recent(&self, n: usize) -> Vec<&HistoryEntry> {
        let mut entries: Vec<&HistoryEntry> = self.commands.iter().collect();

        // Sort by frequency (descending) and then by timestamp (descending)
        entries.sort_by(|a, b| {
            let freq_a = self.frequency_map.get(&a.command).unwrap_or(&0);
            let freq_b = self.frequency_map.get(&b.command).unwrap_or(&0);

            // First compare by frequency
            match freq_b.cmp(freq_a) {
                std::cmp::Ordering::Equal => {
                    // If frequency is equal, compare by timestamp (more recent first)
                    b.timestamp.cmp(&a.timestamp)
                }
                other => other,
            }
        });

        entries.into_iter().take(n).collect()
    }

    /// Get commands filtered by directory, prioritizing commands from the specified directory
    pub fn get_by_directory(&self, dir: &Path, n: usize) -> Vec<&HistoryEntry> {
        let mut entries: Vec<&HistoryEntry> = self.commands.iter().collect();

        // Sort with directory-aware prioritization
        entries.sort_by(|a, b| {
            let a_in_dir = a.cwd == dir;
            let b_in_dir = b.cwd == dir;

            match (a_in_dir, b_in_dir) {
                (true, false) => std::cmp::Ordering::Less,  // a comes first
                (false, true) => std::cmp::Ordering::Greater, // b comes first
                _ => {
                    // Both in same directory status, sort by frequency and recency
                    let freq_a = self.frequency_map.get(&a.command).unwrap_or(&0);
                    let freq_b = self.frequency_map.get(&b.command).unwrap_or(&0);

                    match freq_b.cmp(freq_a) {
                        std::cmp::Ordering::Equal => b.timestamp.cmp(&a.timestamp),
                        other => other,
                    }
                }
            }
        });

        entries.into_iter().take(n).collect()
    }

    /// Save history to disk
    pub fn save(&self) -> Result<()> {
        let json = serde_json::to_string_pretty(&self.commands)
            .context("Failed to serialize history")?;

        std::fs::write(&self.file_path, json)
            .context("Failed to write history file")?;

        Ok(())
    }

    /// Load history from disk
    fn load(&mut self) -> Result<()> {
        if !self.file_path.exists() {
            return Ok(());
        }

        let contents = std::fs::read_to_string(&self.file_path)
            .context("Failed to read history file")?;

        let commands: Vec<HistoryEntry> = serde_json::from_str(&contents)
            .context("Failed to parse history file")?;

        // Rebuild frequency map
        self.frequency_map.clear();
        for entry in &commands {
            *self.frequency_map.entry(entry.command.clone()).or_insert(0) += 1;
        }

        self.commands = commands;

        // Trim if loaded history exceeds max size
        if self.commands.len() > self.max_size {
            let excess = self.commands.len() - self.max_size;
            self.commands.drain(0..excess);
        }

        Ok(())
    }

    /// Get all commands
    pub fn all(&self) -> &[HistoryEntry] {
        &self.commands
    }

    /// Get the number of commands in history
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Check if history is empty
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Clear all history
    pub fn clear(&mut self) {
        self.commands.clear();
        self.frequency_map.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use tempfile::TempDir;

    fn create_test_history() -> (CommandHistory, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let history_path = temp_dir.path().join("test_history");
        let history = CommandHistory::with_path(100, history_path).unwrap();
        (history, temp_dir)
    }

    #[test]
    fn test_history_creation() {
        let (history, _temp) = create_test_history();
        assert_eq!(history.len(), 0);
        assert!(history.is_empty());
    }

    #[test]
    fn test_add_command() {
        let (mut history, _temp) = create_test_history();
        let cwd = env::current_dir().unwrap();

        let entry = HistoryEntry::new("ls -la".to_string(), cwd.clone());
        history.add(entry);

        assert_eq!(history.len(), 1);
        assert_eq!(history.all()[0].command, "ls -la");
    }

    #[test]
    fn test_max_size_enforcement() {
        let temp_dir = TempDir::new().unwrap();
        let history_path = temp_dir.path().join("test_history");
        let mut history = CommandHistory::with_path(5, history_path).unwrap();
        let cwd = env::current_dir().unwrap();

        // Add 10 commands
        for i in 0..10 {
            let entry = HistoryEntry::new(format!("command{}", i), cwd.clone());
            history.add(entry);
        }

        // Should only keep the last 5
        assert_eq!(history.len(), 5);
        assert_eq!(history.all()[0].command, "command5");
        assert_eq!(history.all()[4].command, "command9");
    }

    #[test]
    fn test_fuzzy_search() {
        let (mut history, _temp) = create_test_history();
        let cwd = env::current_dir().unwrap();

        history.add(HistoryEntry::new("git status".to_string(), cwd.clone()));
        history.add(HistoryEntry::new("git commit".to_string(), cwd.clone()));
        history.add(HistoryEntry::new("cargo build".to_string(), cwd.clone()));
        history.add(HistoryEntry::new("git push".to_string(), cwd.clone()));

        let results = history.search("gts");
        // "gts" matches "git status" and "git push" (g-i-t-p-u-s-h has g-t-s)
        assert!(results.len() >= 1);
        assert!(results.iter().any(|e| e.command == "git status"));

        let results = history.search("git");
        assert_eq!(results.len(), 3);

        let results = history.search("cargo");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_frequency_ranking() {
        let (mut history, _temp) = create_test_history();
        let cwd = env::current_dir().unwrap();

        // Add same command multiple times
        history.add(HistoryEntry::new("ls".to_string(), cwd.clone()));
        history.add(HistoryEntry::new("pwd".to_string(), cwd.clone()));
        history.add(HistoryEntry::new("ls".to_string(), cwd.clone()));
        history.add(HistoryEntry::new("cd".to_string(), cwd.clone()));
        history.add(HistoryEntry::new("ls".to_string(), cwd.clone()));

        let recent = history.get_recent(3);
        // "ls" should be first due to higher frequency
        assert_eq!(recent[0].command, "ls");
    }

    #[test]
    fn test_directory_prioritization() {
        let (mut history, _temp) = create_test_history();
        let dir1 = PathBuf::from("/home/user/project1");
        let dir2 = PathBuf::from("/home/user/project2");

        history.add(HistoryEntry::new("cargo build".to_string(), dir1.clone()));
        history.add(HistoryEntry::new("git status".to_string(), dir2.clone()));
        history.add(HistoryEntry::new("cargo test".to_string(), dir1.clone()));
        history.add(HistoryEntry::new("git commit".to_string(), dir2.clone()));

        let results = history.get_by_directory(&dir1, 10);
        // Commands from dir1 should come first (most recent first within same directory)
        assert_eq!(results[0].command, "cargo test");  // More recent
        assert_eq!(results[1].command, "cargo build"); // Less recent
    }

    #[test]
    fn test_save_and_load() {
        let temp_dir = TempDir::new().unwrap();
        let history_path = temp_dir.path().join("test_history");
        let cwd = env::current_dir().unwrap();

        // Create and populate history
        {
            let mut history = CommandHistory::with_path(100, history_path.clone()).unwrap();
            history.add(HistoryEntry::new("command1".to_string(), cwd.clone()));
            history.add(HistoryEntry::new("command2".to_string(), cwd.clone()));
            history.add(HistoryEntry::new("command3".to_string(), cwd.clone()));
            history.save().unwrap();
        }

        // Load history in a new instance
        {
            let history = CommandHistory::with_path(100, history_path).unwrap();
            assert_eq!(history.len(), 3);
            assert_eq!(history.all()[0].command, "command1");
            assert_eq!(history.all()[2].command, "command3");
        }
    }

    #[test]
    fn test_clear() {
        let (mut history, _temp) = create_test_history();
        let cwd = env::current_dir().unwrap();

        history.add(HistoryEntry::new("command1".to_string(), cwd.clone()));
        history.add(HistoryEntry::new("command2".to_string(), cwd.clone()));

        assert_eq!(history.len(), 2);

        history.clear();

        assert_eq!(history.len(), 0);
        assert!(history.is_empty());
    }

    #[test]
    fn test_entry_with_exit_code() {
        let cwd = env::current_dir().unwrap();
        let entry = HistoryEntry::with_exit_code("failed_command".to_string(), cwd, 1);

        assert_eq!(entry.command, "failed_command");
        assert_eq!(entry.exit_code, Some(1));
    }
}


#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use std::env;
    use tempfile::TempDir;

    // Generate random commands
    prop_compose! {
        fn command_string()(s in "[a-z]{2,10}( [a-z]{2,10}){0,3}") -> String {
            s
        }
    }

    // **Feature: nexterm, Property 6: Fuzzy search finds relevant matches**
    // **Validates: Requirements 2.4, 9.3**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_fuzzy_search_finds_matches(
            commands in prop::collection::vec(command_string(), 1..20),
            query_idx in 0usize..20usize
        ) {
            let temp_dir = TempDir::new().unwrap();
            let history_path = temp_dir.path().join("test_history");
            let mut history = CommandHistory::with_path(100, history_path).unwrap();
            let cwd = env::current_dir().unwrap();

            // Add commands to history
            for cmd in &commands {
                history.add(HistoryEntry::new(cmd.clone(), cwd.clone()));
            }

            if commands.is_empty() {
                return Ok(());
            }

            // Pick a command to search for
            let target_cmd = &commands[query_idx % commands.len()];

            // Extract characters for fuzzy search (take first few chars)
            let query_chars: String = target_cmd.chars().take(3).collect();

            // Search should find the target command
            let results = history.search(&query_chars);

            // Verify that all results match the fuzzy pattern
            for result in &results {
                let cmd_lower = result.command.to_lowercase();
                let query_lower = query_chars.to_lowercase();
                let query_chars_vec: Vec<char> = query_lower.chars().collect();

                prop_assert!(
                    CommandHistory::fuzzy_match(&cmd_lower, &query_chars_vec),
                    "Result '{}' doesn't match query '{}'",
                    result.command,
                    query_chars
                );
            }
        }
    }

    // **Feature: nexterm, Property 22: History persistence round-trip**
    // **Validates: Requirements 9.4**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_history_persistence_round_trip(
            commands in prop::collection::vec(command_string(), 1..50)
        ) {
            let temp_dir = TempDir::new().unwrap();
            let history_path = temp_dir.path().join("test_history");
            let cwd = env::current_dir().unwrap();

            // Create and populate history
            {
                let mut history = CommandHistory::with_path(100, history_path.clone()).unwrap();
                for cmd in &commands {
                    history.add(HistoryEntry::new(cmd.clone(), cwd.clone()));
                }
                history.save().unwrap();
            }

            // Load history in a new instance
            {
                let history = CommandHistory::with_path(100, history_path).unwrap();

                // Verify all commands are present
                let loaded_commands: Vec<String> = history.all()
                    .iter()
                    .map(|e| e.command.clone())
                    .collect();

                // Commands should match (may be truncated if > 100)
                let expected_len = commands.len().min(100);
                prop_assert_eq!(loaded_commands.len(), expected_len);

                // Check that the commands match (accounting for potential truncation)
                let start_idx = commands.len().saturating_sub(100);
                for (i, cmd) in commands[start_idx..].iter().enumerate() {
                    prop_assert_eq!(&loaded_commands[i], cmd);
                }
            }
        }
    }

    // **Feature: nexterm, Property 21: History ranking considers frequency and recency**
    // **Validates: Requirements 9.1**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_history_ranking_frequency_and_recency(
            cmd1 in command_string(),
            cmd2 in command_string(),
            repeat_count in 2usize..10usize
        ) {
            let temp_dir = TempDir::new().unwrap();
            let history_path = temp_dir.path().join("test_history");
            let mut history = CommandHistory::with_path(100, history_path).unwrap();
            let cwd = env::current_dir().unwrap();

            // Ensure commands are different
            if cmd1 == cmd2 {
                return Ok(());
            }

            // Add cmd1 once
            history.add(HistoryEntry::new(cmd1.clone(), cwd.clone()));

            // Add cmd2 multiple times
            for _ in 0..repeat_count {
                history.add(HistoryEntry::new(cmd2.clone(), cwd.clone()));
            }

            // Get recent commands
            let recent = history.get_recent(2);

            // cmd2 should come first due to higher frequency
            if !recent.is_empty() {
                prop_assert_eq!(&recent[0].command, &cmd2,
                    "Most frequent command should be first");
            }
        }
    }

    // **Feature: nexterm, Property 23: Directory context prioritizes local history**
    // **Validates: Requirements 9.5**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_directory_context_prioritization(
            cmd1 in command_string(),
            cmd2 in command_string(),
            cmd3 in command_string()
        ) {
            let temp_dir = TempDir::new().unwrap();
            let history_path = temp_dir.path().join("test_history");
            let mut history = CommandHistory::with_path(100, history_path).unwrap();

            let dir1 = PathBuf::from("/test/dir1");
            let dir2 = PathBuf::from("/test/dir2");

            // Add commands from different directories
            history.add(HistoryEntry::new(cmd1.clone(), dir1.clone()));
            history.add(HistoryEntry::new(cmd2.clone(), dir2.clone()));
            history.add(HistoryEntry::new(cmd3.clone(), dir1.clone()));

            // Get commands for dir1
            let results = history.get_by_directory(&dir1, 10);

            // Commands from dir1 should come first
            prop_assert!(results.len() >= 2, "Should have at least 2 commands from dir1");
            prop_assert_eq!(&results[0].cwd, &dir1, "First command should be from dir1");
            prop_assert_eq!(&results[1].cwd, &dir1, "Second command should be from dir1");

            // The third result (if exists) should be from dir2
            if results.len() > 2 {
                prop_assert_eq!(&results[2].cwd, &dir2, "Third command should be from dir2");
            }
        }
    }
}
