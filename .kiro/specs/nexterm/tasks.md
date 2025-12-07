# Implementation Plan

- [x] 1. Set up project structure and dependencies
  - Create Cargo project with workspace structure
  - Add all required dependencies to Cargo.toml (tokio, portable-pty, ratatui, crossterm, reqwest, serde, toml, proptest, anyhow, thiserror, clap, regex, lru)
  - Set up module structure: terminal/, ai/, ui/, config/, utils/
  - Create basic main.rs with tokio runtime
  - _Requirements: All_

- [x] 2. Implement configuration system
  - Define Config, AiConfig, FeatureConfig, UiConfig, KeyBindings, SecurityConfig structs with serde derives
  - Implement ConfigManager with load, save, reload methods
  - Create default config generation with TOML comments
  - Implement config file path resolution (~/.cog/nexterm/config.toml)
  - Handle missing config directory creation
  - _Requirements: 3.1, 3.4, 15.1, 15.5_

- [x] 2.1 Implement config parsing and validation
  - Parse TOML format with detailed error messages including line numbers
  - Validate all settings against expected schema
  - Implement fallback to defaults for invalid settings
  - _Requirements: 15.2, 15.3_

- [x] 2.2 Write property test for config serialization round-trip
  - **Property 44: Config serialization round-trip**
  - **Validates: Requirements 15.4**

- [x] 2.3 Write property test for config reload
  - **Property 7: Config reload applies changes**
  - **Validates: Requirements 3.5**

- [x] 3. Implement PTY management
  - Create PtyManager struct wrapping portable-pty
  - Implement PTY creation with user's default shell detection
  - Implement async read and write methods over PTY
  - Implement resize method that sends SIGWINCH with dimensions
  - Implement send_signal method for SIGINT, SIGTSTP, SIGTERM
  - Implement is_alive check for child process
  - _Requirements: 1.1, 1.2, 1.3, 1.4_

- [x] 3.1 Write unit tests for PTY signal forwarding
  - Test SIGINT forwarding
  - Test SIGTSTP forwarding
  - Test SIGWINCH with various dimensions
  - _Requirements: 1.4, 1.3_

- [x] 3.2 Write property test for input forwarding
  - **Property 1: Input forwarding preserves data**
  - **Validates: Requirements 1.2**

- [x] 3.3 Write property test for resize signals
  - **Property 3: Resize signals include correct dimensions**
  - **Validates: Requirements 1.3**

- [x] 4. Implement ANSI parser
  - Create TerminalState struct (cursor position, colors, modifiers, buffer)
  - Create Cell struct for terminal buffer cells
  - Implement AnsiParser with parse method
  - Parse CSI sequences (colors, cursor movement, clear screen)
  - Parse SGR codes (bold, underline, italic, colors)
  - Maintain virtual terminal buffer
  - Handle scrollback buffer
  - _Requirements: 1.2, 2.3_

- [x] 4.1 Write property test for ANSI parsing determinism
  - **Property 2: ANSI parsing is deterministic**
  - **Validates: Requirements 1.2, 2.3**

- [x] 4.2 Write unit tests for specific ANSI sequences
  - Test color codes (foreground, background)
  - Test cursor positioning
  - Test clear screen
  - Test bold, underline, italic
  - _Requirements: 2.3_

- [x] 5. Implement terminal renderer
  - Create TerminalRenderer struct wrapping AnsiParser
  - Implement render method that converts terminal state to ratatui widgets
  - Handle cursor rendering
  - Apply color themes to rendered output
  - Implement scrollback rendering
  - _Requirements: 2.1, 2.3_

- [x] 5.1 Write property test for theme application
  - **Property 5: Theme application is complete**
  - **Validates: Requirements 2.5, 11.2**

- [x] 6. Implement command history
  - Create HistoryEntry struct (command, timestamp, exit_code, cwd)
  - Create CommandHistory struct with in-memory storage
  - Implement add method for new commands
  - Implement search method with fuzzy matching
  - Implement get_recent method with ranking by frequency and recency
  - Implement directory-aware prioritization
  - Implement persistence to ~/.config/nexterm/history
  - _Requirements: 2.4, 9.1, 9.3, 9.4, 9.5_

