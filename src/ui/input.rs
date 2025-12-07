use crate::config::settings::KeyBindings;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Input mode for the terminal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    /// Normal terminal input mode
    Normal,
    /// Natural language command input mode (after "ai:" prefix)
    NaturalLanguage,
    /// Confirmation mode (for accepting/rejecting AI suggestions)
    Confirmation,
}

/// Actions that can be triggered by input
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    /// Send raw bytes to the terminal
    SendToTerminal(Vec<u8>),
    /// Trigger AI assistance (Ctrl+Space)
    TriggerAiAssist,
    /// Explain current command (Ctrl+E)
    ExplainCommand,
    /// Toggle AI sidebar (Ctrl+B)
    ToggleSidebar,
    /// Accept AI suggestion (Enter in confirmation mode)
    AcceptSuggestion,
    /// Reject AI suggestion (Esc in confirmation mode)
    RejectSuggestion,
    /// No action
    None,
}

/// Input handler for managing keyboard input and keybindings
pub struct InputHandler {
    keybindings: KeyBindingMap,
    mode: InputMode,
}

/// Internal representation of keybindings
struct KeyBindingMap {
    ai_assist: KeyBinding,
    explain_command: KeyBinding,
    toggle_sidebar: KeyBinding,
}

/// Represents a key combination
#[derive(Debug, Clone, PartialEq, Eq)]
struct KeyBinding {
    code: KeyCode,
    modifiers: KeyModifiers,
}

impl KeyBinding {
    /// Parse a keybinding string (e.g., "Ctrl+Space", "Alt+E")
    fn parse(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.split('+').collect();
        if parts.is_empty() {
            return None;
        }

        let mut modifiers = KeyModifiers::empty();
        let mut key_part = parts[parts.len() - 1];

        // Parse modifiers
        for part in &parts[..parts.len() - 1] {
            match part.trim().to_lowercase().as_str() {
                "ctrl" | "control" => modifiers |= KeyModifiers::CONTROL,
                "alt" => modifiers |= KeyModifiers::ALT,
                "shift" => modifiers |= KeyModifiers::SHIFT,
                _ => return None,
            }
        }

        // Parse key code
        let code = match key_part.trim().to_lowercase().as_str() {
            "space" => KeyCode::Char(' '),
            "enter" | "return" => KeyCode::Enter,
            "tab" => KeyCode::Tab,
            "backspace" => KeyCode::Backspace,
            "esc" | "escape" => KeyCode::Esc,
            "up" => KeyCode::Up,
            "down" => KeyCode::Down,
            "left" => KeyCode::Left,
            "right" => KeyCode::Right,
            s if s.len() == 1 => {
                let ch = s.chars().next()?;
                KeyCode::Char(ch)
            }
            _ => return None,
        };

        Some(KeyBinding { code, modifiers })
    }

    /// Check if this keybinding matches a key event
    fn matches(&self, event: &KeyEvent) -> bool {
        self.code == event.code && self.modifiers == event.modifiers
    }
}

impl KeyBindingMap {
    /// Create keybinding map from configuration
    fn from_config(config: &KeyBindings) -> Self {
        Self {
            ai_assist: KeyBinding::parse(&config.ai_assist)
                .unwrap_or(KeyBinding {
                    code: KeyCode::Char(' '),
                    modifiers: KeyModifiers::CONTROL,
                }),
            explain_command: KeyBinding::parse(&config.explain_command)
                .unwrap_or(KeyBinding {
                    code: KeyCode::Char('e'),
                    modifiers: KeyModifiers::CONTROL,
                }),
            toggle_sidebar: KeyBinding::parse(&config.toggle_sidebar)
                .unwrap_or(KeyBinding {
                    code: KeyCode::Char('b'),
                    modifiers: KeyModifiers::CONTROL,
                }),
        }
    }

    /// Check for keybinding conflicts
    fn has_conflicts(&self) -> Vec<String> {
        let mut conflicts = Vec::new();
        let bindings = vec![
            ("ai_assist", &self.ai_assist),
            ("explain_command", &self.explain_command),
            ("toggle_sidebar", &self.toggle_sidebar),
        ];

        for i in 0..bindings.len() {
            for j in (i + 1)..bindings.len() {
                if bindings[i].1 == bindings[j].1 {
                    conflicts.push(format!(
                        "{} and {} have the same keybinding",
                        bindings[i].0, bindings[j].0
                    ));
                }
            }
        }

        conflicts
    }
}

