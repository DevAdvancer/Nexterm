use super::{AiProvider, CommandContext, DangerAssessment, ErrorAnalysis, RiskLevel};
use anyhow::{Context, Result};
use async_trait::async_trait;
use lru::LruCache;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::sync::Mutex;

/// Cached response with timestamp
#[derive(Clone, Debug)]
struct CachedResponse {
    response: String,
    timestamp: SystemTime,
}

impl CachedResponse {
    fn new(response: String) -> Self {
        Self {
            response,
            timestamp: SystemTime::now(),
        }
    }

    fn is_expired(&self, ttl: Duration) -> bool {
        self.timestamp
            .elapsed()
            .map(|elapsed| elapsed > ttl)
            .unwrap_or(true)
    }
}

/// Ollama API client
pub struct OllamaClient {
    base_url: String,
    model: String,
    client: Client,
    cache: Arc<Mutex<LruCache<String, CachedResponse>>>,
    cache_ttl: Duration,
    timeout: Duration,
}

impl OllamaClient {
    /// Create a new Ollama client
    pub fn new(base_url: String, model: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to create HTTP client");

        // Cache size of 100 entries
        let cache = Arc::new(Mutex::new(LruCache::new(
            NonZeroUsize::new(100).unwrap(),
        )));

        Self {
            base_url,
            model,
            client,
            cache,
            cache_ttl: Duration::from_secs(60),
            timeout: Duration::from_secs(10),
        }
    }

    /// Get a cached response if available and not expired
    async fn get_cached(&self, key: &str) -> Option<String> {
        let mut cache = self.cache.lock().await;
        if let Some(cached) = cache.get(key) {
            if !cached.is_expired(self.cache_ttl) {
                return Some(cached.response.clone());
            }
        }
        None
    }

    /// Store a response in the cache
    async fn set_cache(&self, key: String, response: String) {
        let mut cache = self.cache.lock().await;
        cache.put(key, CachedResponse::new(response));
    }

    /// Make a request to the Ollama API
    async fn make_request(&self, prompt: String) -> Result<String> {
        // Check cache first
        let cache_key = format!("{}:{}", self.model, prompt);
        if let Some(cached) = self.get_cached(&cache_key).await {
            return Ok(cached);
        }

        let request = OllamaRequest {
            model: self.model.clone(),
            prompt: prompt.clone(),
            stream: false,
        };

        let url = format!("{}/api/generate", self.base_url);
        let response = self
            .client
            .post(&url)
            .json(&request)
            .timeout(self.timeout)
            .send()
            .await
            .context("Failed to send request to Ollama")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            anyhow::bail!("Ollama API error ({}): {}", status, error_text);
        }

        let ollama_response: OllamaResponse = response
            .json()
            .await
            .context("Failed to parse Ollama response")?;

        let result = ollama_response.response;

        // Cache the response
        self.set_cache(cache_key, result.clone()).await;

        Ok(result)
    }

    /// Build context string for prompts
    fn build_context_string(&self, context: &CommandContext) -> String {
        let mut ctx = String::new();
        ctx.push_str(&format!("Current directory: {}\n", context.cwd.display()));

        if let Some(branch) = &context.git_branch {
            ctx.push_str(&format!("Git branch: {}\n", branch));
        }

        if !context.recent_commands.is_empty() {
            ctx.push_str("Recent commands:\n");
            for cmd in context.recent_commands.iter().take(5) {
                ctx.push_str(&format!("  - {}\n", cmd));
            }
        }

        if !context.env_vars.is_empty() {
            ctx.push_str("Environment variables:\n");
            for (key, value) in context.env_vars.iter() {
                ctx.push_str(&format!("  {}={}\n", key, value));
            }
        }

        ctx
    }
}

#[async_trait]
impl AiProvider for OllamaClient {
    async fn translate_command(&self, nl_text: &str, context: &CommandContext) -> Result<String> {
        let context_str = self.build_context_string(context);
        let prompt = format!(
            "You are a terminal command translator. Convert natural language to shell commands.\n\n\
            Context:\n{}\n\
            User request: {}\n\n\
            Respond with ONLY the shell command, no explanations or markdown formatting.",
            context_str, nl_text
        );

        self.make_request(prompt).await
    }