- [x] 6.1 Write property test for fuzzy search
  - **Property 6: Fuzzy search finds relevant matches**
  - **Validates: Requirements 2.4, 9.3**

- [x] 6.2 Write property test for history persistence round-trip
  - **Property 22: History persistence round-trip**
  - **Validates: Requirements 9.4**

- [x] 6.3 Write property test for history ranking
  - **Property 21: History ranking considers frequency and recency**
  - **Validates: Requirements 9.1**

- [x] 6.4 Write property test for directory context prioritization
  - **Property 23: Directory context prioritizes local history**
  - **Validates: Requirements 9.5**

- [x] 7. Implement data sanitizer
  - Create DataSanitizer struct with regex patterns for sensitive data
  - Implement sanitize_command method to remove passwords, API keys, tokens
  - Implement sanitize_history method
  - Implement sanitize_env method to filter sensitive environment variables
  - Implement is_sensitive_directory method to check directory blacklist
  - Load patterns and blacklists from SecurityConfig
  - _Requirements: 10.1, 10.2, 10.4, 10.5_

- [x] 7.1 Write property test for sensitive data sanitization
  - **Property 24: Sensitive data is sanitized**
  - **Validates: Requirements 10.1**

- [x] 7.2 Write property test for environment variable filtering
  - **Property 26: Sensitive environment variables are filtered**
  - **Validates: Requirements 10.4**

- [x] 7.3 Write property test for command blacklist
  - **Property 27: Blacklisted commands are never sent to AI**
  - **Validates: Requirements 10.5**

- [x] 7.4 Write property test for directory blacklist
  - **Property 25: Blacklisted directories disable AI**
  - **Validates: Requirements 10.2**

- [x] 7.5 Write unit tests for specific sensitive patterns
  - Test password patterns (--password=, -p)
  - Test API key patterns (api_key=, API_KEY=)
  - Test token patterns (token=, TOKEN=)
  - _Requirements: 10.1_

- [x] 8. Implement AI provider trait and context
  - Define AiProvider trait with async methods (translate_command, explain_command, analyze_error, suggest_completion, assess_danger)
  - Create CommandContext struct (cwd, git_branch, recent_commands, env_vars)
  - Create ErrorAnalysis struct (explanation, suggested_fix, related_docs)
  - Create DangerAssessment struct (is_dangerous, risk_level, consequences, safer_alternative)
  - Define RiskLevel enum (Safe, Low, Medium, High, Critical)
  - _Requirements: 4.1, 5.2, 6.1, 7.1, 8.2_

- [x] 9. Implement Ollama client
  - Create OllamaClient struct with base_url, model, reqwest client
  - Implement AiProvider trait for OllamaClient
  - Implement translate_command with HTTP POST to /api/generate
  - Implement explain_command
  - Implement analyze_error
  - Implement suggest_completion
  - Implement assess_danger
  - Add 10-second timeout for all requests
  - Parse JSON responses from Ollama API
  - _Requirements: 3.2, 4.1, 5.2, 6.1, 7.1, 8.2_

- [x] 9.1 Write unit tests for Ollama request formatting
  - Test translate_command request format
  - Test explain_command request format
  - Test analyze_error request format
  - _Requirements: 4.1, 5.2, 7.1_

- [x] 10. Implement Gemini client
  - Create GeminiClient struct with api_key, model, reqwest client
  - Implement AiProvider trait for GeminiClient
  - Implement translate_command with Google AI API
  - Implement explain_command
  - Implement analyze_error
  - Implement suggest_completion
  - Implement assess_danger
  - Add 10-second timeout for all requests
  - Handle API rate limiting with exponential backoff
  - _Requirements: 3.3, 4.1, 5.2, 6.1, 7.1, 8.2_

- [x] 10.1 Write unit tests for Gemini request formatting
  - Test translate_command request format
  - Test explain_command request format
  - Test analyze_error request format
  - _Requirements: 4.1, 5.2, 7.1_

- [x] 11. Implement response caching
  - Create CachedResponse struct with response data and timestamp
  - Implement LRU cache with 60-second TTL
  - Add cache to both OllamaClient and GeminiClient
  - Check cache before making API requests
  - Store responses in cache after successful requests
  - _Requirements: 13.3_

