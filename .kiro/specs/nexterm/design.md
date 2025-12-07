# Nexterm Design Document

## Overview

Nexterm is an AI-powered terminal emulator built in Rust that combines traditional terminal functionality with intelligent assistance. The system architecture separates concerns into distinct layers: terminal emulation (PTY management and ANSI parsing), user interface (TUI rendering), AI integration (Ollama and Gemini clients), and configuration management. The design emphasizes asynchronous operation to maintain responsiveness, security through data sanitization, and extensibility through modular components.

The core design philosophy is to augment rather than replace the traditional terminal experience. All AI features operaton-intrusively, allowing users to work normally while benefiting from intelligent suggestions and explanations when needed.

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                         Nexterm                              │
│                                                              │
│  ┌────────────────────────────────────────────────────────┐ │
│  │                    UI Layer (TUI)                       │ │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐ │ │
│  │  │   Terminal   │  │  AI Sidebar  │  │    Input     │ │ │
│  │  │   Renderer   │  │   Widget     │  │   Handler    │ │ │
│  │  └──────────────┘  └──────────────┘  └──────────────┘ │ │
│  └────────────────────────────────────────────────────────┘ │
│                           │                                  │
│  ┌────────────────────────┼────────────────────────────────┐│
│  │                    Core Layer                           ││
│  │  ┌─────────────┐  ┌──────────────┐  ┌───────────────┐ ││
│  │  │  Terminal   │  │  AI Feature  │  │  Config       │ ││
│  │  │  Engine     │  │  Manager     │  │  Manager      │ ││
│  │  └─────────────┘  └──────────────┘  └───────────────┘ ││
│  └────────────────────────────────────────────────────────┘│
│                           │                                  │
│  ┌────────────────────────┼────────────────────────────────┐│
│  │                 Backend Layer                           ││
│  │  ┌─────────────┐  ┌──────────────┐  ┌───────────────┐ ││
│  │  │  PTY        │  │  AI Provider │  │  History      │ ││
│  │  │  Manager    │  │  Client      │  │  Store        │ ││
│  │  └─────────────┘  └──────────────┘  └───────────────┘ ││
│  └────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

### Component Interaction Flow

```
User Input → Input Handler → Terminal Engine → PTY
                    ↓
              AI Feature Manager
                    ↓
         ┌──────────┴──────────┐
         ↓                     ↓
    Ollama Client        Gemini Client
         ↓                     ↓
         └──────────┬──────────┘
                    ↓
              AI Sidebar Widget
```

### Async Runtime Architecture

All I/O operations run on the Tokio async runtime:
- PTY read/write operations
- AI API requests (with timeout)
- Configuration file I/O
- Command history persistence
- Terminal rendering (non-blocking)

## Components and Interfaces

### 1. PTY Manager (`terminal/pty.rs`)

**Responsibility**: Manages pseudoterminal lifecycle and I/O

**Interface**:
```rust
pub struct PtyManager {
    pty: Box<dyn portable_pty::MasterPty>,
    child: Box<dyn portable_pty::Child>,
    reader: Box<dyn portable_pty::PtyReader>,
    writer: Box<dyn portable_pty::PtyWriter>,
}

impl PtyManager {
    pub fn new(shell: Option<String>) -> Result<Self>;
    pub async fn read(&mut self) -> Result<Vec<u8>>;
    pub async fn write(&mut self, data: &[u8]) -> Result<()>;
    pub fn resize(&mut self, rows: u16, cols: u16) -> Result<()>;
    pub fn send_signal(&mut self, signal: Signal) -> Result<()>;
    pub fn is_alive(&self) -> bool;
}
```

**Key Behaviors**:
- Spawns user's default shell on creation
- Handles SIGWINCH for terminal resizing
- Forwards SIGINT, SIGTSTP, SIGTERM to child process
- Provides async read/write interface over PTY

### 2. ANSI Parser (`terminal/parser.rs`)

**Responsibility**: Parses ANSI escape sequences and maintains terminal state

