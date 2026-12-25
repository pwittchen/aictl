pub mod anthropic;
pub mod apple;
pub mod balance;
pub mod deepseek;
pub mod gemini;
pub mod gguf;
pub mod grok;
pub mod kimi;
pub mod mistral;
pub mod mlx;
pub mod mock;
pub mod ollama;
pub mod openai;
pub mod server_proxy;
pub mod stream;
pub mod zai;

use std::sync::Arc;

/// Look up the provider for a known model name. Performs an exact-match
/// against [`MODELS`]; returns the lowercase provider tag (`"openai"`,
/// `"anthropic"`, `"gemini"`, …) on hit. Local providers (Ollama, GGUF,
/// MLX) are not in [`MODELS`] — callers handle those separately by
/// listing locally available models.
#[must_use]
pub fn provider_for_model(model: &str) -> Option<&'static str> {
    MODELS
        .iter()
        .find(|(_, name, _)| *name == model)
        .map(|(provider, _, _)| *provider)
}

/// Callback invoked once per delta chunk during streaming inference.
///
/// Receives **incremental** deltas (never cumulative text). Each provider's
/// streaming code path calls this from inside its SSE/JSONL read loop or its
/// `spawn_blocking` per-token decode loop. Implementations MUST be cheap and
/// non-blocking — a slow callback stalls the read loop and causes TCP
/// backpressure on remote providers, or stalls the inference thread on local
/// ones.
///
/// `None` (passed by callers like `compact.rs` or the agent-prompt generator,
/// or by the agent loop when streaming is disabled) means "no streaming —
/// take the original buffered code path".
pub type TokenSink = Arc<dyn Fn(&str) + Send + Sync + 'static>;