- [x] 11.1 Write property test for response caching
  - **Property 36: Response caching avoids redundant requests**
  - **Validates: Requirements 13.3**

- [x] 12. Implement debouncer for autocomplete
  - Create Debouncer struct with configurable delay (300ms)
  - Implement debounce logic using tokio::time::sleep
  - Cancel pending requests when new input arrives
  - Ensure at most one request per 300ms
  - _Requirements: 6.4, 13.2_

- [x] 12.1 Write property test for debouncing
  - **Property 16: Autocomplete requests are debounced**
  - **Validates: Requirements 6.4, 13.2**

- [x] 13. Implement AI feature manager
  - Create AiFeatureManager struct with provider, config, sanitizer, debouncer
  - Implement handle_natural_language method
  - Implement handle_error method
  - Implement handle_explain method
  - Implement handle_autocomplete method (with debouncing)
  - Implement check_danger method
  - Build CommandContext from current state (cwd, git branch, recent commands, env vars)
  - Check feature toggles before making requests
  - Sanitize all data before sending to AI
  - _Requirements: 4.1, 5.2, 6.1, 7.1, 8.2_

- [x] 13.1 Write property test for natural language commands sent to AI
  - **Property 8: Natural language commands are sent to AI**
  - **Validates: Requirements 4.1**

- [x] 13.2 Write property test for error data sent to AI
  - **Property 13: Error data is sent to AI when enabled**
  - **Validates: Requirements 5.2**

- [x] 13.3 Write property test for autocomplete context
  - **Property 15: Autocomplete includes context**
  - **Validates: Requirements 6.1**

- [x] 13.4 Write property test for git context
  - **Property 17: Git context includes branch**
  - **Validates: Requirements 6.5**

- [x] 13.5 Write property test for disabled features
  - **Property 14: Disabled features don't call AI**
  - **Validates: Requirements 5.5, 10.3**

- [x] 14. Implement prompt templates
  - Create prompt templates for each AI feature
  - Include structured context in prompts (OS, shell, CWD, git branch, recent commands)
  - Format prompts for natural language translation
  - Format prompts for command explanation
  - Format prompts for error analysis
  - Format prompts for autocomplete suggestions
  - Format prompts for danger assessment
  - _Requirements: 4.1, 5.2, 6.1, 7.1, 8.2_

- [x] 15. Implement UI layout manager
  - Create LayoutManager struct with show_sidebar, sidebar_width
  - Implement layout method that splits screen between terminal and sidebar
  - Implement toggle_sidebar method
  - Handle responsive layout based on terminal size
  - _Requirements: 2.1, 2.2_

- [x] 15.1 Write property test for sidebar toggle preserving state
  - **Property 4: Sidebar toggle preserves terminal state**
  - **Validates: Requirements 2.2**

- [x] 16. Implement input handler
  - Create InputHandler struct with keybindings and input mode
  - Define InputMode enum (Normal, NaturalLanguage, Confirmation)
  - Define InputAction enum (SendToTerminal, TriggerAiAssist, ExplainCommand, ToggleSidebar, AcceptSuggestion, RejectSuggestion, None)
  - Implement handle_key method that maps key events to actions
  - Handle special keybindings (Ctrl+Space, Ctrl+E, Ctrl+B)
  - Forward normal input to PTY
  - Manage input mode transitions
  - _Requirements: 2.2, 4.1, 7.1, 11.1_

- [x] 16.1 Write property test for custom keybindings
  - **Property 28: Custom keybindings override defaults**
  - **Validates: Requirements 11.1**

- [x] 16.2 Write property test for keybinding conflicts
  - **Property 29: Keybinding conflicts are detected**
  - **Validates: Requirements 11.3**

- [x] 16.3 Write property test for invalid keybindings fallback
  - **Property 31: Invalid keybindings fall back to defaults**
  - **Validates: Requirements 11.5**

- [x] 17. Implement AI sidebar widget
  - Create AiSidebarWidget for ratatui
  - Display AI responses (translations, explanations, error analysis)
  - Display loading indicator during AI processing
  - Display suggested commands with accept/reject options
  - Display danger warnings with risk level
  - Handle scrolling for long responses
  - _Requirements: 2.1, 4.2, 5.3, 6.2, 7.2, 8.4_