impl InputHandler {
    /// Create a new input handler with the given keybindings
    pub fn new(keybindings: KeyBindings) -> Self {
        Self {
            keybindings: KeyBindingMap::from_config(&keybindings),
            mode: InputMode::Normal,
        }
    }

    /// Handle a key event and return the appropriate action
    pub fn handle_key(&mut self, event: KeyEvent) -> InputAction {
        match self.mode {
            InputMode::Normal => self.handle_normal_mode(event),
            InputMode::NaturalLanguage => self.handle_natural_language_mode(event),
            InputMode::Confirmation => self.handle_confirmation_mode(event),
        }
    }

    /// Handle key events in normal mode
    fn handle_normal_mode(&mut self, event: KeyEvent) -> InputAction {
        // Check for special keybindings first
        if self.keybindings.ai_assist.matches(&event) {
            return InputAction::TriggerAiAssist;
        }

        if self.keybindings.explain_command.matches(&event) {
            return InputAction::ExplainCommand;
        }

        if self.keybindings.toggle_sidebar.matches(&event) {
            return InputAction::ToggleSidebar;
        }

        // Forward normal input to terminal
        self.key_event_to_bytes(event)
    }

    /// Handle key events in natural language mode
    fn handle_natural_language_mode(&mut self, event: KeyEvent) -> InputAction {
        match event.code {
            KeyCode::Enter => {
                // Submit natural language command
                self.mode = InputMode::Confirmation;
                InputAction::None
            }
            KeyCode::Esc => {
                // Cancel natural language mode
                self.mode = InputMode::Normal;
                InputAction::None
            }
            _ => {
                // Forward input for natural language text
                self.key_event_to_bytes(event)
            }
        }
    }

    /// Handle key events in confirmation mode
    fn handle_confirmation_mode(&mut self, event: KeyEvent) -> InputAction {
        match event.code {
            KeyCode::Enter | KeyCode::Char('y') | KeyCode::Char('Y') => {
                self.mode = InputMode::Normal;
                InputAction::AcceptSuggestion
            }
            KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => {
                self.mode = InputMode::Normal;
                InputAction::RejectSuggestion
            }
            _ => InputAction::None,
        }
    }

    /// Convert a key event to bytes for terminal input
    fn key_event_to_bytes(&self, event: KeyEvent) -> InputAction {
        let bytes = match event.code {
            KeyCode::Char(c) => {
                if event.modifiers.contains(KeyModifiers::CONTROL) {
                    // Ctrl+key combinations
                    if c.is_ascii_lowercase() || c.is_ascii_uppercase() {
                        let ctrl_char = (c.to_ascii_uppercase() as u8 - b'A' + 1) as char;
                        vec![ctrl_char as u8]
                    } else {
                        vec![c as u8]
                    }
                } else if event.modifiers.contains(KeyModifiers::ALT) {
                    // Alt+key combinations (ESC prefix)
                    vec![0x1b, c as u8]
                } else {
                    // Regular character
                    c.to_string().into_bytes()
                }
            }
            KeyCode::Enter => vec![b'\r'],
            KeyCode::Backspace => vec![0x7f],
            KeyCode::Tab => vec![b'\t'],
            KeyCode::Esc => vec![0x1b],
            KeyCode::Up => vec![0x1b, b'[', b'A'],
            KeyCode::Down => vec![0x1b, b'[', b'B'],
            KeyCode::Right => vec![0x1b, b'[', b'C'],
            KeyCode::Left => vec![0x1b, b'[', b'D'],
            KeyCode::Home => vec![0x1b, b'[', b'H'],
            KeyCode::End => vec![0x1b, b'[', b'F'],
            KeyCode::PageUp => vec![0x1b, b'[', b'5', b'~'],
            KeyCode::PageDown => vec![0x1b, b'[', b'6', b'~'],
            KeyCode::Delete => vec![0x1b, b'[', b'3', b'~'],
            KeyCode::Insert => vec![0x1b, b'[', b'2', b'~'],
            _ => vec![],
        };

        if bytes.is_empty() {
            InputAction::None
        } else {
            InputAction::SendToTerminal(bytes)
        }
    }

    /// Get the current input mode
    pub fn mode(&self) -> InputMode {
        self.mode
    }