    async fn explain_command(&self, command: &str, context: &CommandContext) -> Result<String> {
        let context_str = self.build_context_string(context);
        let prompt = format!(
            "You are a terminal command explainer. Explain what the command does in detail.\n\n\
            Context:\n{}\n\
            Command: {}\n\n\
            Provide a clear explanation including:\n\
            - What the command does\n\
            - What each flag/argument means\n\
            - Any potential risks or side effects",
            context_str, command
        );

        self.make_request(prompt).await
    }

    async fn analyze_error(
        &self,
        command: &str,
        error: &str,
        exit_code: i32,
        context: &CommandContext,
    ) -> Result<ErrorAnalysis> {
        let context_str = self.build_context_string(context);
        let prompt = format!(
            "You are a terminal error analyzer. Analyze the error and provide helpful guidance.\n\n\
            Context:\n{}\n\
            Command: {}\n\
            Exit code: {}\n\
            Error output:\n{}\n\n\
            Provide:\n\
            1. An explanation of what went wrong\n\
            2. A suggested fix (if applicable)\n\
            3. Related documentation links (if applicable)\n\n\
            Format your response as:\n\
            EXPLANATION: <explanation>\n\
            FIX: <suggested command or action>\n\
            DOCS: <documentation links, one per line>",
            context_str, command, exit_code, error
        );

        let response = self.make_request(prompt).await?;

        // Parse the response
        let mut explanation = String::new();
        let mut suggested_fix = None;
        let mut related_docs = Vec::new();

        let mut current_section = "";
        for line in response.lines() {
      if line.starts_with("EXPLANATION:") {
                current_section = "explanation";
                explanation = line.trim_start_matches("EXPLANATION:").trim().to_string();
            } else if line.starts_with("FIX:") {
                current_section = "fix";
                suggested_fix = Some(line.trim_start_matches("FIX:").trim().to_string());
            } else if line.starts_with("DOCS:") {
                current_section = "docs";
                let doc = line.trim_start_matches("DOCS:").trim();
                if !doc.is_empty() {
                    related_docs.push(doc.to_string());
                }
            } else if !line.trim().is_empty() {
                match current_section {
                    "explanation" => {
                        explanation.push('\n');
                        explanation.push_str(line);
                    }
                    "fix" => {
                        if let Some(ref mut fix) = suggested_fix {
                            fix.push('\n');
                            fix.push_str(line);
                        }
                    }
                    "docs" => {
                        related_docs.push(line.trim().to_string());
                    }
                    _ => {}
                }
            }
        }

        // If parsing failed, use the entire response as explanation
        if explanation.is_empty() {
            explanation = response;
        }

        Ok(ErrorAnalysis {
            explanation,
            suggested_fix,
            related_docs,
        })
    }

    async fn suggest_completion(
        &self,
        partial: &str,
        context: &CommandContext,
    ) -> Result<Vec<String>> {
        let context_str = self.build_context_string(context);
        let prompt = format!(
            "You are a terminal autocomplete assistant. Suggest command completions.\n\n\
            Context:\n{}\n\
            Partial command: {}\n\n\
            Provide up to 5 relevant command completions, one per line.\n\
            Only provide the completion text, no explanations or numbering.",
            context_str, partial
        );

        let response = self.make_request(prompt).await?;

        // Parse suggestions (one per line)
        let suggestions: Vec<String> = response
            .lines()
            .filter(|line| !line.trim().is_empty())
            .take(5)
            .map(|line| line.trim().to_string())
            .collect();

        Ok(suggestions)
    }