**Interface**:
```rust
pub struct AnsiParser {
    state: TerminalState,
}

pub struct TerminalState {
    pub cursor_x: u16,
    pub cursor_y: u16,
    pub fg_color: Color,
    pub bg_color: Color,
    pub bold: bool,
    pub underline: bool,
    pub buffer: Vec<Vec<Cell>>,
}

impl AnsiParser {
    pub fn new(rows: u16, cols: u16) -> Self;
    pub fn parse(&mut self, data: &[u8]) -> Vec<RenderOp>;
    pub fn get_state(&self) -> &TerminalState;
}
```

**Key Behaviors**:
- Parses CSI sequences (colors, cursor movement, clear screen)
- Maintains virtual terminal buffer
- Handles SGR (Select Graphic Rendition) codes
- Supports common escape sequences (cursor positioning, erase, scroll)

### 3. Terminal Renderer (`terminal/renderer.rs`)

**Responsibility**: Renders terminal state to TUI

**Interface**:
```rust
pub struct TerminalRenderer {
    parser: AnsiParser,
}

impl TerminalRenderer {
    pub fn new(rows: u16, cols: u16) -> Self;
    pub fn render(&self, area: Rect, buf: &mut Buffer);
    pub fn process_output(&mut self, data: &[u8]);
}
```

**Key Behaviors**:
- Converts terminal state to ratatui widgets
- Handles scrollback buffer
- Renders cursor position
- Applies color themes

### 4. AI Provider Trait (`ai/mod.rs`)

**Responsibility**: Abstract interface for AI providers

**Interface**:
```rust
#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn translate_command(&self, nl_text: &str, context: &CommandContext)
        -> Result<String>;
    async fn explain_command(&self, command: &str, context: &CommandContext)
        -> Result<String>;
    async fn analyze_error(&self, command: &str, error: &str, exit_code: i32,
        context: &CommandContext) -> Result<ErrorAnalysis>;
    async fn suggest_completion(&self, partial: &str, context: &CommandContext)
        -> Result<Vec<String>>;
    async fn assess_danger(&self, command: &str) -> Result<DangerAssessment>;
}

pub struct CommandContext {
    pub cwd: PathBuf,
    pub git_branch: Option<String>,
    pub recent_commands: Vec<String>,
    pub env_vars: HashMap<String, String>,
}
```

### 5. Ollama Client (`ai/ollama.rs`)

**Responsibility**: Implements AiProvider for Ollama

**Interface**:
```rust
pub struct OllamaClient {
    base_url: String,
    model: String,
    client: reqwest::Client,
    cache: Arc<Mutex<LruCache<String, CachedResponse>>>,
}

impl OllamaClient {
    pub fn new(base_url: String, model: String) -> Self;
}

#[async_trait]
impl AiProvider for OllamaClient {
    // Implements all AiProvider methods
}
```

**Key Behaviors**:
- Makes HTTP POST requests to Ollama API
- Implements response caching (60 second TTL)
- Handles streaming responses
- Timeout after 10 seconds

### 6. Gemini Client (`ai/gemini.rs`)

**Responsibility**: Implements AiProvider for Google Gemini

**Interface**:
```rust
pub struct GeminiClient {
    api_key: String,
    model: String,
    client: reqwest::Client,
    cache: Arc<Mutex<LruCache<String, CachedResponse>>>,
}

impl GeminiClient {
    pub fn new(api_key: String, model: String) -> Self;
}

#[async_trait]
impl AiProvider for GeminiClient {
    // Implements all AiProvider methods
}
```

**Key Behaviors**:
- Uses Google AI Rust SDK or REST API
- Implements same caching strategy as Ollama
- Handles API rate limiting
- Timeout after 10 seconds

### 7. AI Feature Manager (`ai/features.rs`)

**Responsibility**: Coordinates AI features and manages provider lifecycle