- [x] 18. Implement syntax highlighter
  - Create SyntaxHighlighter struct
  - Implement highlighting for command names, flags, arguments, strings
  - Apply distinct colors for each syntax element
  - Implement real-time highlighting during editing
  - Highlight invalid syntax in warning color
  - Support disabling syntax highlighting via config
  - _Requirements: 14.1, 14.2, 14.3, 14.4, 14.5_

- [x] 18.1 Write property test for syntax highlighting
  - **Property 38: Commands are syntax highlighted**
  - **Validates: Requirements 14.1, 14.2**

- [x] 18.2 Write property test for real-time highlighting updates
  - **Property 39: Syntax highlighting updates in real-time**
  - **Validates: Requirements 14.3**

- [x] 18.3 Write property test for invalid syntax highlighting
  - **Property 40: Invalid syntax is highlighted as warning**
  - **Validates: Requirements 14.4**

- [x] 18.4 Write property test for disabled highlighting
  - **Property 41: Disabled highlighting shows plain text**
  - **Validates: Requirements 14.5**

- [x] 19. Implement natural language command flow
  - Detect "ai:" prefix in input
  - Send natural language text to AI feature manager
  - Display translated command in sidebar for review
  - Switch to confirmation mode
  - On accept: execute command in terminal
  - On reject: discard and return to normal mode
  - Show loading indicator during translation
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

- [x] 19.1 Write property test for translated commands requiring confirmation
  - **Property 9: Translated commands require confirmation**
  - **Validates: Requirements 4.2**

- [x] 19.2 Write property test for command rejection
  - **Property 10: Command rejection returns to normal mode**
  - **Validates: Requirements 4.4**

- [x] 19.3 Write property test for AI processing not blocking input
  - **Property 11: AI processing doesn't block input**
  - **Validates: Requirements 4.5, 13.1**

- [x] 20. Implement error explanation flow
  - Capture command exit code and error output
  - When exit code is non-zero, send to AI feature manager
  - Display error analysis in sidebar
  - Display suggested fix as executable command
  - Allow user to execute suggested fix with single keystroke
  - Respect error_explanation feature toggle
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [x] 20.1 Write property test for failed command capture
  - **Property 12: Failed commands are captured**
  - **Validates: Requirements 5.1**

- [x] 21. Implement command explanation flow
  - Trigger on Ctrl+E keybinding
  - Send current command line to AI feature manager
  - Display explanation in sidebar with syntax breakdown
  - Include flag and argument descriptions
  - Highlight security warnings for dangerous commands
  - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

- [x] 22. Implement autocomplete flow
  - Trigger on partial command input
  - Debounce requests (300ms)
  - Build context (cwd, git branch, recent commands)
  - Send to AI feature manager
  - Display suggestions as inline ghost text or completion menu
  - Allow user to accept suggestion (Tab key)
  - Insert suggestion at cursor position
  - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

- [x] 22.1 Write property test for suggestion insertion
  - **Property 18: Suggestion insertion respects cursor position**
  - **Validates: Requirements 6.3**

- [x] 23. Implement danger detection flow
  - Check commands for dangerous patterns (rm -rf, chmod 777, dd, mkfs)
  - Display warning indicator for dangerous patterns
  - Send to AI for risk assessment
  - Display risk level and consequences in sidebar
  - Require explicit confirmation before execution
  - Show safer alternatives if available
  - Respect security_warnings feature toggle
  - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

- [x] 23.1 Write property test for dangerous pattern detection
  - **Property 19: Dangerous patterns trigger warnings**
  - **Validates: Requirements 8.1**

- [x] 23.2 Write property test for dangerous command confirmation
  - **Property 20: Dangerous commands require confirmation**
  - **Validates: Requirements 8.3**

- [x] 24. Implement error handling and logging
  - Create error types with thiserror for each subsystem
  - Implement logging with timestamp, component, error details
  - Handle PTY errors (child termination, signal failures, resize failures)
  - Handle AI provider errors (timeouts, API errors, invalid responses)
  - Handle configuration errors (missing files, invalid TOML, schema validation)
  - Handle UI errors (rendering failures, input handling errors)
  - Handle file I/O errors (history persistence, log writes)
  - Implement debug mode logging to file
  - _Requirements: 12.1, 12.2, 12.3, 12.4, 12.5_

