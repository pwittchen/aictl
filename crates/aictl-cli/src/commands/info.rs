use crossterm::style::{Color, Stylize};

use crate::agents;

#[allow(clippy::too_many_lines)]
pub fn print_info(
    provider: &str,
    model: &str,
    auto: bool,
    version_info: &str,
    ollama_models: &[String],
) {
    let version = crate::VERSION;
    let behavior = if auto { "auto" } else { "human-in-the-loop" };
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let current_exe = std::env::current_exe().ok();
    let binary_path = current_exe
        .as_ref()
        .map_or_else(|| "unknown".to_string(), |p| p.display().to_string());
    let binary_size = current_exe
        .as_ref()
        .and_then(|p| std::fs::metadata(p).ok())
        .map_or_else(
            || "unknown".to_string(),
            #[allow(clippy::cast_precision_loss)]
            |m| {
                let bytes = m.len();
                if bytes >= 1_048_576 {
                    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
                } else {
                    format!("{:.1} KB", bytes as f64 / 1_024.0)
                }
            },
        );

    let version_display = if version_info.is_empty() {
        version.to_string()
    } else {
        let version_color = if version_info.contains("latest") {
            Color::Green
        } else {
            Color::Yellow
        };
        format!("{version} {}", version_info.with(version_color))
    };

    println!();
    println!("  {} {version_display}", "version:  ".with(Color::DarkGrey));
    println!(
        "  {} {}",
        "build:    ".with(Color::DarkGrey),
        env!("AICTL_BUILD_DATETIME")
    );
    println!("  {} {provider}", "provider: ".with(Color::DarkGrey));
    println!("  {} {model}", "model:    ".with(Color::DarkGrey));
    // Routing reflects what the active provider is, not whether
    // `AICTL_CLIENT_HOST` happens to be set. Implicit routing was
    // intentionally removed — the proxy is opt-in via the
    // `aictl-server` provider only.
    let routing_display = if provider == "aictl-server" {
        match crate::config::client_url() {
            Some(url) => format!("aictl-server ({url})")
                .with(Color::Yellow)
                .to_string(),
            None => "aictl-server (URL not configured)"
                .with(Color::Red)
                .to_string(),
        }
    } else {
        "direct".with(Color::DarkGrey).to_string()
    };
    println!("  {} {routing_display}", "routing:  ".with(Color::DarkGrey));
    println!("  {} {behavior}", "behavior: ".with(Color::DarkGrey));
    let timeout_secs = crate::config::llm_timeout().as_secs();
    let timeout_source = crate::config::config_get("AICTL_LLM_TIMEOUT")
        .and_then(|v| v.parse::<u64>().ok())
        .is_some();
    let timeout_display = if timeout_secs >= u64::MAX / 4 {
        "disabled (0, AICTL_LLM_TIMEOUT)".to_string()
    } else if timeout_source {
        format!("{timeout_secs}s (AICTL_LLM_TIMEOUT)")
    } else {
        format!("{timeout_secs}s (default)")
    };
    println!("  {} {timeout_display}", "timeout:  ".with(Color::DarkGrey));
    let max_iter = crate::config::max_iterations();
    let max_iter_source = crate::config::config_get("AICTL_MAX_ITERATIONS")
        .and_then(|v| v.parse::<usize>().ok())
        .is_some();
    let max_iter_display = if max_iter == 0 {
        "unlimited (0, AICTL_MAX_ITERATIONS)".to_string()
    } else if max_iter_source {
        format!("{max_iter} (AICTL_MAX_ITERATIONS)")
    } else {
        format!("{max_iter} (default)")
    };
    println!(
        "  {} {max_iter_display}",
        "max iter: ".with(Color::DarkGrey)
    );
    let primary_prompt_name = crate::config::config_get("AICTL_PROMPT_FILE")
        .unwrap_or_else(|| crate::config::DEFAULT_PROMPT_FILE.to_string());
    let prompt_info = match crate::config::load_prompt_file() {
        Some((name, _)) if name == primary_prompt_name => format!("{name} (loaded)"),
        Some((name, _)) => format!("{name} (loaded as fallback for {primary_prompt_name})"),
        None => {
            let fallback_status = if crate::config::prompt_fallback_enabled() {
                "fallback enabled"
            } else {
                "fallback disabled"
            };
            format!("{primary_prompt_name} (not found, {fallback_status})")
        }
    };

    println!("  {} {os}/{arch}", "os:       ".with(Color::DarkGrey));
    println!("  {} {binary_size}", "binary:   ".with(Color::DarkGrey));
    println!("  {} {binary_path}", "path:     ".with(Color::DarkGrey));
    println!("  {} {prompt_info}", "prompt:   ".with(Color::DarkGrey));
    let agent_info = agents::loaded_agent_name()
        .map_or_else(|| "(none)".to_string(), |n| format!("{n} (loaded)"));
    println!("  {} {agent_info}", "agent:    ".with(Color::DarkGrey));

    let coding_agent_label = if crate::config::coding_agent_enabled() {
        "on".with(Color::Cyan).to_string()
    } else {
        "off".with(Color::DarkGrey).to_string()
    };
    let coding_agent_experimental = "[experimental]".with(Color::Yellow).to_string();
    println!(
        "  {} {coding_agent_label} {coding_agent_experimental}",
        "coding:   ".with(Color::DarkGrey),
    );
    // When coding-agent mode is on, expose the resolved
    // build/lint/test commands so the user can sanity-check what the
    // Review/Test phases will run.
    if crate::config::coding_agent_enabled() {
        let cwd = aictl_core::security::policy().paths.working_dir.clone();
        let build_cmd = aictl_core::coding::detect_build_cmd(&cwd)
            .unwrap_or_else(|| "(none detected)".to_string());
        let lint_cmd = aictl_core::coding::detect_linter(&cwd)
            .unwrap_or_else(|| "(none detected)".to_string());
        let test_cmd = aictl_core::coding::detect_test_cmd(&cwd)
            .unwrap_or_else(|| "(none detected)".to_string());
        println!("  {} {build_cmd}", "  build:  ".with(Color::DarkGrey));
        println!("  {} {lint_cmd}", "  lint:   ".with(Color::DarkGrey));
        println!("  {} {test_cmd}", "  test:   ".with(Color::DarkGrey));
    }

    // Phase 4 parallel tool dispatch cap. Surfaces on every run (not
    // coding-mode-only) because batched read-only dispatch applies in both
    // modes.
    let parallel_cap = crate::config::coding_parallel_tools_max();
    let parallel_label = if parallel_cap == 0 {
        "disabled".with(Color::Yellow).to_string()
    } else {
        parallel_cap.to_string()
    };
    println!("  {} {parallel_label}", "parallel: ".with(Color::DarkGrey),);

    // Collect unique cloud providers from the static catalog. Anything in
    // MODELS counts as a cloud provider; ollama / native GGUF / native MLX
    // are listed separately under "local:".
    let mut cloud_providers: Vec<&str> = Vec::new();
    for &(prov, _, _) in crate::llm::MODELS {
        if !cloud_providers.contains(&prov) {
            cloud_providers.push(prov);
        }
    }
    let cloud_count = cloud_providers.len();
    // ollama + native GGUF + native MLX, plus Apple Intelligence on the Macs
    // that have it.
    let apple_available = crate::llm::apple::is_available();
    let local_count = 3 + usize::from(apple_available);
    let apple_label = if apple_available { ", apple" } else { "" };
    let model_count = crate::llm::MODELS.len();
    println!(
        "  {} {cloud_count} ({})",
        "cloud:    ".with(Color::DarkGrey),
        cloud_providers.join(", ")
    );
    let ollama_label = if ollama_models.is_empty() {
        "ollama [not running]".to_string()
    } else {
        format!("ollama [{} model(s)]", ollama_models.len())
    };
    println!(
        "  {} {local_count} ({ollama_label}, gguf, mlx{apple_label})",
        "local:    ".with(Color::DarkGrey),
    );

    let experimental = "[experimental]".with(Color::Yellow).to_string();

    let gguf_models = crate::llm::gguf::list_models();
    let gguf_available = crate::llm::gguf::is_available();
    let gguf_feature_label = if gguf_available {
        "enabled".with(Color::Cyan).to_string()
    } else {
        "disabled (rebuild with --features gguf)"
            .with(Color::Yellow)
            .to_string()
    };
    let gguf_info = format!(
        "{} downloaded · inference {gguf_feature_label} {experimental}",
        gguf_models.len()
    );
    println!("  {} {gguf_info}", "gguf:     ".with(Color::DarkGrey));

    let mlx_models = crate::llm::mlx::list_models();
    let mlx_available = crate::llm::mlx::is_available();
    let mlx_host_ok = crate::llm::mlx::host_supports_mlx();
    let mlx_feature_label = if mlx_available {
        "enabled".with(Color::Cyan).to_string()
    } else if !mlx_host_ok {
        "disabled (requires macOS + Apple Silicon)"
            .with(Color::Yellow)
            .to_string()
    } else {
        "disabled (rebuild with --features mlx)"
            .with(Color::Yellow)
            .to_string()
    };
    let mlx_info = format!(
        "{} downloaded · inference {mlx_feature_label} {experimental}",
        mlx_models.len()
    );
    println!("  {} {mlx_info}", "mlx:      ".with(Color::DarkGrey));

    if mlx_host_ok {
        let metallib = current_exe
            .as_ref()
            .and_then(|p| p.parent())
            .map(|d| d.join("mlx.metallib"));
        let metallib_info = match metallib {
            Some(p) if p.exists() => p.display().to_string(),
            Some(p) => format!("(not found at {})", p.display()),
            None => "(unknown)".to_string(),
        };
        println!("  {} {metallib_info}", "metallib: ".with(Color::DarkGrey));
    }

    if apple_available {
        println!(
            "  {} {} · {}-token context",
            "apple:    ".with(Color::DarkGrey),
            crate::llm::apple::MODEL,
            crate::llm::apple::context_size()
        );
    }

    let total_models = model_count + ollama_models.len() + gguf_models.len() + mlx_models.len();
    println!(
        "  {} {total_models} ({model_count} cataloged, {} ollama, {} gguf, {} mlx)",
        "models:   ".with(Color::DarkGrey),
        ollama_models.len(),
        gguf_models.len(),
        mlx_models.len()
    );
    let tool_count = crate::tools::TOOL_COUNT;
    let disabled = crate::security::policy().disabled_tools.len();
    let tools_info = if crate::tools::tools_enabled() {
        if disabled > 0 {
            format!("{tool_count} ({disabled} disabled)")
        } else {
            format!("{tool_count}")
        }
    } else {
        "disabled — pure chat mode (AICTL_TOOLS_ENABLED=false)"
            .with(Color::Yellow)
            .to_string()
    };
    println!("  {} {tools_info}", "tools:    ".with(Color::DarkGrey));

    let plugins_explicitly_disabled = matches!(
        crate::config::config_get("AICTL_PLUGINS_ENABLED").as_deref(),
        Some("false" | "0")
    );
    let plugins_info = if plugins_explicitly_disabled {
        "disabled (AICTL_PLUGINS_ENABLED=false)"
            .with(Color::Yellow)
            .to_string()
    } else {
        format!("{}", crate::plugins::list().len())
    };
    println!("  {} {plugins_info}", "plugins:  ".with(Color::DarkGrey));

    let hooks = crate::hooks::list_all();
    let hooks_total = hooks.len();
    let hooks_disabled = hooks.iter().filter(|h| !h.enabled).count();
    let hooks_info = if hooks_disabled > 0 {
        format!("{hooks_total} ({hooks_disabled} disabled)")
    } else {
        format!("{hooks_total}")
    };
    println!("  {} {hooks_info}", "hooks:    ".with(Color::DarkGrey));

    let mcp_info = if crate::mcp::enabled() {
        let n_servers = crate::mcp::list().len();
        let n_tools = crate::mcp::total_tools();
        let n_failed = crate::mcp::failed_count();
        let mut s = format!("{n_servers} server(s), {n_tools} tool(s)");
        if n_failed > 0 {
            use std::fmt::Write as _;
            let _ = write!(s, ", {n_failed} failed");
        }
        s
    } else {
        "disabled (AICTL_MCP_ENABLED=false)"
            .with(Color::Yellow)
            .to_string()
    };
    println!("  {} {mcp_info}", "mcp:      ".with(Color::DarkGrey));
    println!();
}
