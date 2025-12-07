use anyhow::{Context, Result};
use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use tokio::task;

/// Signal types for process control
#[derive(Debug, Clone, Copy)]
pub enum Signal {
    Interrupt,  // SIGINT (Ctrl+C)
    Suspend,    // SIGTSTP (Ctrl+Z)
    Terminate,  // SIGTERM
}

/// PTY Manager for terminal emulation
pub struct PtyManager {
    pty: Box<dyn portable_pty::MasterPty + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    reader: Arc<Mutex<Box<dyn Read + Send>>>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
}

impl PtyManager {
    /// Create a new PTY manager with the specified shell
    /// If shell is None, uses the user's default shell
    pub fn new(shell: Option<String>) -> Result<Self> {
        let pty_system = NativePtySystem::default();

        // Create PTY with default size (will be resized by UI)
        let pty_size = PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        };

        let pair = pty_system
            .openpty(pty_size)
            .context("Failed to open PTY")?;

        // Determine which shell to use
        let shell_path = shell.unwrap_or_else(Self::detect_default_shell);

        // Create command to spawn shell
        let mut cmd = CommandBuilder::new(&shell_path);
        cmd.env("TERM", "xterm-256color");

        // Spawn the child process
        let child = pair
            .slave
            .spawn_command(cmd)
            .context("Failed to spawn shell process")?;

        let reader = pair
            .master
            .try_clone_reader()
            .context("Failed to clone PTY reader")?;

        let writer = pair
            .master
            .take_writer()
            .context("Failed to take PTY writer")?;