**Interface**:
```rust
pub struct AiFeatureManager {
    provider: Arc<dyn AiProvider>,
    config: AiConfig,
    sanitizer: DataSanitizer,
    debouncer: Debouncer,
}

impl AiFeatureManager {
    pub fn new(provider: Arc<dyn AiProvider>, config: AiConfig) -> Self;
    pub async fn handle_natural_language(&self, text: &str) -> Result<String>;
    pub async fn handle_error(&self, cmd: &str, error: &str, code: i32)
        -> Result<ErrorAnalysis>;
    pub async fn handle_explain(&self, command: &str) -> Result<String>;
    pub async fn handle_autocomplete(&self, partial: &str) -> Result<Vec<String>>;
    pub async fn check_danger(&self, command: &str) -> Result<DangerAssessment>;
}
```

**Key Behaviors**:
- Builds CommandContext from current state
- Sanitizes data before sending to AI
- Debounces autocomplete requests (300ms)
- Checks feature toggles before making requests

### 8. Data Sanitizer (`ai/sanitizer.rs`)

**Responsibility**: Removes sensitive data before sending to AI

**Interface**:
```rust
pub struct DataSanitizer {
    patterns: Vec<Regex>,
    blacklist: HashSet<String>,
}

impl DataSanitizer {
    pub fn new(config: &SecurityConfig) -> Self;
    pub fn sanitize_command(&self, cmd: &str) -> String;
    pub fn sanitize_history(&self, history: &[String]) -> Vec<String>;
    pub fn sanitize_env(&self, env: &HashMap<String, String>)
        -> HashMap<String, String>;
    pub fn is_sensitive_directory(&self, path: &Path) -> bool;
}
```

**Key Behaviors**:
- Removes patterns matching passwords, API keys, tokens
- Filters environment variables (PATH, HOME allowed; API_KEY blocked)
- Checks directory against blacklist
- Redacts sensitive command arguments

### 9. UI Layout Manager (`ui/layout.rs`)

**Responsibility**: Manages TUI layout and widget positioning

**Interface**:
```rust
pub struct LayoutManager {
    show_sidebar: bool,
    sidebar_width: u16,
}

impl LayoutManager {
    pub fn new(config: &UiConfig) -> Self;
    pub fn layout(&self, area: Rect) -> (Rect, Option<Rect>);
    pub fn toggle_sidebar(&mut self);
}
```

**Key Behaviors**:
- Splits screen between terminal and AI sidebar
- Handles sidebar toggle
- Responsive layout based on terminal size

### 10. Input Handler (`ui/input.rs`)

**Responsibility**: Processes keyboard input and manages keybindings

**Interface**:
```rust
pub struct InputHandler {
    keybindings: KeyBindings,
    mode: InputMode,
}

pub enum InputMode {
    Normal,
    NaturalLanguage,
    Confirmation,
}

impl InputHandler {
    pub fn new(keybindings: KeyBindings) -> Self;
    pub fn handle_key(&mut self, key: KeyEvent) -> InputAction;
}

pub enum InputAction {
    SendToTerminal(Vec<u8>),
    TriggerAiAssist,
    ExplainCommand,
    ToggleSidebar,
    AcceptSuggestion,
    RejectSuggestion,
    None,
}
```

**Key Behaviors**:
- Maps key events to actions based on mode
- Handles special keybindings (Ctrl+Space, Ctrl+E, etc.)
- Manages input mode transitions
- Forwards normal input to PTY

### 11. Config Manager (`config/settings.rs`)

**Responsibility**: Loads, validates, and manages configuration

**Interface**:
```rust
pub struct ConfigManager {
    config: Config,
    path: PathBuf,
}

#[derive(Deserialize, Serialize)]
pub struct Config {
    pub ai: AiConfig,
    pub features: FeatureConfig,
    pub ui: UiConfig,
    pub keybindings: KeyBindings,
    pub security: SecurityConfig,
}

impl ConfigManager {
    pub fn load() -> Result<Self>;
    pub fn save(&self) -> Result<()>;
    pub fn reload(&mut self) -> Result<()>;
    pub fn get_config(&self) -> &Config;
}
```

**Key Behaviors**:
- Loads from `~/.config/nexterm/config.toml`
- Creates default config if missing
- Validates all settings
- Supports hot-reload

### 12. Command History (`utils/history.rs`)