    async fn assess_danger(&self, command: &str) -> Result<DangerAssessment> {
        let prompt = format!(
            "You are a command safety analyzer. Assess the danger level of this command.\n\n\
            Command: {}\n\n\
            Analyze the command and provide:\n\
            1. Risk level (SAFE, LOW, MEDIUM, HIGH, or CRITICAL)\n\
            2. Potential consequences (one per line)\n\
            3. A safer alternative (if applicable)\n\n\
            Format your response as:\n\
            RISK: <SAFE|LOW|MEDIUM|HIGH|CRITICAL>\n\
            CONSEQUENCES:\n\
            - <consequence 1>\n\
            - <consequence 2>\n\
            ALTERNATIVE: <safer command>",
            command
        );

        let response = self.make_request(prompt).await?;

        // Parse the response
        let mut risk_level = RiskLevel::Safe;
        let mut consequences = Vec::new();
        let mut safer_alternative = None;

        let mut current_section = "";
        for line in response.lines() {
            if line.starts_with("RISK:") {
                let risk_str = line.trim_start_matches("RISK:").trim().to_uppercase();
                risk_level = match risk_str.as_str() {
                    "SAFE" => RiskLevel::Safe,
                    "LOW" => RiskLevel::Low,
                    "MEDIUM" => RiskLevel::Medium,
                    "HIGH" => RiskLevel::High,
                    "CRITICAL" => RiskLevel::Critical,
                    _ => RiskLevel::Safe,
                };
            } else if line.starts_with("CONSEQUENCES:") {
                current_section = "consequences";
            } else if line.starts_with("ALTERNATIVE:") {
                current_section = "alternative";
                safer_alternative = Some(line.trim_start_matches("ALTERNATIVE:").trim().to_string());
            } else if !line.trim().is_empty() {
                match current_section {
                    "consequences" => {
                        let consequence = line.trim().trim_start_matches('-').trim();
                        if !consequence.is_empty() {
                            consequences.push(consequence.to_string());
                        }
                    }
                    "alternative" => {
                        if let Some(ref mut alt) = safer_alternative {
                            alt.push('\n');
                            alt.push_str(line.trim());
                        }
                    }
    _ => {}
                }
            }
        }

        let is_dangerous = risk_level.is_dangerous();

        Ok(DangerAssessment {
            is_dangerous,
            risk_level,
            consequences,
            safer_alternative,
        })
    }
}

/// Ollama API request structure
#[derive(Debug, Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
}