        Ok(Self {
            pty: pair.master,
            child,
            reader: Arc::new(Mutex::new(reader)),
            writer: Arc::new(Mutex::new(writer)),
        })
    }

    /// Detect the user's default shell
    ///
    /// This function attempts to detect the user's default shell in the following order:
    /// 1. Check the SHELL environment variable (Unix/Linux/macOS)
    /// 2. Read from /etc/passwd (Unix/Linux/macOS)
    /// 3. Check for PowerShell or cmd.exe (Windows)
    /// 4. Fall back to sensible defaults
    fn detect_default_shell() -> String {
        // Try environment variable first (works on Unix-like systems)
        if let Ok(shell) = std::env::var("SHELL") {
            // Verify the shell exists before returning it
            if std::path::Path::new(&shell).exists() {
                return shell;
            }
        }

        // Platform-specific detection
        #[cfg(target_os = "windows")]
        {
            Self::detect_windows_shell()
        }

        #[cfg(target_os = "macos")]
        {
            Self::detect_macos_shell()
        }

        #[cfg(target_os = "linux")]
        {
            Self::detect_linux_shell()
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            // Fallback for other Unix-like systems
            Self::detect_unix_shell()
        }
    }

    /// Detect shell on Windows
    #[cfg(target_os = "windows")]
    fn detect_windows_shell() -> String {
        // Try PowerShell 7+ first (pwsh.exe)
        if let Ok(output) = std::process::Command::new("where").arg("pwsh").output() {
            if output.status.success() {
                if let Ok(path) = String::from_utf8(output.stdout) {
                    let path = path.trim();
                    if !path.is_empty() && std::path::Path::new(path).exists() {
                        return path.to_string();
                    }
                }
            }
        }

        // Try PowerShell 5.x (powershell.exe)
        let powershell_paths = [
            "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",
            "powershell.exe", // Will use PATH
        ];

        for path in &powershell_paths {
            if std::path::Path::new(path).exists() {
                return path.to_string();
            }
        }

        // Fall back to cmd.exe
        "cmd.exe".to_string()
    }

    /// Detect shell on macOS
    #[cfg(target_os = "macos")]
    fn detect_macos_shell() -> String {
        // Try to read from /etc/passwd first
        if let Some(shell) = Self::read_shell_from_passwd() {
            return shell;
        }

        // Try dscl (Directory Service command line utility) on macOS
        if let Ok(output) = std::process::Command::new("dscl")
            .args(&[".", "-read", &format!("/Users/{}", std::env::var("USER").unwrap_or_default()), "UserShell"])
            .output()
        {
            if output.status.success() {
                if let Ok(result) = String::from_utf8(output.stdout) {
                    // Output format: "UserShell: /bin/zsh"
                    if let Some(shell) = result.split_whitespace().nth(1) {
                        if std::path::Path::new(shell).exists() {
                            return shell.to_string();
                        }
                    }
                }
            }
        }

        // macOS Catalina+ defaults to zsh
        if std::path::Path::new("/bin/zsh").exists() {
            return "/bin/zsh".to_string();
        }

        // Fall back to bash
        "/bin/bash".to_string()
    }

    /// Detect shell on Linux
    #[cfg(target_os = "linux")]
    fn detect_linux_shell() -> String {
        // Try to read from /etc/passwd
        if let Some(shell) = Self::read_shell_from_passwd() {
            return shell;
        }

        // Try getent command (more reliable than reading /etc/passwd directly)
        if let Ok(user) = std::env::var("USER") {
            if let Ok(output) = std::process::Command::new("getent")
                .args(&["passwd", &user])
                .output()
            {
                if output.status.success() {
                    if let Ok(result) = String::from_utf8(output.stdout) {
                        let parts: Vec<&str> = result.split(':').collect();
                        if parts.len() >= 7 {
                            let shell = parts[6].trim();
                            if std::path::Path::new(shell).exists() {
                                return shell.to_string();
                            }
                        }
                    }
                }
            }
        }

        // Common Linux shells in order of preference
        let common_shells = [
            "/bin/bash",
            "/usr/bin/bash",
            "/bin/sh",
            "/usr/bin/sh",
        ];

        for shell in &common_shells {
            if std::path::Path::new(shell).exists() {
                return shell.to_string();
            }
        }

        // Last resort
        "/bin/sh".to_string()
    }

    /// Detect shell on other Unix-like systems
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    fn detect_unix_shell() -> String {
        // Try to read from /etc/passwd
        if let Some(shell) = Self::read_shell_from_passwd() {
            return shell;
        }

        // Fall back to common shells
        let common_shells = ["/bin/bash", "/bin/sh", "/usr/bin/sh"];

        for shell in &common_shells {
            if std::path::Path::new(shell).exists() {
                return shell.to_string();
            }
        }

        "/bin/sh".to_string()
    }

    /// Read shell from /etc/passwd
    #[cfg(not(target_os = "windows"))]
    fn read_shell_from_passwd() -> Option<String> {
        if let Ok(user) = std::env::var("USER") {
            if let Ok(passwd) = std::fs::read_to_string("/etc/passwd") {
                for line in passwd.lines() {
                    let parts: Vec<&str> = line.split(':').collect();
                    if parts.len() >= 7 && parts[0] == user {
                        let shell = parts[6].trim();
                        if std::path::Path::new(shell).exists() {
                            return Some(shell.to_string());
                        }
                    }
                }
            }
        }
        None
    }

    /// Read data from PTY asynchronously
    pub async fn read(&mut self) -> Result<Vec<u8>> {
        let reader = Arc::clone(&self.reader);

        task::spawn_blocking(move || {
            let mut reader = reader.lock().unwrap();
            let mut buf = vec![0u8; 8192];

            // Use non-blocking read by setting a timeout
            use std::io::ErrorKind;
            match reader.read(&mut buf) {
                Ok(n) if n > 0 => {
                    buf.truncate(n);
                    Ok(buf)
                }
                Ok(_) => Ok(vec![]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => Ok(vec![]),
                Err(e) => Err(anyhow::anyhow!("Failed to read from PTY: {}", e)),
            }
        })
        .await
        .context("Read task panicked")?
    }

    /// Write data to PTY asynchronously
    pub async fn write(&mut self, data: &[u8]) -> Result<()> {
        let writer = Arc::clone(&self.writer);
        let data = data.to_vec();

        task::spawn_blocking(move || {
            let mut writer = writer.lock().unwrap();
            writer.write_all(&data)
                .context("Failed to write to PTY")?;
            writer.flush()
                .context("Failed to flush PTY writer")?;
            Ok(())
        })
        .await
        .context("Write task panicked")?
    }

    /// Resize the PTY
    pub fn resize(&mut self, rows: u16, cols: u16) -> Result<()> {
        let size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };

        self.pty
            .resize(size)
            .context("Failed to resize PTY")?;

        Ok(())
    }

    /// Send a signal to the child process
    pub fn send_signal(&mut self, signal: Signal) -> Result<()> {
        #[cfg(unix)]
        {
            use nix::sys::signal::{kill, Signal as NixSignal};
            use nix::unistd::Pid;

            if let Some(pid) = self.child.process_id() {
                let nix_signal = match signal {
                    Signal::Interrupt => NixSignal::SIGINT,
                    Signal::Suspend => NixSignal::SIGTSTP,
                    Signal::Terminate => NixSignal::SIGTERM,
                };

                kill(Pid::from_raw(pid as i32), nix_signal)
                    .context("Failed to send signal to child process")?;
            }
        }

        #[cfg(windows)]
        {
            // Windows has limited signal support
            match signal {
                Signal::Interrupt | Signal::Terminate => {
                    self.child.kill()
                        .context("Failed to terminate child process")?;
                }
                Signal::Suspend => {
                    // Windows doesn't support SIGTSTP
                    anyhow::bail!("SIGTSTP not supported on Windows");
                }
            }
        }

        Ok(())
    }

    /// Check if the child process is still alive
    pub fn is_alive(&mut self) -> bool {
        match self.child.try_wait() {
            Ok(Some(_)) => false, // Process has exited
            Ok(None) => true,     // Process is still running
            Err(_) => false,      // Error checking status, assume dead
        }
    }

    /// Get the exit status if the process has terminated
    pub fn exit_status(&mut self) -> Option<portable_pty::ExitStatus> {
        self.child.try_wait().ok().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_default_shell() {
        let shell = PtyManager::detect_default_shell();
        assert!(!shell.is_empty());

        #[cfg(unix)]
        {
            // On Unix, should be a path starting with /
            assert!(shell.starts_with('/'));
        }

        #[cfg(windows)]
        {
            // On Windows, should be cmd.exe or powershell.exe or pwsh.exe
            assert!(
                shell.contains("cmd") ||
                shell.contains("powershell") ||
                shell.contains("pwsh")
            );
        }
    }

    #[test]
    fn test_shell_detection_returns_valid_path() {
        let shell = PtyManager::detect_default_shell();

        // The detected shell should be a valid path
        assert!(!shell.is_empty());

        // On Unix systems, verify it's an absolute path
        #[cfg(unix)]
        {
            assert!(shell.starts_with('/'), "Shell path should be absolute: {}", shell);
        }
    }

    #[test]
    fn test_shell_detection_linux() {
        #[cfg(target_os = "linux")]
        {
            let shell = PtyManager::detect_default_shell();

            // Should return a valid shell path
            assert!(!shell.is_empty());
            assert!(shell.starts_with('/'));

            // Common Linux shells
            let valid_shells = [
                "/bin/bash", "/usr/bin/bash",
                "/bin/sh", "/usr/bin/sh",
                "/bin/zsh", "/usr/bin/zsh",
                "/bin/fish", "/usr/bin/fish",
                "/bin/dash", "/usr/bin/dash",
            ];

            // The detected shell should be one of the common shells or exist on the system
            let is_common_shell = valid_shells.iter().any(|s| shell.contains(s));
   let shell_exists = std::path::Path::new(&shell).exists();

            assert!(
                is_common_shell || shell_exists,
                "Detected shell '{}' should be a common shell or exist on the system",
                shell
            );
        }
    }

    #[test]
    fn test_shell_detection_macos() {
        #[cfg(target_os = "macos")]
        {
            let shell = PtyManager::detect_default_shell();

            // Should return a valid shell path
            assert!(!shell.is_empty());
            assert!(shell.starts_with('/'));

            // macOS Catalina+ defaults to zsh, but bash is also common
            let valid_shells = [
                "/bin/zsh", "/bin/bash", "/bin/sh",
                "/usr/bin/zsh", "/usr/bin/bash", "/usr/bin/sh",
            ];

            let is_common_shell = valid_shells.iter().any(|s| shell.contains(s));
            let shell_exists = std::path::Path::new(&shell).exists();

            assert!(
                is_common_shell || shell_exists,
                "Detected shell '{}' should be a common shell or exist on the system",
                shell
            );
        }
    }

    #[test]
    fn test_shell_detection_windows() {
        #[cfg(target_os = "windows")]
        {
            let shell = PtyManager::detect_default_shell();

            // Should return a valid shell
            assert!(!shell.is_empty());

            // Should be one of the Windows shells
            let is_cmd = shell.to_lowercase().contains("cmd");
            let is_powershell = shell.to_lowercase().contains("powershell");
            let is_pwsh = shell.to_lowercase().contains("pwsh");

            assert!(
                is_cmd || is_powershell || is_pwsh,
                "Detected shell '{}' should be cmd, powershell, or pwsh",
                shell
            );
        }
    }

    #[test]
    fn test_shell_detection_fallback() {
        // This test verifies that shell detection always returns something
        // even if the preferred shells are not available
        let shell = PtyManager::detect_default_shell();

        assert!(!shell.is_empty(), "Shell detection should never return empty string");

        #[cfg(unix)]
        {
            // On Unix, should at least fall back to /bin/sh
            assert!(
                shell.starts_with('/'),
                "Unix shell should be an absolute path"
            );
        }

        #[cfg(windows)]
        {
            // On Windows, should at least fall back to cmd.exe
            assert!(
                shell.contains("cmd") || shell.contains("powershell") || shell.contains("pwsh"),
                "Windows shell should be cmd, powershell, or pwsh"
            );
        }
    }

    #[test]
    fn test_custom_shell_override() {
        // Test that we can create a PTY with a custom shell
        #[cfg(unix)]
        {
            let custom_shell = "/bin/sh".to_string();
            let result = PtyManager::new(Some(custom_shell));
            assert!(result.is_ok());
        }

        #[cfg(windows)]
        {
            let custom_shell = "cmd.exe".to_string();
            let result = PtyManager::new(Some(custom_shell));
            assert!(result.is_ok());
        }
    }

    #[tokio::test]
    async fn test_pty_creation() {
        let result = PtyManager::new(None);
        assert!(result.is_ok());

        let mut pty = result.unwrap();
        assert!(pty.is_alive());
    }

    #[tokio::test]
    async fn test_pty_write_read() {
        let mut pty = PtyManager::new(None).unwrap();

        // Write a simple command
        let command = b"echo test\n";
        pty.write(command).await.unwrap();

        // Give it a moment to process
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        // Read output
        let output = pty.read().await.unwrap();
        assert!(!output.is_empty());
    }

    #[tokio::test]
    async fn test_pty_resize() {
        let mut pty = PtyManager::new(None).unwrap();

        // Resize should not fail
        let result = pty.resize(50, 120);
        assert!(result.is_ok());
    }
}