**Responsibility**: Stores and retrieves command history

**Interface**:
```rust
pub struct CommandHistory {
    commands: Vec<HistoryEntry>,
    max_size: usize,
    file_path: PathBuf,
}

pub struct HistoryEntry {
    pub command: String,
    pub timestamp: SystemTime,
    pub exit_code: Option<i32>,
    pub cwd: PathBuf,
}

impl CommandHistory {
    pub fn new(max_size: usize) -> Result<Self>;
    pub fn add(&mut self, entry: HistoryEntry);
    pub fn search(&self, query: &str) -> Vec<&HistoryEntry>;
    pub fn get_recent(&self, n: usize) -> Vec<&HistoryEntry>;
    pub fn save(&self) -> Result<()>;
}
```

**Key Behaviors**:
- Persists to `~/.config/nexterm/history`
- Implements fuzzy search
- Ranks by frequency and recency
- Filters by current directory

## Data Models

### Terminal State
```rust
pub struct TerminalState {
    pub cursor_x: u16,
    pub cursor_y: u16,
    pub fg_color: Color,
    pub bg_color: Color,
    pub bold: bool,
    pub underline: bool,
    pub italic: bool,
    pub buffer: Vec<Vec<Cell>>,
    pub scrollback: VecDeque<Vec<Cell>>,
}

pub struct Cell {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
    pub modifiers: Modifiers,
}
```

### AI Response Models
```rust
pub struct ErrorAnalysis {
    pub explanation: String,
    pub suggested_fix: Option<String>,
    pub related_docs: Vec<String>,
}

pub struct DangerAssessment {
    pub is_dangerous: bool,
    pub risk_level: RiskLevel,
    pub consequences: Vec<String>,
    pub safer_alternative: Option<String>,
}

pub enum RiskLevel {
    Safe,
    Low,
    Medium,
    High,
    Critical,
}
```

### Configuration Models
```rust
#[derive(Deserialize, Serialize)]
pub struct AiConfig {
    pub provider: AiProvider,
    pub model: String,
    pub api_url: Option<String>,
    pub api_key: Option<String>,
    pub timeout_seconds: u64,
}

#[derive(Deserialize, Serialize)]
pub struct FeatureConfig {
    pub natural_language_commands: bool,
    pub error_explanation: bool,
    pub smart_autocomplete: bool,
    pub security_warnings: bool,
    pub command_explanation: bool,
}

#[derive(Deserialize, Serialize)]
pub struct SecurityConfig {
    pub sensitive_patterns: Vec<String>,
    pub directory_blacklist: Vec<String>,
    pub command_blacklist: Vec<String>,
    pub allowed_env_vars: Vec<String>,
}
```

##
Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Based on the requirements analysis, the following correctness properties must hold for Nexterm:

**Property 1: Input forwarding preserves data**
*For any* input byte sequence, when sent to the PTY, the PTY SHALL receive the exact same byte sequence without modification or loss
**Validates: Requirements 1.2**

**Property 2: ANSI parsing is deterministic**
*For any* valid ANSI escape sequence, parsing it multiple times SHALL produce identical terminal state changes
**Validates: Requirements 1.2, 2.3**

**Property 3: Resize signals include correct dimensions**
*For any* terminsions (rows, cols), when the terminal is resized, the SIGWINCH signal SHALL contain those exact dimensions
**Validates: Requirements 1.3**

**Property 4: Sidebar toggle preserves terminal state**
*For any* terminal state, toggling the AI sidebar on and off SHALL result in the same terminal state (buffer, cursor position, colors)
**Validates: Requirements 2.2**

**Property 5: Theme application is complete**
*For any* theme configuration, all UI elements (terminal, sidebar, input) SHALL use colors from that theme exclusively
**Validates: Requirements 2.5, 11.2**

**Property 6: Fuzzy search finds relevant matches**
*For any* command history and search query, all returned results SHALL contain a subsequence matching the query characters in order
**Validates: Requirements 2.4, 9.3**

**Property 7: Config reload applies changes**
*For any* configuration change, after reload, the system SHALL use the new configuration values for all subsequent operations
**Validates: Requirements 3.5**