/// Ollama API response structure
#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_cache_avoids_redundant_lookups() {
        // Property 36: Response caching avoids redundant requests
        // For any identical AI request made within 60 seconds, the system SHALL return the cached response
        let client = OllamaClient::new("http://localhost:11434".to_string(), "gemma2:2b".to_string());

        // Simulate caching a response
        let cache_key = "test_model:test_prompt".to_string();
        let cached_response = "cached result".to_string();
        client.set_cache(cache_key.clone(), cached_response.clone()).await;

        // Verify we can retrieve the cached response
        let retrieved = client.get_cached(&cache_key).await;
        assert_eq!(retrieved, Some(cached_response.clone()));

        // Verify the same key returns the same cached response (no redundant request needed)
        let retrieved_again = client.get_cached(&cache_key).await;
        assert_eq!(retrieved_again, Some(cached_response));
    }

    #[tokio::test]
    async fn test_cache_expiry_after_ttl() {
        // Verify that cached responses expire after TTL
        let _client = OllamaClient::new("http://localhost:11434".to_string(), "gemma2:2b".to_string());

        // Create an expired cached response
        let expired_response = CachedResponse {
            response: "expired".to_string(),
            timestamp: SystemTime::now() - Duration::from_secs(120), // 2 minutes ago
        };

        // Verify it's expired
        assert!(expired_response.is_expired(Duration::from_secs(60)));

        // Create a fresh cached response
        let fresh_response = CachedResponse::new("fresh".to_string());

        // Verify it's not expired
        assert!(!fresh_response.is_expired(Duration::from_secs(60)));
    }

    #[test]
    fn test_ollama_client_creation() {
        let client = OllamaClient::new("http://localhost:11434".to_string(), "gemma2:2b".to_string());
        assert_eq!(client.base_url, "http://localhost:11434");
        assert_eq!(client.model, "gemma2:2b");
    }

    #[test]
    fn test_cached_response_expiry() {
        let response = CachedResponse::new("test".to_string());
        assert!(!response.is_expired(Duration::from_secs(60)));

        let old_response = CachedResponse {
            response: "test".to_string(),
            timestamp: SystemTime::now() - Duration::from_secs(120),
        };
        assert!(old_response.is_expired(Duration::from_secs(60)));
    }

    #[test]
    fn test_build_context_string() {
        let client = OllamaClient::new("http://localhost:11434".to_string(), "gemma2:2b".to_string());
        let mut context = CommandContext::new(std::path::PathBuf::from("/home/user"));
        context.git_branch = Some("main".to_string());
        context.recent_commands = vec!["ls".to_string(), "pwd".to_string()];

        let context_str = client.build_context_string(&context);

        assert!(context_str.contains("/home/user"));
        assert!(context_str.contains("main"));
        assert!(context_str.contains("ls"));
        assert!(context_str.contains("pwd"));
    }

    #[test]
    fn test_translate_command_request_format() {
        let client = OllamaClient::new("http://localhost:11434".to_string(), "gemma2:2b".to_string());
        let context = CommandContext::new(std::path::PathBuf::from("/home/user"))
            .with_git_branch(Some("main".to_string()))
            .with_recent_commands(vec!["ls".to_string()]);

        let context_str = client.build_context_string(&context);

        // Verify the context string contains expected elements
        assert!(context_str.contains("Current directory: /home/user"));
        assert!(context_str.contains("Git branch: main"));
        assert!(context_str.contains("Recent commands:"));
        assert!(context_str.contains("ls"));

        // Verify that a translate command prompt would include the natural language text
        let nl_text = "list all files";
        let prompt = format!(
            "You are a terminal command translator. Convert natural language to shell commands.\n\n\
            Context:\n{}\n\
            User request: {}\n\n\
            Respond with ONLY the shell command, no explanations or markdown formatting.",
            context_str, nl_text
        );

        assert!(prompt.contains("terminal command translator"));
        assert!(prompt.contains("list all files"));
        assert!(prompt.contains("/home/user"));
        assert!(prompt.contains("ONLY the shell command"));
    }

    #[test]
    fn test_explain_command_request_format() {
        let client = OllamaClient::new("http://localhost:11434".to_string(), "gemma2:2b".to_string());
        let context = CommandContext::new(std::path::PathBuf::from("/home/user"));

        let context_str = client.build_context_string(&context);
        let command = "rm -rf /tmp/*";

        let prompt = format!(
            "You are a terminal command explainer. Explain what the command does in detail.\n\n\
            Context:\n{}\n\
            Command: {}\n\n\
            Provide a clear explanation including:\n\
            - What the command does\n\
            - What each flag/argument means\n\
            - Any potential risks or side effects",
            context_str, command
        );

        assert!(prompt.contains("terminal command explainer"));
        assert!(prompt.contains("rm -rf /tmp/*"));
        assert!(prompt.contains("What the command does"));
        assert!(prompt.contains("What each flag/argument means"));
        assert!(prompt.contains("potential risks"));
    }

    #[test]
    fn test_analyze_error_request_format() {
        let client = OllamaClient::new("http://localhost:11434".to_string(), "gemma2:2b".to_string());
        let mut env_vars = HashMap::new();
        env_vars.insert("PATH".to_string(), "/usr/bin".to_string());

        let context = CommandContext::new(std::path::PathBuf::from("/home/user"))
            .with_env_vars(env_vars);

        let context_str = client.build_context_string(&context);
        let command = "cargo build";
        let error = "error: could not compile `nexterm`";
        let exit_code = 101;

        let prompt = format!(
            "You are a terminal error analyzer. Analyze the error and provide helpful guidance.\n\n\
            Context:\n{}\n\
            Command: {}\n\
            Exit code: {}\n\
            Error output:\n{}\n\n\
            Provide:\n\
            1. An explanation of what went wrong\n\
            2. A suggested fix (if applicable)\n\
            3. Related documentation links (if applicable)\n\n\
            Format your response as:\n\
            EXPLANATION: <explanation>\n\
            FIX: <suggested command or action>\n\
  DOCS: <documentation links, one per line>",
            context_str, command, exit_code, error
        );

        assert!(prompt.contains("terminal error analyzer"));
        assert!(prompt.contains("cargo build"));
        assert!(prompt.contains("Exit code: 101"));
        assert!(prompt.contains("could not compile"));
        assert!(prompt.contains("EXPLANATION:"));
        assert!(prompt.contains("FIX:"));
        assert!(prompt.contains("DOCS:"));
    }

    #[test]
    fn test_context_with_environment_variables() {
        let client = OllamaClient::new("http://localhost:11434".to_string(), "gemma2:2b".to_string());
        let mut env_vars = HashMap::new();
        env_vars.insert("PATH".to_string(), "/usr/bin:/usr/local/bin".to_string());
        env_vars.insert("HOME".to_string(), "/home/user".to_string());

        let context = CommandContext::new(std::path::PathBuf::from("/home/user/project"))
            .with_env_vars(env_vars);

        let context_str = client.build_context_string(&context);

        assert!(context_str.contains("Environment variables:"));
        assert!(context_str.contains("PATH=/usr/bin:/usr/local/bin"));
        assert!(context_str.contains("HOME=/home/user"));
    }

    #[test]
    fn test_context_without_optional_fields() {
        let client = OllamaClient::new("http://localhost:11434".to_string(), "gemma2:2b".to_string());
        let context = CommandContext::new(std::path::PathBuf::from("/home/user"));

        let context_str = client.build_context_string(&context);

        // Should contain current directory
        assert!(context_str.contains("Current directory: /home/user"));

        // Should not contain git branch, recent commands, or env vars sections
        assert!(!context_str.contains("Git branch:"));
        assert!(!context_str.contains("Recent commands:"));
        assert!(!context_str.contains("Environment variables:"));
    }

    #[test]
    fn test_error_analysis_parsing() {
        // Test parsing of a well-formatted error analysis response
        let response = "EXPLANATION: The command failed because the file does not exist\n\
                       FIX: Create the file first with touch file.txt\n\
                       DOCS: https://example.com/docs";

        let mut explanation = String::new();
        let mut suggested_fix = None;
        let mut related_docs = Vec::new();

        let mut current_section = "";
        for line in response.lines() {
            if line.starts_with("EXPLANATION:") {
                current_section = "explanation";
                explanation = line.trim_start_matches("EXPLANATION:").trim().to_string();
            } else if line.starts_with("FIX:") {
                current_section = "fix";
                suggested_fix = Some(line.trim_start_matches("FIX:").trim().to_string());
            } else if line.starts_with("DOCS:") {
                current_section = "docs";
                let doc = line.trim_start_matches("DOCS:").trim();
                if !doc.is_empty() {
                    related_docs.push(doc.to_string());
                }
            }
        }

        assert_eq!(explanation, "The command failed because the file does not exist");
        assert_eq!(suggested_fix, Some("Create the file first with touch file.txt".to_string()));
        assert_eq!(related_docs.len(), 1);
        assert_eq!(related_docs[0], "https://example.com/docs");
    }

    #[test]
    fn test_danger_assessment_parsing() {
        // Test parsing of a well-formatted danger assessment response
        let response = "RISK: HIGH\n\
                       CONSEQUENCES:\n\
                       - Will delete all files in /tmp\n\
                       - Cannot be undone\n\
                       ALTERNATIVE: Use rm -i to confirm each deletion";

        let mut risk_level = RiskLevel::Safe;
        let mut consequences = Vec::new();
        let mut safer_alternative = None;

        let mut current_section = "";
        for line in response.lines() {
            if line.starts_with("RISK:") {
                let risk_str = line.trim_start_matches("RISK:").trim().to_uppercase();
                risk_level = match risk_str.as_str() {
                    "SAFE" => RiskLevel::Safe,
                    "LOW" => RiskLevel::Low,
                    "MEDIUM" => RiskLevel::Medium,
                    "HIGH" => RiskLevel::High,
                    "CRITICAL" => RiskLevel::Critical,
                    _ => RiskLevel::Safe,
                };
            } else if line.starts_with("CONSEQUENCES:") {
                current_section = "consequences";
            } else if line.starts_with("ALTERNATIVE:") {
                current_section = "alternative";
                safer_alternative = Some(line.trim_start_matches("ALTERNATIVE:").trim().to_string());
            } else if !line.trim().is_empty() {
                match current_section {
                    "consequences" => {
                        let consequence = line.trim().trim_start_matches('-').trim();
                        if !consequence.is_empty() {
                            consequences.push(consequence.to_string());
                        }
                    }
                    _ => {}
                }
            }
        }

        assert_eq!(risk_level, RiskLevel::High);
        assert_eq!(consequences.len(), 2);
        assert_eq!(consequences[0], "Will delete all files in /tmp");
        assert_eq!(consequences[1], "Cannot be undone");
        assert_eq!(safer_alternative, Some("Use rm -i to confirm each deletion".to_string()));
    }
}