- [x] 24.1 Write property test for error logging
  - **Property 32: All errors are logged with context**
  - **Validates: Requirements 12.1**

- [x] 24.2 Write property test for AI failure handling
  - **Property 33: AI failures don't crash terminal**
  - **Validates: Requirements 12.2**

- [x] 24.3 Write property test for network timeout recovery
  - **Property 34: Network timeouts recover quickly**
  - **Validates: Requirements 12.4**

- [x] 24.4 Write property test for debug mode logging
  - **Property 35: Debug mode enables detailed logging**
  - **Validates: Requirements 12.5**

- [x] 24.5 Write unit test for PTY termination handling
  - Test child process termination cleanup
  - Test resource cleanup
  - Test user notification
  - _Requirements: 12.3_

- [x] 25. Implement theme system
  - Define Theme struct with colors for all UI elements
  - Load theme from config
  - Apply theme to terminal output, UI widgets, AI sidebar
  - Support theme hot-reload
  - Include default themes (dracula, solarized, monokai)
  - _Requirements: 2.5, 11.2, 11.4_

- [x] 25.1 Write property test for theme changes applying immediately
  - **Property 30: Theme changes apply immediately**
  - **Validates: Requirements 11.4**

- [x] 26. Implement main event loop
  - Set up tokio async runtime
  - Create main event loop with tokio::select!
  - Handle PTY output events (read and render)
  - Handle user input events (keyboard, mouse)
  - Handle AI response events (display in sidebar)
  - Handle config reload events
  - Handle terminal resize events
  - Ensure all operations are non-blocking
  - _Requirements: 1.2, 1.3, 2.2, 4.5, 13.1_

- [x] 26.1 Write property test for terminal frame rate
  - **Property 37: Terminal maintains target frame rate**
  - **Validates: Requirements 13.4**

- [x] 27. Implement CLI argument parsing
  - Use clap for argument parsing
  - Support --config flag for custom config path
  - Support --shell flag for custom shell
  - Support --version flag
  - Support --help flag
  - _Requirements: 1.1_

- [x] 27.1 Write unit tests for CLI argument parsing
  - Test --config flag
  - Test --shell flag
  - Test --version flag
  - _Requirements: 1.1_

- [x] 28. Create default configuration file
  - Create config template with all options documented
  - Include examples for Ollama and Gemini configuration
  - Document all feature toggles
  - Document keybindings
  - Document security settings
  - Document theme options
  - _Requirements: 3.4, 15.1_

- [x] 28.1 Write unit test for default config creation
  - Test config file creation when missing
  - Test config directory creation
  - Test default values
  - _Requirements: 3.4, 15.1, 15.5_

- [x] 29. Implement AI provider factory
  - Create function to instantiate correct AI provider based on config
  - Handle Ollama client creation
  - Handle Gemini client creation
  - Return Arc<dyn AiProvider> for use across components
  - _Requirements: 3.2, 3.3_

- [x] 29.1 Write unit tests for AI provider initialization
  - Test Ollama client initialization
  - Test Gemini client initialization
  - _Requirements: 3.2, 3.3_

- [x] 30. Add cross-platform shell detection
  - Detect default shell on Linux (from $SHELL or /etc/passwd)
  - Detect default shell on macOS (from $SHELL or /etc/passwd)
  - Detect default shell on Windows (PowerShell or cmd.exe)
  - Fall back to sensible defaults if detection fails
  - _Requirements: 1.1, 1.5_

- [x] 30.1 Write unit tests for shell detection
  - Test Linux shell detection
  - Test macOS shell detection
  - Test Windows shell detection
  - Test fallback behavior
  - _Requirements: 1.1_

- [x] 31. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [x] 32. Add documentation
  - Write README.md with installation instructions
  - Document configuration options
  - Document keybindings
  - Document AI features
  - Add usage examples
  - Add troubleshooting guide
  - _Requirements: All_

- [x] 33. Final integration testing
  - Test complete natural language command flows
  - Test complete error explanation flow
  - Test complete autocomplete flow
  - Test complete danger detection flow
  - Test config hot-reload
  - Test theme switching
  - Test cross-platform compatibility
  - _Requirements: All_

- [x] 34. Final checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.