**Property 8: Natural language commands are sent to AI**
*For any* text following "ai:" prefix, the system SHALL send that text to the configured AI provider for translation
**Validates: Requirements 4.1**

**Property 9: Translated commands require confirmation**
*For any* AI-translated command, the system SHALL not execute it until the user explicitly confirms
**Validates: Requirements 4.2**

**Property 10: Command rejection returns to normal mode**
*For any* rejected translated command, the system SHALL return to normal input mode and discard the command
**Validates: Requirements 4.4**

**Property 11: AI processing doesn't block input**
*For any* AI request in progress, terminal input SHALL continue to be accepted and processed with latency under 50ms
**Validates: Requirements 4.5, 13.1**

**Property 12: Failed commands are captured**
*For any* command that exits with non-zero status, the system SHALL capture both the exit code and error output
**Validates: Requirements 5.1**

**Property 13: Error data is sent to AI when enabled**
*For any* captured error, when error explanation is enabled, the system SHALL send command, error message, and exit code to AI
**Validates: Requirements 5.2**

**Property 14: Disabled features don't call AI**
*For any* AI feature disabled in config, the system SHALL not make any AI provider calls for that feature
**Validates: Requirements 5.5, 10.3**

**Property 15: Autocomplete includes context**
*For any* autocomplete trigger, the context sent to AI SHALL include current directory, git status (if in repo), and recent commands
**Validates: Requirements 6.1**

**Property 16: Autocomplete requests are debounced**
*For any* sequence of rapid typing events, the system SHALL send at most one autocomplete request per 300 milliseconds
**Validates: Requirements 6.4, 13.2**

**Property 17: Git context includes branch**
*For any* command executed in a git repository, the context sent to AI SHALL include the current branch name
**Validates: Requirements 6.5**

**Property 18: Suggestion insertion respects cursor position**
*For any* cursor position and accepted suggestion, the suggested text SHALL be inserted at that exact cursor position
**Validates: Requirements 6.3**

**Property 19: Dangerous patterns trigger warnings**
*For any* command containing dangerous patterns (rm -rf, chmod 777, dd, mkfs), the system SHALL display a warning indicator
**Validates: Requirements 8.1**

**Property 20: Dangerous commands require confirmation**
*For any* command assessed as dangerous by AI, the system SHALL require explicit user confirmation before execution
**Validates: Requirements 8.3**

**Property 21: History ranking considers frequency and recency**
*For any* command history, when displayed, commands SHALL be ranked such that more frequent and more recent commands appear higher
**Validates: Requirements 9.1**

**Property 22: History persistence round-trip**
*For any* command added to history, after persisting to disk and reloading, the command SHALL be present with identical content
**Validates: Requirements 9.4**

**Property 23: Directory context prioritizes local history**
*For any* directory, when accessing history in that directory, commands previously executed in that directory SHALL rank higher than commands from other directories
**Validates: Requirements 9.5**

**Property 24: Sensitive data is sanitized**
*For any* data sent to AI provider, patterns matching passwords, API keys, and tokens SHALL be removed or redacted
**Validates: Requirements 10.1**

**Property 25: Blacklisted directories disable AI**
*For any* directory in the sensitive directory blacklist, when the user is in that directory, all AI features SHALL be disabled
**Validates: Requirements 10.2**

**Property 26: Sensitive environment variables are filtered**
*For any* context sent to AI, environment variables matching sensitive patterns SHALL be excluded
**Validates: Requirements 10.4**

**Property 27: Blacklisted commands are never sent to AI**
*For any* command matching the command blacklist, the system SHALL not send it to any AI provider
**Validates: Requirements 10.5**

**Property 28: Custom keybindings override defaults**
*For any* custom keybinding defined in config, pressing that key combination SHALL trigger the custom action, not the default
**Validates: Requirements 11.1**

**Property 29: Keybinding conflicts are detected**
*For any* configuration with duplicate keybinding assignments, the system SHALL display an error message listing the conflicts
**Validates: Requirements 11.3**