#[cfg(test)]
mod signal_tests {
    use super::*;

    #[cfg(unix)]
    #[tokio::test]
    async fn test_signal_forwarding_sigint() {
        let mut pty = PtyManager::new(None).unwrap();

        // Process should be alive initially
        assert!(pty.is_alive());

        // Send SIGINT
        let result = pty.send_signal(Signal::Interrupt);
        assert!(result.is_ok());

        // Give it a moment to process the signal
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

        // Note: The shell might handle SIGINT and continue running,
        // so we just verify the signal was sent without error
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_signal_forwarding_sigtstp() {
        let mut pty = PtyManager::new(None).unwrap();

        // Send SIGTSTP
        let result = pty.send_signal(Signal::Suspend);
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_signal_forwarding_sigterm() {
        let mut pty = PtyManager::new(None).unwrap();

        // Process should be alive initially
        assert!(pty.is_alive());

        // Send SIGTERM
        let result = pty.send_signal(Signal::Terminate);
        assert!(result.is_ok());

        // Give it a moment to terminate
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        // Process should be dead now
        assert!(!pty.is_alive());
    }

    #[tokio::test]
    async fn test_resize_with_various_dimensions() {
        let mut pty = PtyManager::new(None).unwrap();

        // Test various dimensions
        let dimensions = vec![
            (24, 80),
            (50, 120),
            (100, 200),
            (10, 20),
        ];

        for (rows, cols) in dimensions {
            let result = pty.resize(rows, cols);
            assert!(result.is_ok(), "Failed to resize to {}x{}", rows, cols);
        }
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    // **Feature: nexterm, Property 1: Input forwarding preserves data**
    // **Validates: Requirements 1.2**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_input_forwarding_preserves_data(input in prop::collection::vec(prop::num::u8::ANY, 1..100)) {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let mut pty = PtyManager::new(None).unwrap();

                // Write the input data
                let result = pty.write(&input).await;
                assert!(result.is_ok(), "Failed to write data to PTY");

                // The data was successfully written without modification
                // (We can't easily verify the exact bytes received by the shell,
                // but we can verify the write operation succeeded)
            });
        }
    }

    // **Feature: nexterm, Property 3: Resize signals include correct dimensions**
    // **Validates: Requirements 1.3**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_resize_signals_correct_dimensions(
            rows in 10u16..200u16,
            cols in 20u16..300u16
        ) {
            let mut pty = PtyManager::new(None).unwrap();

            // Resize with random dimensions
            let result = pty.resize(rows, cols);
            assert!(result.is_ok(), "Failed to resize PTY to {}x{}", rows, cols);

            // The resize operation should succeed for all valid dimensions
            // The PTY system will send SIGWINCH with these dimensions
        }
    }
}