    /// Set the input mode
    pub fn set_mode(&mut self, mode: InputMode) {
        self.mode = mode;
    }

    /// Check for keybinding conflicts
    pub fn check_conflicts(&self) -> Vec<String> {
        self.keybindings.has_conflicts()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_keybindings() -> KeyBindings {
        KeyBindings {
            ai_assist: "Ctrl+Space".to_string(),
            explain_command: "Ctrl+E".to_string(),
            toggle_sidebar: "Ctrl+B".to_string(),
        }
    }

    #[test]
    fn test_input_handler_creation() {
        let keybindings = create_test_keybindings();
        let handler = InputHandler::new(keybindings);

        assert_eq!(handler.mode(), InputMode::Normal);
    }

    #[test]
    fn test_keybinding_parsing() {
        let binding = KeyBinding::parse("Ctrl+Space").unwrap();
        assert_eq!(binding.code, KeyCode::Char(' '));
        assert!(binding.modifiers.contains(KeyModifiers::CONTROL));

        let binding = KeyBinding::parse("Alt+E").unwrap();
        assert_eq!(binding.code, KeyCode::Char('e'));
        assert!(binding.modifiers.contains(KeyModifiers::ALT));

        let binding = KeyBinding::parse("Ctrl+Shift+A").unwrap();
        assert_eq!(binding.code, KeyCode::Char('a'));
        assert!(binding.modifiers.contains(KeyModifiers::CONTROL));
        assert!(binding.modifiers.contains(KeyModifiers::SHIFT));
    }

    #[test]
    fn test_keybinding_parsing_invalid() {
        assert!(KeyBinding::parse("").is_none());
        assert!(KeyBinding::parse("InvalidKey").is_none());
        assert!(KeyBinding::parse("Ctrl+").is_none());
    }

    #[test]
    fn test_trigger_ai_assist() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        let event = KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL);
        let action = handler.handle_key(event);