**Property 30: Theme changes apply immediately**
*For any* theme modification, the new colors SHALL be visible in the UI without requiring application restart
**Validates: Requirements 11.4**

**Property 31: Invalid keybindings fall back to defaults**
*For any* invalid keybinding syntax in config, the system SHALL use default keybindings and log a warning
**Validates: Requirements 11.5**

**Property 32: All errors are logged with context**
*For any* error occurring in any subsystem, a log entry SHALL be created containing timestamp, component name, and error details
**Validates: Requirements 12.1**

**Property 33: AI failures don't crash terminal**
*For any* AI provider API failure, the terminal SHALL continue operating normally and display a user-friendly error message
**Validates: Requirements 12.2**

**Property 34: Network timeouts recover quickly**
*For any* network request timeout, the system SHALL cancel the request and return to normal operation within 5 seconds
**Validates: Requirements 12.4**

**Property 35: Debug mode enables detailed logging**
*For any* operation when debug mode is enabled, detailed logs SHALL be written to the log file in the config directory
**Validates: Requirements 12.5**

**Property 36: Response caching avoids redundant requests**
*For any* identical AI request made within 60 seconds, the system SHALL return the cached response without making a new API call
**Validates: Requirements 13.3**

**Property 37: Terminal maintains target frame rate**
*For any* normal terminal operation, the rendering frame rate SHALL be at least 30 frames per second
**Validates: Requirements 13.4**

**Property 38: Commands are syntax highlighted**
*For any* command typed or displayed, command names, flags, arguments, and strings SHALL be rendered in distinct colors
**Validates: Requirements 14.1, 14.2**

**Property 39: Syntax highlighting updates in real-time**
*For any* command being edited, syntax highlighting SHALL update within 50ms of each keystroke
**Validates: Requirements 14.3**

**Property 40: Invalid syntax is highlighted as warning**
*For any* command with invalid syntax, the problematic portion SHALL be highlighted in a warning color
**Validates: Requirements 14.4**

**Property 41: Disabled highlighting shows plain text**
*For any* command when syntax highlighting is disabled in config, the command SHALL be displayed without color formatting
**Validates: Requirements 14.5**

**Property 42: Config parsing validates schema**
*For any* valid TOML config file, parsing SHALL succeed and all settings SHALL match the expected schema types
**Validates: Requirements 15.2**

**Property 43: Invalid TOML shows detailed errors**
*For any* config file with invalid TOML syntax, the error message SHALL include the line number and description of the syntax error
**Validates: Requirements 15.3**

**Property 44: Config serialization round-trip**
*For any* configuration object, serializing to TOML and then parsing SHALL produce an equivalent configuration object
**Validates: Requirements 15.4**

## Error Handling

### Error Categories

1. **PTY Errors**: Child process termination, signal forwarding failures, resize failures
2. **AI Provider Errors**: Network timeouts, API errors, invalid responses, rate limiting
3. **Configuration Errors**: Missing files, invalid TOML, schema validation failures
4. **UI Errors**: Rendering failures, input handling errors
5. **File I/O Errors**: History persistence failures, log write failures

### Error Handling Strategy

**PTY Errors**:
- On child process termination: Clean up resources, display exit message, offer to restart
- On signal forwarding failure: Log error, continue operation
- On resize failure: Log error, retry once, continue with old dimensions

**AI Provider Errors**:
- On network timeout (10s): Cancel request, display "AI unavailable" message, continue terminal operation
- On API error: Parse error response, display user-friendly message, log full error
- On rate limiting: Queue request for retry with exponential backoff
- On invalid response: Log error, display "AI returned invalid response", continue operation

**Configuration Errors**:
- On missing config: Create default config with comments
- On invalid TOML: Display error with line number, fall back to defaults, continue operation
- On schema validation failure: Display which settings are invalid, use defaults for invalid settings

**UI Errors**:
- On rendering failure: Log error, attempt to re-render, fall back to minimal UI if repeated failures
- On input handling error: Log error, discard problematic input, continue accepting new input