/// Available models: (`provider_str`, `model_name`, `api_key_config_key`)
pub const MODELS: &[(&str, &str, &str)] = &[
    (
        "anthropic",
        "claude-haiku-4-5-20251001",
        "LLM_ANTHROPIC_API_KEY",
    ),
    ("anthropic", "claude-sonnet-5", "LLM_ANTHROPIC_API_KEY"),
    ("anthropic", "claude-sonnet-4-6", "LLM_ANTHROPIC_API_KEY"),
    (
        "anthropic",
        "claude-sonnet-4-5-20250929",
        "LLM_ANTHROPIC_API_KEY",
    ),
    (
        "anthropic",
        "claude-opus-4-5-20251101",
        "LLM_ANTHROPIC_API_KEY",
    ),
    ("anthropic", "claude-opus-4-6", "LLM_ANTHROPIC_API_KEY"),
    ("anthropic", "claude-opus-4-7", "LLM_ANTHROPIC_API_KEY"),
    ("anthropic", "claude-opus-4-8", "LLM_ANTHROPIC_API_KEY"),
    ("anthropic", "claude-opus-5", "LLM_ANTHROPIC_API_KEY"),
    ("anthropic", "claude-fable-5", "LLM_ANTHROPIC_API_KEY"),
    ("anthropic", "claude-fable-5-1", "LLM_ANTHROPIC_API_KEY"),
    ("anthropic", "claude-mythos-5", "LLM_ANTHROPIC_API_KEY"),
    ("openai", "gpt-4.1-nano", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-4.1-mini", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-4.1", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-4o-mini", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-4o", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5-mini", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.2", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.2-pro", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.3-codex", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.4-nano", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.4-mini", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.4", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.4-pro", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.5", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.5-pro", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.6-luna", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.6-terra", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.6-sol", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-5.6-cyber", "LLM_OPENAI_API_KEY"),
    ("openai", "gpt-6-astra", "LLM_OPENAI_API_KEY"),
    ("openai", "o4-mini", "LLM_OPENAI_API_KEY"),
    ("openai", "o3", "LLM_OPENAI_API_KEY"),
    ("openai", "o1", "LLM_OPENAI_API_KEY"),
    ("gemini", "gemini-2.5-pro", "LLM_GEMINI_API_KEY"),
    ("gemini", "gemini-2.5-flash", "LLM_GEMINI_API_KEY"),
    ("gemini", "gemini-2.5-flash-lite", "LLM_GEMINI_API_KEY"),
    ("gemini", "gemini-3.1-pro-preview", "LLM_GEMINI_API_KEY"),
    ("gemini", "gemini-3.1-flash-lite", "LLM_GEMINI_API_KEY"),
    (
        "gemini",
        "gemini-3.1-flash-lite-preview",
        "LLM_GEMINI_API_KEY",
    ),
    ("gemini", "gemini-3-flash-preview", "LLM_GEMINI_API_KEY"),
    ("gemini", "gemini-3.5-flash", "LLM_GEMINI_API_KEY"),
    ("gemini", "gemini-3.5-flash-lite", "LLM_GEMINI_API_KEY"),
    ("gemini", "gemini-3.6-flash", "LLM_GEMINI_API_KEY"),
    ("gemini", "gemini-3.7-flash", "LLM_GEMINI_API_KEY"),
    ("gemini", "gemini-3.8-flash", "LLM_GEMINI_API_KEY"),
    ("grok", "grok-3-mini", "LLM_GROK_API_KEY"),
    ("grok", "grok-4", "LLM_GROK_API_KEY"),
    ("grok", "grok-4.20-0309-reasoning", "LLM_GROK_API_KEY"),
    ("grok", "grok-4.20-0309-non-reasoning", "LLM_GROK_API_KEY"),
    ("grok", "grok-4.20-multi-agent-0309", "LLM_GROK_API_KEY"),
    ("grok", "grok-4.3", "LLM_GROK_API_KEY"),
    ("grok", "grok-4.5", "LLM_GROK_API_KEY"),
    ("grok", "grok-4.6", "LLM_GROK_API_KEY"),
    ("grok", "grok-build-0.1", "LLM_GROK_API_KEY"),
    ("mistral", "mistral-large-latest", "LLM_MISTRAL_API_KEY"),
    ("mistral", "mistral-medium-latest", "LLM_MISTRAL_API_KEY"),
    ("mistral", "mistral-small-latest", "LLM_MISTRAL_API_KEY"),
    ("mistral", "magistral-medium-2509", "LLM_MISTRAL_API_KEY"),
    ("mistral", "magistral-small-2509", "LLM_MISTRAL_API_KEY"),
    ("mistral", "devstral-medium-latest", "LLM_MISTRAL_API_KEY"),
    ("mistral", "devstral-small-latest", "LLM_MISTRAL_API_KEY"),
    ("mistral", "devstral-2512", "LLM_MISTRAL_API_KEY"),
    ("mistral", "labs-devstral-small-2512", "LLM_MISTRAL_API_KEY"),
    ("mistral", "codestral-latest", "LLM_MISTRAL_API_KEY"),
    ("mistral", "ministral-14b-latest", "LLM_MISTRAL_API_KEY"),
    ("mistral", "ministral-8b-latest", "LLM_MISTRAL_API_KEY"),
    ("mistral", "ministral-3b-latest", "LLM_MISTRAL_API_KEY"),
    ("deepseek", "deepseek-chat", "LLM_DEEPSEEK_API_KEY"),
    ("deepseek", "deepseek-reasoner", "LLM_DEEPSEEK_API_KEY"),
    ("deepseek", "deepseek-v4-flash", "LLM_DEEPSEEK_API_KEY"),
    ("deepseek", "deepseek-v4-pro", "LLM_DEEPSEEK_API_KEY"),
    (
        "deepseek",
        "deepseek-v4-flash-vision-exp",
        "LLM_DEEPSEEK_API_KEY",
    ),
    ("kimi", "kimi-k3", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2.7-code", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2.7-code-highspeed", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2.6", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2.6-thinking", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2.5", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2-0905-preview", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2-0711-preview", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2-turbo-preview", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2-thinking", "LLM_KIMI_API_KEY"),
    ("kimi", "kimi-k2-thinking-turbo", "LLM_KIMI_API_KEY"),
    ("kimi", "moonshot-v1-128k", "LLM_KIMI_API_KEY"),
    ("kimi", "moonshot-v1-32k", "LLM_KIMI_API_KEY"),
    ("kimi", "moonshot-v1-8k", "LLM_KIMI_API_KEY"),
    (
        "kimi",
        "moonshot-v1-128k-vision-preview",
        "LLM_KIMI_API_KEY",
    ),
    ("kimi", "moonshot-v1-32k-vision-preview", "LLM_KIMI_API_KEY"),
    ("kimi", "moonshot-v1-8k-vision-preview", "LLM_KIMI_API_KEY"),
    ("zai", "glm-5.3", "LLM_ZAI_API_KEY"),
    ("zai", "glm-5.3-flash", "LLM_ZAI_API_KEY"),
    ("zai", "glm-5.2", "LLM_ZAI_API_KEY"),
    ("zai", "glm-5.1", "LLM_ZAI_API_KEY"),
    ("zai", "glm-5-turbo", "LLM_ZAI_API_KEY"),
    ("zai", "glm-5", "LLM_ZAI_API_KEY"),
    ("zai", "glm-5v-turbo", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.7", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.7-flashx", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.7-flash", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.6", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.6v", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.6v-flashx", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.6v-flash", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.5", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.5-x", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.5-airx", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.5-air", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.5-flash", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4.5v", "LLM_ZAI_API_KEY"),
    ("zai", "glm-4-32b-0414-128k", "LLM_ZAI_API_KEY"),
];

/// Image-generation models the [`crate::tools::image::tool_generate_image`]
/// tool can actually call today. Used to populate the desktop Settings
/// → Image Models generation dropdown so users can't pick a model the
/// backend has no code path for.
pub const IMAGE_GEN_MODELS: &[(&str, &str)] = &[
    ("openai", "gpt-image-2"),
    ("openai", "gpt-image-1.5"),
    ("openai", "gpt-image-1"),
    ("openai", "gpt-image-1-mini"),
    ("gemini", "imagen-4.0-generate-001"),
    ("gemini", "imagen-4.0-ultra-generate-001"),
    ("gemini", "imagen-4.0-fast-generate-001"),
    ("grok", "grok-2-image"),
    ("grok", "grok-imagine-image-2.0"),
    ("grok", "grok-imagine-image"),
    ("grok", "grok-imagine-image-quality"),
];

/// Heuristic per-provider check for "does this model accept images in
/// chat messages?". Conservative — favours false negatives over false
/// positives so the analysis dropdown never offers a clearly text-only
/// model. Drives [`vision_capable_models`] and the desktop Tauri command
/// of the same name.
#[must_use]
pub fn is_vision_capable(provider: &str, model: &str) -> bool {
    match provider {
        // Every Claude entry in MODELS (the 4.x family, Fable 5, Mythos 5) is multimodal.
        "anthropic" => true,
        "openai" => {
            model.starts_with("gpt-4o")
                || model.starts_with("gpt-4.1")
                || model.starts_with("gpt-5")
                || model.starts_with("gpt-6")
                || model == "o3"
                || model == "o4-mini"
        }
        // Gemini 2.x and 3.x are all multimodal.
        "gemini" => model.starts_with("gemini-2") || model.starts_with("gemini-3"),
        // grok-3 family is text-only; grok-4 family and the grok-build coding model add vision.
        "grok" => model.starts_with("grok-4") || model.starts_with("grok-build"),
        // Moonshot's `*-vision-preview` variants plus the k2/k3 series are vision-capable per docs.
        "kimi" => {
            model.contains("vision") || model.starts_with("kimi-k2") || model.starts_with("kimi-k3")
        }
        // DeepSeek's V4 vision-experimental variant is the only multimodal
        // entry; the plain V4 and V3.2 chat/reasoner models are text-only.
        "deepseek" => model.starts_with("deepseek-v4-flash-vision"),
        // Z.ai's GLM-V vision-language line, plus GLM-5.3 Flash — the first
        // natively multimodal model in the GLM-5 family (the flagship
        // `glm-5.3` stays text-only). The plain GLM chat models are text-only.
        "zai" => {
            model.starts_with("glm-5v")
                || model.starts_with("glm-5.3-flash")
                || model.starts_with("glm-4.6v")
                || model.starts_with("glm-4.5v")
        }
        _ => false,
    }
}

/// Curated subset of [`MODELS`] that can analyze image inputs. The
/// desktop Settings → Image Models analysis dropdown lists exactly this
/// — keeping the filter in one place stops the UI and the per-turn
/// override in `run_agent_turn` from drifting.
#[must_use]
pub fn vision_capable_models() -> Vec<(&'static str, &'static str)> {
    MODELS
        .iter()
        .filter(|(p, m, _)| is_vision_capable(p, m))
        .map(|(p, m, _)| (*p, *m))
        .collect()
}

#[derive(Debug, Clone, Default)]
#[allow(clippy::struct_field_names)]
pub struct TokenUsage {
    /// Fresh (non-cached) input tokens billed at the full input price.
    /// For providers where the raw usage field (e.g. `OpenAI`'s `prompt_tokens`)
    /// *includes* cached tokens, callers must subtract the cached count before
    /// populating this field so that `cache_read` tokens are not double-billed.
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// Tokens written to the provider's prompt cache (Anthropic: 1.25× input price).
    /// Only populated by Anthropic; other providers lack an explicit
    /// cache-write accounting.
    pub cache_creation_input_tokens: u64,
    /// Tokens read from the provider's prompt cache. Billed at
    /// `cache_read_multiplier(model) × input price`.
    pub cache_read_input_tokens: u64,
}

/// Returns the cache-read price multiplier for a model, applied on top of
/// the base input price. Covers provider-specific discounts so the cost meter
/// reflects what the wallet actually pays when cached tokens are reported.
///
/// Defaults to 1.0 (no discount) for unknown models — conservative, but keeps
/// the meter from silently under-billing. Rates are approximate public list
/// prices as of early 2026 and may drift; adjust as providers change pricing.
fn cache_read_multiplier(model: &str) -> f64 {
    // Anthropic — 10% of input (ephemeral cache hit)
    if model.contains("claude")
        || model.contains("opus")
        || model.contains("sonnet")
        || model.contains("haiku")
    {
        return 0.1;
    }

    // OpenAI GPT-5 / GPT-6: 10% of input
    if model.starts_with("gpt-5") || model.starts_with("gpt-6") {
        return 0.1;
    }
    // OpenAI GPT-4.1 and o-series reasoning: 25% of input
    if model.starts_with("gpt-4.1")
        || model.starts_with("o4")
        || model.starts_with("o3")
        || model.starts_with("o1")
    {
        return 0.25;
    }
    // OpenAI GPT-4o: 50% of input
    if model.starts_with("gpt-4o") {
        return 0.5;
    }

    // Google Gemini implicit caching: 25% of input
    if model.starts_with("gemini-") {
        return 0.25;
    }

    // xAI Grok: 25% of input
    if model.starts_with("grok-") {
        return 0.25;
    }

    // DeepSeek cache hit: ~26% of input (treat as 25%)
    if model.starts_with("deepseek-") {
        return 0.25;
    }

    // Moonshot Kimi: approximate at 25%
    if model.starts_with("kimi-") || model.starts_with("moonshot-") {
        return 0.25;
    }

    // Unknown — charge cache reads at full input price
    1.0
}

/// Returns (input, output) price per million tokens for known models.
#[allow(clippy::too_many_lines)]
fn price_per_million(model: &str) -> Option<(f64, f64)> {
    // OpenAI — GPT-6 Astra (flagship; dual-tier pricing above the
    // short-context threshold — these are the short-context rates)
    if model.starts_with("gpt-6-astra") {
        return Some((10.00, 50.00));
    }

    // OpenAI — GPT-5.6 (Sol / Terra / Luna capability tiers; the bare
    // `gpt-5.6` alias routes to Sol upstream)
    if model.starts_with("gpt-5.6-sol") {
        return Some((4.00, 20.00));
    }
    if model.starts_with("gpt-5.6-terra") {
        return Some((2.00, 12.00));
    }
    if model.starts_with("gpt-5.6-luna") {
        return Some((0.20, 1.20));
    }
    // OpenAI — GPT-5.6 Cyber (cybersecurity-specialized; priced well above
    // the general 5.6 tiers)
    if model.starts_with("gpt-5.6-cyber") {
        return Some((12.50, 75.00));
    }

    // OpenAI — GPT-5.5 (current flagship; dual-tier pricing above 272K
    // context — these are the short-context rates)
    if model.starts_with("gpt-5.5-pro") {
        return Some((30.00, 180.00));
    }
    if model.starts_with("gpt-5.5") {
        return Some((5.00, 30.00));
    }

    // OpenAI — GPT-5.4 (dual-tier pricing above 272K context — these
    // are the short-context rates)
    if model.starts_with("gpt-5.4-nano") {
        return Some((0.20, 1.25));
    }
    if model.starts_with("gpt-5.4-mini") {
        return Some((0.75, 4.50));
    }
    if model.starts_with("gpt-5.4-pro") {
        return Some((60.00, 270.00));
    }
    if model.starts_with("gpt-5.4") {
        return Some((2.50, 15.00));
    }

    // OpenAI — GPT-5.2
    if model.starts_with("gpt-5.2-pro") {
        return Some((30.00, 180.00));
    }
    if model.starts_with("gpt-5.2") {
        return Some((1.75, 14.00));
    }

    // OpenAI — GPT-5.3 Codex (coding-specialized; shares the 5.2 price tier)
    if model.starts_with("gpt-5.3-codex") {
        return Some((1.75, 14.00));
    }

    // OpenAI — GPT-5
    if model.starts_with("gpt-5-mini") {
        return Some((0.25, 2.00));
    }
    if model.starts_with("gpt-5") {
        return Some((1.25, 10.00));
    }

    // OpenAI — GPT-4.1
    if model.starts_with("gpt-4.1-nano") {
        return Some((0.10, 0.40));
    }
    if model.starts_with("gpt-4.1-mini") {
        return Some((0.40, 1.60));
    }
    if model.starts_with("gpt-4.1") {
        return Some((2.00, 8.00));
    }

    // OpenAI — GPT-4o
    if model.starts_with("gpt-4o-mini") {
        return Some((0.15, 0.60));
    }
    if model.starts_with("gpt-4o") {
        return Some((2.50, 10.00));
    }

    // OpenAI — o-series reasoning models
    if model.starts_with("o4-mini") {
        return Some((1.10, 4.40));
    }
    if model.starts_with("o3") {
        return Some((2.00, 8.00));
    }
    if model.starts_with("o1") {
        return Some((15.00, 60.00));
    }

    // Anthropic — Fable 5 (flagship above the Opus tier); Mythos 5 shares its
    // specs and pricing but is limited-availability under Project Glasswing.
    if model.starts_with("claude-fable-5") || model.starts_with("claude-mythos") {
        return Some((10.00, 50.00));
    }

    // Anthropic — Opus 5 (same $5/$25 tier as opus 4.5+)
    if model.contains("opus-5") {
        return Some((5.00, 25.00));
    }

    // Anthropic — opus 4.5+ ($5/$25), older opus 4/4.1 ($15/$75)
    if model.contains("opus-4-5")
        || model.contains("opus-4-6")
        || model.contains("opus-4-7")
        || model.contains("opus-4-8")
    {
        return Some((5.00, 25.00));
    }
    if model.contains("opus-4") {
        return Some((15.00, 75.00));
    }

    // Anthropic — Sonnet 5 sits a tier below the 4.x sonnets; match it
    // ahead of the general `sonnet` branch.
    if model.contains("sonnet-5") {
        return Some((2.00, 10.00));
    }
    // Anthropic — remaining (4.x) sonnet versions
    if model.contains("sonnet") {
        return Some((3.00, 15.00));
    }

    // Anthropic — haiku 4.5+
    if model.contains("haiku-4") {
        return Some((1.00, 5.00));
    }
    // Anthropic — haiku 3 (legacy)
    if model.contains("haiku") {
        return Some((0.25, 1.25));
    }

    // Google Gemini — 3.8 Flash (current stable Flash tier; list rate —
    // a promotional 50% discount runs through Dec 31, 2026)
    if model.starts_with("gemini-3.8-flash") {
        return Some((1.50, 7.50));
    }
    // Google Gemini — 3.7 Flash (list rate —
    // a promotional 50% discount runs through Dec 31, 2026)
    if model.starts_with("gemini-3.7-flash") {
        return Some((1.50, 7.50));
    }
    // Google Gemini — 3.6 Flash
    if model.starts_with("gemini-3.6-flash") {
        return Some((1.50, 7.50));
    }
    // Google Gemini — 3.5 Flash (frontier-class agentic/coding Flash tier);
    // the Lite variant must match before the general 3.5 Flash prefix
    if model.starts_with("gemini-3.5-flash-lite") {
        return Some((0.30, 2.50));
    }
    if model.starts_with("gemini-3.5-flash") {
        return Some((1.50, 9.00));
    }
    // Google Gemini — 3.1 (dual-tier pricing above 200K context;
    // these are the short-context rates)
    if model.starts_with("gemini-3.1-flash-lite") {
        return Some((0.25, 1.50));
    }
    if model.starts_with("gemini-3.1-pro") {
        return Some((2.00, 12.00));
    }
    // Google Gemini — 3 Flash (frontier-class at reduced cost)
    if model.starts_with("gemini-3-flash") {
        return Some((0.50, 3.00));
    }
    // Google Gemini — 2.5
    if model.starts_with("gemini-2.5-pro") {
        return Some((1.25, 10.00));
    }
    if model.starts_with("gemini-2.5-flash-lite") {
        return Some((0.10, 0.40));
    }
    if model.starts_with("gemini-2.5-flash") {
        return Some((0.30, 2.50));
    }

    // xAI Grok — 4 family
    if model.starts_with("grok-4.20") {
        return Some((1.25, 2.50));
    }
    if model.starts_with("grok-4.3") {
        return Some((1.25, 2.50));
    }
    // Grok 4.6 / 4.5 (dual-tier above 200K context — short-context rates)
    if model.starts_with("grok-4.6") {
        return Some((2.00, 6.00));
    }
    if model.starts_with("grok-4.5") {
        return Some((2.00, 6.00));
    }
    if model.starts_with("grok-4") {
        return Some((3.00, 15.00));
    }
    // xAI Grok — build (agentic coding model)
    if model.starts_with("grok-build") {
        return Some((1.00, 2.00));
    }
    // xAI Grok — 3 mini
    if model.starts_with("grok-3-mini") {
        return Some((0.30, 0.50));
    }

    // Mistral
    if model.starts_with("mistral-large") {
        return Some((0.50, 1.50));
    }
    if model.starts_with("mistral-medium") {
        return Some((1.50, 7.50));
    }
    if model.starts_with("mistral-small") {
        return Some((0.15, 0.60));
    }
    if model.starts_with("magistral-medium") {
        return Some((2.00, 5.00));
    }
    if model.starts_with("magistral-small") {
        return Some((0.50, 1.50));
    }
    if model.starts_with("labs-devstral-small") {
        return Some((0.10, 0.30));
    }
    if model.starts_with("devstral-small") {
        return Some((0.10, 0.30));
    }
    if model.starts_with("devstral") {
        return Some((0.40, 2.00));
    }
    if model.starts_with("codestral") {
        return Some((0.30, 0.90));
    }
    // Mistral — Ministral 3 series
    if model.starts_with("ministral-14b") {
        return Some((0.20, 0.20));
    }
    if model.starts_with("ministral-8b") {
        return Some((0.15, 0.15));
    }
    if model.starts_with("ministral-3b") {
        return Some((0.10, 0.10));
    }

    // DeepSeek — V4 (peak rates; off-peak, 01:00–04:00 and 06:00–10:00 UTC
    // Mon–Fri excepted, bills at half these figures)
    if model.starts_with("deepseek-v4-pro") {
        return Some((1.32, 3.96));
    }
    if model.starts_with("deepseek-v4-flash") {
        return Some((0.44, 1.32));
    }
    // DeepSeek — V3.2 (chat & reasoner share pricing)
    if model.starts_with("deepseek-reasoner") || model.starts_with("deepseek-chat") {
        return Some((0.28, 0.42));
    }

    // Kimi K3 (always-on reasoning flagship; flat pricing across the 1M window)
    if model.starts_with("kimi-k3") {
        return Some((3.00, 15.00));
    }
    // Kimi K2.7 high-speed coding variant — match BEFORE the general kimi-k2.7 branch
    if model.starts_with("kimi-k2.7-code-highspeed") {
        return Some((1.90, 8.00));
    }
    // Kimi K2.7 (agentic coding) — match BEFORE the general kimi-k2 branch
    if model.starts_with("kimi-k2.7") {
        return Some((0.95, 4.00));
    }
    // Kimi K2.6
    if model.starts_with("kimi-k2.6") {
        return Some((0.95, 4.00));
    }
    // Kimi K2.5
    if model.starts_with("kimi-k2.5") {
        return Some((0.60, 3.00));
    }
    // Kimi K2 turbo variants — match BEFORE the general kimi-k2 branch
    if model.starts_with("kimi-k2-turbo") || model.starts_with("kimi-k2-thinking-turbo") {
        return Some((1.15, 8.00));
    }
    // Kimi K2 standard variants
    if model.starts_with("kimi-k2") {
        return Some((0.60, 2.50));
    }
    // Moonshot V1 — tiered by context window
    if model.starts_with("moonshot-v1-128k") {
        return Some((2.00, 5.00));
    }
    if model.starts_with("moonshot-v1-32k") {
        return Some((1.00, 3.00));
    }
    if model.starts_with("moonshot-v1-8k") {
        return Some((0.20, 2.00));
    }

    // Z.ai — order matters: more specific prefixes first. The GLM-V vision
    // line matches ahead of the text tiers because `glm-4.6v` would otherwise
    // be swallowed by the `glm-4.6` prefix.
    if model.starts_with("glm-5v-turbo") {
        return Some((1.20, 4.00));
    }
    if model.starts_with("glm-4.6v-flashx") {
        return Some((0.04, 0.40));
    }
    if model.starts_with("glm-4.6v-flash") {
        return Some((0.00, 0.00));
    }
    if model.starts_with("glm-4.6v") {
        return Some((0.30, 0.90));
    }
    if model.starts_with("glm-4.5v") {
        return Some((0.60, 1.80));
    }
    // GLM-5.3 Flash (natively multimodal) must match ahead of the flagship
    // `glm-5.3` prefix; its rate is the list price, currently halved by a
    // promotion running to Sep 9, 2026.
    if model.starts_with("glm-5.3-flash") {
        return Some((0.15, 0.50));
    }
    if model.starts_with("glm-5.3") {
        return Some((1.40, 4.40));
    }
    if model.starts_with("glm-5.2") {
        return Some((1.40, 4.40));
    }
    if model.starts_with("glm-5.1") {
        return Some((1.40, 4.40));
    }
    if model.starts_with("glm-5-turbo") {
        return Some((1.20, 4.00));
    }
    if model.starts_with("glm-5") {
        return Some((1.00, 3.20));
    }
    if model.starts_with("glm-4.7-flashx") {
        return Some((0.07, 0.40));
    }
    if model.starts_with("glm-4.7-flash") {
        return Some((0.00, 0.00));
    }
    if model.starts_with("glm-4.7") {
        return Some((0.60, 2.20));
    }
    if model.starts_with("glm-4.6") {
        return Some((0.60, 2.20));
    }
    if model.starts_with("glm-4.5-airx") {
        return Some((1.10, 4.50));
    }
    if model.starts_with("glm-4.5-air") {
        return Some((0.20, 1.10));
    }
    if model.starts_with("glm-4.5-x") {
        return Some((2.20, 8.90));
    }
    if model.starts_with("glm-4.5-flash") {
        return Some((0.00, 0.00));
    }
    if model.starts_with("glm-4.5") {
        return Some((0.60, 2.20));
    }
    if model.starts_with("glm-4-32b") {
        return Some((0.10, 0.10));
    }

    None
}

/// Returns the context window size (max input tokens) for known models.
pub fn context_limit(model: &str) -> u64 {
    if model == apple::MODEL {
        return apple::context_size();
    }
    if model.starts_with("gpt-4.1") {
        return 200_000;
    }
    if model.starts_with("gpt-6") {
        return 1_050_000;
    }
    if model.starts_with("gpt-5.5") || model.starts_with("gpt-5.4") {
        return 1_000_000;
    }
    if model.starts_with("gpt-4o") || model.starts_with("gpt-5") {
        return 128_000;
    }
    if model.starts_with("o4-mini") || model.starts_with("o3") || model.starts_with("o1") {
        return 200_000;
    }
    if model.contains("claude-") || model.contains("claude") {
        return 200_000;
    }
    if model.starts_with("gemini-3.5-flash")
        || model.starts_with("gemini-3.1-pro")
        || model.starts_with("gemini-3.1-flash-lite")
        || model.starts_with("gemini-3-flash")
    {
        return 1_000_000;
    }
    if model.starts_with("gemini-") {
        return 200_000;
    }
    if model.starts_with("grok-4.20") {
        return 2_000_000;
    }
    if model.starts_with("grok-4.3") {
        return 1_000_000;
    }
    if model.starts_with("grok-4") {
        return 256_000;
    }
    if model.starts_with("grok-build") {
        return 256_000;
    }
    if model.starts_with("grok-") {
        return 131_072;
    }
    if model.starts_with("mistral-") || model.starts_with("codestral") {
        return 128_000;
    }
    if model.starts_with("deepseek-v4") {
        return 1_000_000;
    }
    if model.starts_with("deepseek-") {
        return 128_000;
    }
    if model == "kimi-k2-0711-preview" {
        return 128_000;
    }
    if model.starts_with("kimi-") {
        return 256_000;
    }
    if model == "moonshot-v1-8k" || model == "moonshot-v1-8k-vision-preview" {
        return 8_000;
    }
    if model == "moonshot-v1-32k" || model == "moonshot-v1-32k-vision-preview" {
        return 32_000;
    }
    if model.starts_with("moonshot-v1-128k") {
        return 128_000;
    }
    if model.starts_with("glm-") {
        return 203_000;
    }
    128_000
}

impl TokenUsage {
    /// Estimate cost in USD. Returns None if the model is unknown.
    #[allow(clippy::cast_precision_loss)]
    pub fn estimate_cost(&self, model: &str) -> Option<f64> {
        let (input_ppm, output_ppm) = price_per_million(model)?;
        let read_mult = cache_read_multiplier(model);
        let base_input = self.input_tokens as f64 * input_ppm;
        let cache_write = self.cache_creation_input_tokens as f64 * input_ppm * 1.25;
        let cache_read = self.cache_read_input_tokens as f64 * input_ppm * read_mult;
        let output = self.output_tokens as f64 * output_ppm;
        let cost = (base_input + cache_write + cache_read + output) / 1_000_000.0;
        Some(cost)
    }
}

/// Compute a percentage (0–100) from a part/total pair.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn pct(part: u64, total: u64) -> u8 {
    if total == 0 {
        return 0;
    }
    (part as f64 / total as f64 * 100.0).min(100.0) as u8
}

/// Compute a percentage (0–100) from usize values.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn pct_usize(part: usize, total: usize) -> u8 {
    if total == 0 {
        return 0;
    }
    (part as f64 / total as f64 * 100.0).min(100.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- price_per_million ---

    #[test]
    fn price_gpt4_1() {
        let (i, o) = price_per_million("gpt-4.1").unwrap();
        assert_eq!(i, 2.00);
        assert_eq!(o, 8.00);
    }

    #[test]
    fn price_gpt4_1_mini() {
        let (i, o) = price_per_million("gpt-4.1-mini").unwrap();
        assert_eq!(i, 0.40);
        assert_eq!(o, 1.60);
    }

    #[test]
    fn price_gpt4_1_nano() {
        let (i, o) = price_per_million("gpt-4.1-nano").unwrap();
        assert_eq!(i, 0.10);
        assert_eq!(o, 0.40);
    }

    #[test]
    fn price_gpt4o() {
        let (i, o) = price_per_million("gpt-4o").unwrap();
        assert_eq!(i, 2.50);
        assert_eq!(o, 10.00);
    }

    #[test]
    fn price_gpt4o_mini() {
        let (i, o) = price_per_million("gpt-4o-mini").unwrap();
        assert_eq!(i, 0.15);
        assert_eq!(o, 0.60);
    }

    #[test]
    fn price_o4_mini() {
        let (i, o) = price_per_million("o4-mini").unwrap();
        assert_eq!(i, 1.10);
        assert_eq!(o, 4.40);
    }

    #[test]
    fn price_claude_sonnet() {
        let (i, o) = price_per_million("claude-sonnet-4-6").unwrap();
        assert_eq!(i, 3.00);
        assert_eq!(o, 15.00);
    }

    #[test]
    fn price_claude_opus_4_6() {
        let (i, o) = price_per_million("claude-opus-4-6").unwrap();
        assert_eq!(i, 5.00);
        assert_eq!(o, 25.00);
    }

    #[test]
    fn price_claude_opus_4_7() {
        let (i, o) = price_per_million("claude-opus-4-7").unwrap();
        assert_eq!(i, 5.00);
        assert_eq!(o, 25.00);
    }

    #[test]
    fn price_claude_haiku_4() {
        let (i, o) = price_per_million("claude-haiku-4-5-20251001").unwrap();
        assert_eq!(i, 1.00);
        assert_eq!(o, 5.00);
    }

    #[test]
    fn price_gpt5_2() {
        let (i, o) = price_per_million("gpt-5.2").unwrap();
        assert_eq!(i, 1.75);
        assert_eq!(o, 14.00);
    }

    #[test]
    fn price_gpt5_4_family() {
        let (i, o) = price_per_million("gpt-5.4").unwrap();
        assert_eq!(i, 2.50);
        assert_eq!(o, 15.00);
        let (i, o) = price_per_million("gpt-5.4-mini").unwrap();
        assert_eq!(i, 0.75);
        assert_eq!(o, 4.50);
        let (i, o) = price_per_million("gpt-5.4-nano").unwrap();
        assert_eq!(i, 0.20);
        assert_eq!(o, 1.25);
    }

    #[test]
    fn price_gemini_3_1_pro() {
        let (i, o) = price_per_million("gemini-3.1-pro-preview").unwrap();
        assert_eq!(i, 2.00);
        assert_eq!(o, 12.00);
    }

    #[test]
    fn price_grok_4() {
        let (i, o) = price_per_million("grok-4").unwrap();
        assert_eq!(i, 3.00);
        assert_eq!(o, 15.00);
    }

    #[test]
    fn price_grok_4_20() {
        let (i, o) = price_per_million("grok-4.20-0309-reasoning").unwrap();
        assert_eq!(i, 1.25);
        assert_eq!(o, 2.50);
        let (i, o) = price_per_million("grok-4.20-0309-non-reasoning").unwrap();
        assert_eq!(i, 1.25);
        assert_eq!(o, 2.50);
        let (i, o) = price_per_million("grok-4.20-multi-agent-0309").unwrap();
        assert_eq!(i, 1.25);
        assert_eq!(o, 2.50);
    }

    #[test]
    fn price_gemini_3_flash() {
        let (i, o) = price_per_million("gemini-3-flash-preview").unwrap();
        assert_eq!(i, 0.50);
        assert_eq!(o, 3.00);
    }

    #[test]
    fn price_kimi_k2_6() {
        let (i, o) = price_per_million("kimi-k2.6").unwrap();
        assert_eq!(i, 0.95);
        assert_eq!(o, 4.00);
        let (i, o) = price_per_million("kimi-k2.6-thinking").unwrap();
        assert_eq!(i, 0.95);
        assert_eq!(o, 4.00);
        let (i, o) = price_per_million("kimi-k2.5").unwrap();
        assert_eq!(i, 0.60);
        assert_eq!(o, 3.00);
    }

    #[test]
    fn price_glm_5_1_and_turbo() {
        let (i, o) = price_per_million("glm-5.1").unwrap();
        assert_eq!(i, 1.40);
        assert_eq!(o, 4.40);
        let (i, o) = price_per_million("glm-5-turbo").unwrap();
        assert_eq!(i, 1.20);
        assert_eq!(o, 4.00);
        // existing glm-5 bucket must still match plain "glm-5"
        let (i, o) = price_per_million("glm-5").unwrap();
        assert_eq!(i, 1.00);
        assert_eq!(o, 3.20);
    }

    #[test]
    fn price_unknown_model() {
        assert!(price_per_million("unknown-model-xyz").is_none());
    }

    // --- estimate_cost ---

    #[test]
    fn estimate_cost_known_model() {
        let usage = TokenUsage {
            input_tokens: 1_000_000,
            output_tokens: 1_000_000,
            ..TokenUsage::default()
        };
        let cost = usage.estimate_cost("gpt-4.1").unwrap();
        // 1M * 2.00 / 1M + 1M * 8.00 / 1M = 10.00
        assert!((cost - 10.00).abs() < 1e-9);
    }

    #[test]
    fn estimate_cost_zero_tokens() {
        let usage = TokenUsage {
            input_tokens: 0,
            output_tokens: 0,
            ..TokenUsage::default()
        };
        let cost = usage.estimate_cost("gpt-4.1").unwrap();
        assert!((cost - 0.0).abs() < 1e-9);
    }

    #[test]
    fn estimate_cost_unknown_model() {
        let usage = TokenUsage {
            input_tokens: 100,
            output_tokens: 100,
            ..TokenUsage::default()
        };
        assert!(usage.estimate_cost("unknown-model").is_none());
    }

    #[test]
    fn estimate_cost_with_cache() {
        // Sonnet: $3/M input, $15/M output
        // Cache write: 1.25× input = $3.75/M
        // Cache read: 0.1× input = $0.30/M
        let usage = TokenUsage {
            input_tokens: 1_000_000,
            output_tokens: 1_000_000,
            cache_creation_input_tokens: 1_000_000,
            cache_read_input_tokens: 1_000_000,
        };
        let cost = usage.estimate_cost("claude-sonnet-4-6").unwrap();
        // 1M * 3.00 + 1M * 3.00 * 1.25 + 1M * 3.00 * 0.1 + 1M * 15.00 = 3 + 3.75 + 0.3 + 15 = 22.05
        assert!((cost - 22.05).abs() < 1e-9);
    }

    #[test]
    fn estimate_cost_openai_cache_read() {
        // gpt-4.1-mini: $0.40/M input, $1.60/M output, cache read = 25%
        let usage = TokenUsage {
            input_tokens: 1_000_000,
            output_tokens: 1_000_000,
            cache_read_input_tokens: 1_000_000,
            ..TokenUsage::default()
        };
        let cost = usage.estimate_cost("gpt-4.1-mini").unwrap();
        // 1M * 0.40 + 1M * 0.40 * 0.25 + 1M * 1.60 = 0.40 + 0.10 + 1.60 = 2.10
        assert!((cost - 2.10).abs() < 1e-9);
    }

    #[test]
    fn estimate_cost_deepseek_cache_read() {
        // deepseek-chat: $0.28/M input, $0.42/M output, cache read = 25%
        let usage = TokenUsage {
            input_tokens: 1_000_000,
            output_tokens: 1_000_000,
            cache_read_input_tokens: 1_000_000,
            ..TokenUsage::default()
        };
        let cost = usage.estimate_cost("deepseek-chat").unwrap();
        // 1M * 0.28 + 1M * 0.28 * 0.25 + 1M * 0.42 = 0.28 + 0.07 + 0.42 = 0.77
        assert!((cost - 0.77).abs() < 1e-9);
    }

    #[test]
    fn estimate_cost_gemini_cache_read() {
        // gemini-2.5-flash: $0.30/M input, $2.50/M output, cache read = 25%
        let usage = TokenUsage {
            input_tokens: 1_000_000,
            output_tokens: 1_000_000,
            cache_read_input_tokens: 1_000_000,
            ..TokenUsage::default()
        };
        let cost = usage.estimate_cost("gemini-2.5-flash").unwrap();
        // 1M * 0.30 + 1M * 0.30 * 0.25 + 1M * 2.50 = 0.30 + 0.075 + 2.50 = 2.875
        assert!((cost - 2.875).abs() < 1e-9);
    }

    #[test]
    fn cache_read_multiplier_anthropic() {
        assert!((cache_read_multiplier("claude-sonnet-4-6") - 0.1).abs() < 1e-9);
        assert!((cache_read_multiplier("claude-opus-4-6") - 0.1).abs() < 1e-9);
        assert!((cache_read_multiplier("claude-haiku-4-5-20251001") - 0.1).abs() < 1e-9);
    }

    #[test]
    fn cache_read_multiplier_openai_family() {
        assert!((cache_read_multiplier("gpt-5") - 0.1).abs() < 1e-9);
        assert!((cache_read_multiplier("gpt-4.1") - 0.25).abs() < 1e-9);
        assert!((cache_read_multiplier("gpt-4.1-mini") - 0.25).abs() < 1e-9);
        assert!((cache_read_multiplier("o4-mini") - 0.25).abs() < 1e-9);
        assert!((cache_read_multiplier("gpt-4o") - 0.5).abs() < 1e-9);
        assert!((cache_read_multiplier("gpt-4o-mini") - 0.5).abs() < 1e-9);
    }

    #[test]
    fn cache_read_multiplier_other_providers() {
        assert!((cache_read_multiplier("gemini-2.5-flash") - 0.25).abs() < 1e-9);
        assert!((cache_read_multiplier("grok-3-mini") - 0.25).abs() < 1e-9);
        assert!((cache_read_multiplier("deepseek-chat") - 0.25).abs() < 1e-9);
        assert!((cache_read_multiplier("kimi-k2-0905-preview") - 0.25).abs() < 1e-9);
    }

    #[test]
    fn cache_read_multiplier_unknown_is_full_price() {
        assert!((cache_read_multiplier("unknown-model") - 1.0).abs() < 1e-9);
    }

    // --- context_limit ---

    #[test]
    fn context_limit_gpt4_1() {
        assert_eq!(context_limit("gpt-4.1"), 200_000);
        assert_eq!(context_limit("gpt-4.1-mini"), 200_000);
    }

    #[test]
    fn context_limit_gpt4o() {
        assert_eq!(context_limit("gpt-4o"), 128_000);
        assert_eq!(context_limit("gpt-4o-mini"), 128_000);
    }

    #[test]
    fn context_limit_o4_mini() {
        assert_eq!(context_limit("o4-mini"), 200_000);
    }

    #[test]
    fn context_limit_claude() {
        assert_eq!(context_limit("claude-sonnet-4-6"), 200_000);
        assert_eq!(context_limit("claude-opus-4-6"), 200_000);
    }

    #[test]
    fn context_limit_gpt5_4_is_1m() {
        assert_eq!(context_limit("gpt-5.4"), 1_000_000);
        assert_eq!(context_limit("gpt-5.4-mini"), 1_000_000);
        // gpt-5 stays at 128K
        assert_eq!(context_limit("gpt-5"), 128_000);
    }

    #[test]
    fn context_limit_gemini_3_1_pro_is_1m() {
        assert_eq!(context_limit("gemini-3.1-pro-preview"), 1_000_000);
        assert_eq!(context_limit("gemini-3.1-flash-lite"), 1_000_000);
        // older gemini stays at 200K
        assert_eq!(context_limit("gemini-2.5-pro"), 200_000);
    }

    #[test]
    fn context_limit_grok_4() {
        assert_eq!(context_limit("grok-4"), 256_000);
        assert_eq!(context_limit("grok-4.20-0309-reasoning"), 2_000_000);
        assert_eq!(context_limit("grok-3-mini"), 131_072);
    }

    #[test]
    fn context_limit_gemini_3_flash_is_1m() {
        assert_eq!(context_limit("gemini-3-flash-preview"), 1_000_000);
    }

    #[test]
    fn context_limit_unknown_defaults() {
        assert_eq!(context_limit("unknown-model"), 128_000);
    }
}