        assert_eq!(action, InputAction::TriggerAiAssist);
    }

    #[test]
    fn test_explain_command() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        let event = KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL);
        let action = handler.handle_key(event);

        assert_eq!(action, InputAction::ExplainCommand);
    }

    #[test]
    fn test_toggle_sidebar() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        let event = KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL);
        let action = handler.handle_key(event);

        assert_eq!(action, InputAction::ToggleSidebar);
    }

    #[test]
    fn test_normal_character_input() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        let event = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
        let action = handler.handle_key(event);

        match action {
            InputAction::SendToTerminal(bytes) => {
                assert_eq!(bytes, vec![b'a']);
            }
            _ => panic!("Expected SendToTerminal action"),
        }
    }

    #[test]
    fn test_enter_key() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        let event = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        let action = handler.handle_key(event);

        match action {
            InputAction::SendToTerminal(bytes) => {
                assert_eq!(bytes, vec![b'\r']);
            }
            _ => panic!("Expected SendToTerminal action"),
        }
    }

    #[test]
    fn test_arrow_keys() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        let event = KeyEvent::new(KeyCode::Up, KeyModifiers::NONE);
        let action = handler.handle_key(event);
        match action {
            InputAction::SendToTerminal(bytes) => {
                assert_eq!(bytes, vec![0x1b, b'[', b'A']);
            }
            _ => panic!("Expected SendToTerminal action"),
        }
    }

    #[test]
    fn test_mode_transitions() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        assert_eq!(handler.mode(), InputMode::Normal);

        handler.set_mode(InputMode::NaturalLanguage);
        assert_eq!(handler.mode(), InputMode::NaturalLanguage);

        handler.set_mode(InputMode::Confirmation);
        assert_eq!(handler.mode(), InputMode::Confirmation);
    }

    #[test]
    fn test_natural_language_mode_enter() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        handler.set_mode(InputMode::NaturalLanguage);

        let event = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        let action = handler.handle_key(event);

        assert_eq!(action, InputAction::None);
        assert_eq!(handler.mode(), InputMode::Confirmation);
    }

    #[test]
    fn test_natural_language_mode_escape() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        handler.set_mode(InputMode::NaturalLanguage);

        let event = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        let action = handler.handle_key(event);

        assert_eq!(action, InputAction::None);
        assert_eq!(handler.mode(), InputMode::Normal);
    }

    #[test]
    fn test_confirmation_mode_accept() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        handler.set_mode(InputMode::Confirmation);

        let event = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        let action = handler.handle_key(event);

        assert_eq!(action, InputAction::AcceptSuggestion);
        assert_eq!(handler.mode(), InputMode::Normal);
    }

    #[test]
    fn test_confirmation_mode_reject() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        handler.set_mode(InputMode::Confirmation);

        let event = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        let action = handler.handle_key(event);

        assert_eq!(action, InputAction::RejectSuggestion);
        assert_eq!(handler.mode(), InputMode::Normal);
    }

    #[test]
    fn test_confirmation_mode_yes_no() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        handler.set_mode(InputMode::Confirmation);

        // Test 'y' for yes
        let event = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE);
        let action = handler.handle_key(event);
        assert_eq!(action, InputAction::AcceptSuggestion);

        handler.set_mode(InputMode::Confirmation);

        // Test 'n' for no
        let event = KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE);
        let action = handler.handle_key(event);
        assert_eq!(action, InputAction::RejectSuggestion);
    }

    #[test]
    fn test_ctrl_key_combinations() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        // Ctrl+C
        let event = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        let action = handler.handle_key(event);
        match action {
            InputAction::SendToTerminal(bytes) => {
                assert_eq!(bytes, vec![3]); // Ctrl+C = 0x03
            }
            _ => panic!("Expected SendToTerminal action"),
        }
    }

    #[test]
    fn test_alt_key_combinations() {
        let keybindings = create_test_keybindings();
        let mut handler = InputHandler::new(keybindings);

        // Alt+A
        let event = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::ALT);
        let action = handler.handle_key(event);
        match action {
            InputAction::SendToTerminal(bytes) => {
                assert_eq!(bytes, vec![0x1b, b'a']); // ESC + 'a'
            }
            _ => panic!("Expected SendToTerminal action"),
        }
    }

    #[test]
    fn test_no_keybinding_conflicts() {
        let keybindings = create_test_keybindings();
        let handler = InputHandler::new(keybindings);

        let conflicts = handler.check_conflicts();
        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_keybinding_conflicts_detected() {
        let keybindings = KeyBindings {
            ai_assist: "Ctrl+Space".to_string(),
            explain_command: "Ctrl+Space".to_string(), // Conflict!
            toggle_sidebar: "Ctrl+B".to_string(),
        };

        let handler = InputHandler::new(keybindings);
        let conflicts = handler.check_conflicts();

        assert!(!conflicts.is_empty());
        assert!(conflicts[0].contains("ai_assist"));
        assert!(conflicts[0].contains("explain_command"));
    }

    #[test]
    fn test_invalid_keybinding_fallback() {
        let keybindings = KeyBindings {
            ai_assist: "InvalidKey".to_string(),
            explain_command: "Ctrl+E".to_string(),
            toggle_sidebar: "Ctrl+B".to_string(),
        };

        let mut handler = InputHandler::new(keybindings);

        // Should fall back to default (Ctrl+Space)
        let event = KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL);
        let action = handler.handle_key(event);

        assert_eq!(action, InputAction::TriggerAiAssist);
    }
}