**File I/O Errors**:
- On history write failure: Log error, keep history in memory, retry on next command
- On log write failure: Fall back to stderr logging

### Error Recovery

All errors follow this pattern:
1. Log error with full context (component, operation, error details)
2. Attempt recovery if possible (retry, fallback, default values)
3. Display user-friendly message if user action is needed
4. Continue operation - never crash the terminal

## Testing Strategy

### Unit Testing

Unit tests will verify specific behaviors and edge cases:

**Terminal Engine Tests**:
- PTY creation with various shells
- Signal forwarding for each signal type (SIGINT, SIGTSTP, SIGWINCH)
- ANSI parser with specific escape sequences (colors, cursor movement, clear screen)
- Edge cases: empty input, very long lines, rapid resize events

**AI Client Tests**:
- Request formatting for each AI feature
- Response parsing for valid and invalid responses
- Cache hit/miss scenarios
- Timeout handling

**Configuration Tests**:
- Default config creation
- Valid TOML parsing
- Invalid TOML error messages
- Schema validation for each setting type

**Data Sanitizer Tests**:
- Specific sensitive patterns (passwords, API keys, tokens)
- Environment variable filtering
- Directory blacklist matching
- Command blacklist matching

### Property-Based Testing

Property-based tests will verify universal properties across many inputs using the **proptest** crate for Rust. Each test will run a minimum of 100 iterations with randomly generated inputs.

**Test Configuration**:
```rust
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    // Test cases here
}
```

**Property Test Categories**:

1. **Input/Output Properties**:
   - Input forwarding preserves data (Property 1)
   - ANSI parsing determinism (Property 2)
   - Config serialization round-trip (Property 44)
   - History persistence round-trip (Property 22)

2. **State Preservation Properties**:
   - Sidebar toggle preserves terminal state (Property 4)
   - Command rejection returns to normal mode (Property 10)

3. **Data Sanitization Properties**:
   - Sensitive data is sanitized (Property 24)
   - Sensitive env vars are filtered (Property 26)
   - Blacklisted commands are never sent (Property 27)

4. **UI Consistency Properties**:
   - Theme application is complete (Property 5)
   - Syntax highlighting applies to all commands (Property 38)
   - Disabled highlighting shows plain text (Property 41)

5. **Performance Properties**:
   - AI processing doesn't block input (Property 11)
   - Autocomplete requests are debounced (Property 16)
   - Response caching avoids redundant requests (Property 36)
   - Terminal maintains target frame rate (Property 37)

6. **Configuration Properties**:
   - Config reload applies changes (Property 7)
   - Disabled features don't call AI (Property 14)
   - Custom keybindings override defaults (Property 28)

**Generator Strategies**:

```rust
// Generate random terminal dimensions
prop_compose! {
    fn terminal_dimensions()(
        rows in 10u16..200u16,
        cols in 20u16..300u16
    ) -> (u16, u16) {
        (rows, cols)
    }
}

// Generate random ANSI escape sequences
prop_compose! {
    fn ansi_sequence()(
        seq_type in prop::sample::select(&["color", "cursor", "clear"]),
        param in 0u8..255u8
    ) -> String {
        match seq_type {
            "color" => format!("\x1b[{}m", param % 108),
            "cursor" => format!("\x1b[{};{}H", param % 50, param % 80),
            "clear" => "\x1b[2J".to_string(),
            _ => String::new(),
        }
    }
}

// Generate random commands with potential sensitive data
prop_compose! {
    fn command_with_secrets()(
        cmd in "[a-z]{3,10}",
        has_secret in prop::bool::ANY,
        secret_type in prop::sample::select(&["password", "api_key", "token"])
    ) -> String {
        if has_secret {
            format!("{} --{}=secret123", cmd, secret_type)
        } else {
            cmd
        }
    }
}

// Generate random configuration objects
prop_compose! {
    fn config_object()(
        provider in prop::sample::select(&["ollama", "gemini"]),
        model in "[a-z0-9]{5,15}",
        timeout in 5u64..30u64
    ) -> AiConfig {
        AiConfig {
            provider: provider.parse().unwrap(),
            model,
            timeout_seconds: timeout,
            ..Default::default()
        }
    }
}
```

### Integration Testing

Integration tests will verify component interactions:

- PTY → Parser → Renderer pipeline
- Input Handler → AI Feature Manager → AI Provider
- Config Manager → All components using configuration
- Command History → File System persistence

### Performance Testing

Performance tests will verify:
- Terminal rendering maintains 30+ FPS with heavy output
- AI requests timeout after 10 seconds
- Debouncing limits requests to 1 per 300ms
- Cache reduces redundant AI calls by 80%+ for repeated queries

### Security Testing

Security tests will verify:
- No sensitive data in AI requests (manual inspection of logs)
- Blacklisted directories disable AI features
- Dangerous commands require confirmation
- Sanitizer removes all known sensitive patterns

## Implementation Notes

### Async Architecture

All I/O operations use Tokio async runtime:
```rust
#[tokio::main]
async fn main() -> Result<()> {
    let mut pty = PtyManager::new(None)?;
    let ai_provider = create_ai_provider(&config)?;
    let mut ui = UiManager::new()?;

    loop {
        tokio::select! {
            // Non-blocking PTY read
            result = pty.read() => {
                handle_pty_output(result?);
            }
            // Non-blocking user input
            event = ui.next_event() => {
                handle_user_input(event?);
            }
            // Non-blocking AI responses
            response = ai_rx.recv() => {
                handle_ai_response(response?);
            }
        }
    }
}
```

### Prompt Engineering

AI prompts include structured context:
```
You are a terminal assistant. Current context:
- OS: Linux
- Shell: bash
- CWD: /home/user/projects/nexterm
- Git Branch: main
- Recent commands: [ls, cd src, cargo build]

User request: [natural language command or question]

Respond with: [specific format based on feature]
```

### Security Considerations

1. **Data Sanitization**: Remove sensitive patterns before sending to AI
2. **Directory Blacklist**: Disable AI in sensitive directories (~/.ssh, ~/.aws, etc.)
3. **Command Blacklist**: Never send blacklisted commands to AI
4. **Environment Variable Filtering**: Only send safe env vars (PATH, HOME, SHELL)
5. **Confirmation for Dangerous Commands**: Require explicit confirmation for destructive operations

### Performance Optimizations

1. **Response Caching**: LRU cache with 60-second TTL
2. **Debouncing**: 300ms debounce for autocomplete
3. **Lazy Loading**: AI features only initialize when first used
4. **Async Everything**: All I/O is non-blocking
5. **Efficient Rendering**: Only re-render changed regions

### Cross-Platform Considerations

- Use `portable-pty` for cross-platform PTY support
- Use `crossterm` for cross-platform terminal control
- Handle platform-specific shell defaults (bash on Linux/macOS, PowerShell on Windows)
- Test signal handling on each platform (Windows has limited signal support)

## Dependencies

### Core Dependencies
- `tokio` (1.35+): Async runtime
- `portable-pty` (0.8+): Cross-platform PTY
- `ratatui` (0.25+): TUI framework
- `crossterm` (0.27+): Terminal control

### AI Integration
- `reqwest` (0.11+): HTTP client for API calls
- `serde` (1.0+): Serialization
- `serde_json` (1.0+): JSON parsing

### Configuration
- `toml` (0.8+): TOML parsing
- `serde` (1.0+): Config serialization

### Testing
- `proptest` (1.4+): Property-based testing
- `tokio-test` (0.4+): Async testing utilities

### Utilities
- `anyhow` (1.0+): Error handling
- `thiserror` (1.0+): Error types
- `clap` (4.4+): CLI argument parsing
- `regex` (1.10+): Pattern matching for sanitization
- `lru` (0.12+): LRU cache implementation

## Deployment

### Installation
```bash
cargo install nexterm
```

### Configuration
Default config created at `~/.config/nexterm/config.toml` on first run.

### Running
```bash
nexterm
```

### Building from Source
```bash
git clone https://github.com/user/nexterm
cd nexterm
cargo build --release
./target/release/nexterm
```