#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    // Generate random keybinding strings
    prop_compose! {
        fn keybinding_string()(
            modifier in prop::sample::select(&["Ctrl", "Alt", "Shift"]),
            key in prop::sample::select(&["A", "B", "C", "E", "Space", "Enter"])
        ) -> String {
            format!("{}+{}", modifier, key)
        }
    }

    // **Feature: nexterm, Property 28: Custom keybindings override defaults**
    // **Validates: Requirements 11.1**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_custom_keybindings_override_defaults(
            custom_key in prop::sample::select(&["A", "B", "C", "D", "F", "G"])
        ) {
            // Create custom keybinding
            let custom_binding = format!("Ctrl+{}", custom_key);
            let keybindings = KeyBindings {
                ai_assist: custom_binding.clone(),
                explain_command: "Ctrl+E".to_string(),
                toggle_sidebar: "Ctrl+B".to_string(),
            };

            let mut handler = InputHandler::new(keybindings);

            // The custom keybinding should trigger AI assist
            let event = KeyEvent::new(
                KeyCode::Char(custom_key.to_lowercase().chars().next().unwrap()),
                KeyModifiers::CONTROL
            );
            let action = handler.handle_key(event);

            prop_assert_eq!(action, InputAction::TriggerAiAssist,
                "Custom keybinding {} should trigger AI assist", custom_binding);

            // The default Ctrl+Space should NOT trigger AI assist (unless it's the custom key)
            if custom_key != "Space" {
                let default_event = KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL);
                let default_action = handler.handle_key(default_event);

                // Should send to terminal, not trigger AI assist
                prop_assert!(
                    matches!(default_action, InputAction::SendToTerminal(_)),
                    "Default keybinding should not work when overridden"
                );
            }
        }
    }

    // **Feature: nexterm, Property 29: Keybinding conflicts are detected**
    // **Validates: Requirements 11.3**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_keybinding_conflicts_detected(
            key in prop::sample::select(&["A", "B", "C", "D", "E", "F", "Space"])
        ) {
            let binding = format!("Ctrl+{}", key);

            // Create conflicting keybindings
            let keybindings = KeyBindings {
                ai_assist: binding.clone(),
                explain_command: binding.clone(), // Conflict!
                toggle_sidebar: "Ctrl+B".to_string(),
            };

            let handler = InputHandler::new(keybindings);
            let conflicts = handler.check_conflicts();

            // Should detect the conflict
            prop_assert!(!conflicts.is_empty(), "Should detect keybinding conflict");
            prop_assert!(
                conflicts[0].contains("ai_assist") && conflicts[0].contains("explain_command"),
                "Conflict message should mention both conflicting bindings"
            );
        }

        #[test]
        fn test_no_conflicts_with_different_bindings(
            key1 in prop::sample::select(&["A", "B", "C"]),
            key2 in prop::sample::select(&["D", "E", "F"]),
            key3 in prop::sample::select(&["G", "H", "I"])
        ) {
            let keybindings = KeyBindings {
                ai_assist: format!("Ctrl+{}", key1),
                explain_command: format!("Ctrl+{}", key2),
                toggle_sidebar: format!("Ctrl+{}", key3),
            };

            let handler = InputHandler::new(keybindings);
            let conflicts = handler.check_conflicts();

            // Should not detect any conflicts
            prop_assert!(conflicts.is_empty(), "Should not detect conflicts with different bindings");
        }
    }

    // **Feature: nexterm, Property 31: Invalid keybindings fall back to defaults**
    // **Validates: Requirements 11.5**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn test_invalid_keybindings_fallback_to_defaults(
            invalid_binding in prop::sample::select(&[
                "InvalidKey",
                "Ctrl+",
                "",
                "NotAKey",
                "Ctrl+InvalidKey",
                "BadModifier+A"
            ])
        ) {
            let keybindings = KeyBindings {
                ai_assist: invalid_binding.to_string(),
                explain_command: "Ctrl+E".to_string(),
                toggle_sidebar: "Ctrl+B".to_string(),
            };

            let mut handler = InputHandler::new(keybindings);

            // Should fall back to default (Ctrl+Space)
            let event = KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL);
            let action = handler.handle_key(event);

            prop_assert_eq!(
                action,
                InputAction::TriggerAiAssist,
                "Invalid keybinding '{}' should fall back to default Ctrl+Space",
                invalid_binding
            );
        }

        #[test]
        fn test_partial_invalid_keybindings(
            valid_key in prop::sample::select(&["A", "C", "D", "E", "F"])
        ) {
            // One invalid, two valid (avoid "B" which conflicts with toggle_sidebar)
            let keybindings = KeyBindings {
                ai_assist: "InvalidKey".to_string(),
                explain_command: format!("Ctrl+{}", valid_key),
                toggle_sidebar: "Ctrl+B".to_string(),
            };

            let mut handler = InputHandler::new(keybindings);

            // Invalid one should fall back to default
            let event1 = KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL);
            let action1 = handler.handle_key(event1);
            prop_assert_eq!(action1, InputAction::TriggerAiAssist);

            // Valid ones should work
            let event2 = KeyEvent::new(
                KeyCode::Char(valid_key.to_lowercase().chars().next().unwrap()),
                KeyModifiers::CONTROL
            );
            let action2 = handler.handle_key(event2);
            prop_assert_eq!(action2, InputAction::ExplainCommand);

            let event3 = KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL);
            let action3 = handler.handle_key(event3);
            prop_assert_eq!(action3, InputAction::ToggleSidebar);
        }
    }
}
