# Providers

aictl supports twelve LLM providers — eight remote APIs plus Ollama, native GGUF inference via llama.cpp, native MLX inference on Apple Silicon, and the on-device Apple Intelligence model on Macs that have it. Each remote provider needs its own API key in `~/.aictl/config` (see [CONFIG.md](CONFIG.md)).

Per-token pricing tables for each provider follow. For realistic chat and coding-agent workday cost estimates across the whole catalog, see [LLM_PRICING.md](LLM_PRICING.md).

## OpenAI

Requires `LLM_OPENAI_API_KEY`. Supported models with cost estimates (input/output per 1M tokens):

| Model | Input | Output |
|-------|-------|--------|
| `gpt-4.1-nano` | $0.10 | $0.40 |
| `gpt-4.1-mini` | $0.40 | $1.60 |
| `gpt-4.1` | $2.00 | $8.00 |
| `gpt-4o-mini` | $0.15 | $0.60 |
| `gpt-4o` | $2.50 | $10.00 |
| `gpt-5-mini` | $0.25 | $2.00 |
| `gpt-5` | $1.25 | $10.00 |
| `gpt-5.2` | $1.75 | $14.00 |
| `gpt-5.2-pro` | $30.00 | $180.00 |
| `gpt-5.3-codex` | $1.75 | $14.00 |
| `gpt-5.4-nano` | $0.20 | $1.25 |
| `gpt-5.4-mini` | $0.75 | $4.50 |
| `gpt-5.4` | $2.50 | $15.00 |
| `gpt-5.4-pro` | $60.00 | $270.00 |
| `gpt-5.5` | $5.00 | $30.00 |
| `gpt-5.5-pro` | $30.00 | $180.00 |
| `gpt-5.6-luna` | $0.20 | $1.20 |
| `gpt-5.6-terra` | $2.00 | $12.00 |
| `gpt-5.6-sol` | $4.00 | $20.00 |
| `gpt-5.6-cyber` | $12.50 | $75.00 |
| `gpt-6-astra` | $10.00 | $50.00 |
| `o4-mini` | $1.10 | $4.40 |
| `o3` | $2.00 | $8.00 |
| `o1` | $15.00 | $60.00 |

GPT-5.2, GPT-5.4, GPT-5.5, and GPT-6 Astra use dual-tier pricing that doubles above the long-context threshold (272K on the 5.x tiers); the table shows the short-context rates. The cost meter in aictl always reports the short-context price. GPT-5.6 (GA July 9, 2026) replaces the mini/nano suffixes with durable capability tiers — Luna (cost-efficient), Terra (balanced), and Sol (flagship); the bare `gpt-5.6` alias routes to Sol upstream, so aictl lists the three tiers explicitly. `gpt-5.6-cyber` is the cybersecurity-specialized sibling of that family and sits in its own, much higher price tier; the `gpt-daybreak-red-latest` / `gpt-daybreak-blue-latest` aliases point at `gpt-5.6-cyber` and `gpt-5.6-sol` respectively and are not listed separately. `gpt-6-astra` is the current flagship — a 1.05M-token context window with text and image input.

## Anthropic

Requires `LLM_ANTHROPIC_API_KEY`. Supported models with cost estimates (input/output per 1M tokens):

| Model | Input | Output |
|-------|-------|--------|
| `claude-haiku-*` (3.x) | $0.25 | $1.25 |
| `claude-haiku-4-*` | $1.00 | $5.00 |
| `claude-sonnet-5` | $2.00 | $10.00 |
| `claude-sonnet-4-*` | $3.00 | $15.00 |
| `claude-opus-5` | $5.00 | $25.00 |
| `claude-opus-4-5-*` / `claude-opus-4-6-*` / `claude-opus-4-7-*` / `claude-opus-4-8-*` | $5.00 | $25.00 |
| `claude-fable-5` | $10.00 | $50.00 |
| `claude-fable-5-1` | $10.00 | $50.00 |
| `claude-mythos-5` | $10.00 | $50.00 |
| `claude-opus-4-*` (older) | $15.00 | $75.00 |

`claude-sonnet-5` (GA June 9, 2026) sits a tier below the Sonnet 4.x snapshots at $2/$10 — what launched as introductory pricing is now its standing rate. `claude-opus-5` shares the $5/$25 tier with the Opus 4.5–4.8 snapshots. `claude-mythos-5` shares Fable 5's specs and pricing but is offered in limited availability to approved Project Glasswing customers — without that access the API returns a model-not-found error.

## Google Gemini

Requires `LLM_GEMINI_API_KEY`. Supported models with cost estimates (input/output per 1M tokens):

| Model | Input | Output |
|-------|-------|--------|
| `gemini-3.8-flash` | $1.50 | $7.50 |
| `gemini-3.7-flash` | $1.50 | $7.50 |
| `gemini-3.6-flash` | $1.50 | $7.50 |
| `gemini-3.5-flash` | $1.50 | $9.00 |
| `gemini-3.5-flash-lite` | $0.30 | $2.50 |
| `gemini-3.1-pro-preview` | $2.00 | $12.00 |
| `gemini-3-flash-preview` | $0.50 | $3.00 |
| `gemini-3.1-flash-lite` | $0.25 | $1.50 |
| `gemini-3.1-flash-lite-preview` | $0.25 | $1.50 |
| `gemini-2.5-pro` | $1.25 | $10.00 |
| `gemini-2.5-flash` | $0.30 | $2.50 |
| `gemini-2.5-flash-lite` | $0.10 | $0.40 |

Gemini 3.1 Pro uses dual-tier pricing that doubles above a 200K context threshold; the table shows the short-context rates. `gemini-2.0-flash` has been removed from the model list because Google is shutting it down on June 1, 2026.

## xAI Grok

Requires `LLM_GROK_API_KEY`. Supported models with cost estimates (input/output per 1M tokens):

| Model | Input | Output |
|-------|-------|--------|
| `grok-4.6` | $2.00 | $6.00 |
| `grok-4.5` | $2.00 | $6.00 |
| `grok-4.3` | $1.25 | $2.50 |
| `grok-4.20-0309-reasoning` / `grok-4.20-0309-non-reasoning` / `grok-4.20-multi-agent-0309` | $1.25 | $2.50 |
| `grok-4` | $3.00 | $15.00 |
| `grok-build-0.1` | $1.00 | $2.00 |
| `grok-3-mini` | $0.30 | $0.50 |

Grok 4.20 ships with a 2M-token context window, the largest available across frontier models. Grok 4.3 (released April 30, 2026) is the new flagship at a 1M-token context window — pricing doubles above the 200K input threshold. Grok 4.5 adds a 500K-token context window with text+image input, also dual-tier above the 200K input threshold. `grok-build-0.1` (released May 20, 2026) is an agentic-coding model with a 256K-token context window and text+image input, served through the same OpenAI-compatible Chat Completions endpoint.

## Mistral

Requires `LLM_MISTRAL_API_KEY`. Supported models with cost estimates (input/output per 1M tokens):

| Model | Input | Output |
|-------|-------|--------|
| `mistral-large-latest` | $0.50 | $1.50 |
| `mistral-medium-latest` | $1.50 | $7.50 |
| `mistral-small-latest` | $0.15 | $0.60 |
| `magistral-medium-2509` | $2.00 | $5.00 |
| `magistral-small-2509` | $0.50 | $1.50 |
| `devstral-medium-latest` | $0.40 | $2.00 |
| `devstral-small-latest` | $0.10 | $0.30 |
| `devstral-2512` | $0.40 | $2.00 |
| `labs-devstral-small-2512` | $0.10 | $0.30 |
| `codestral-latest` | $0.30 | $0.90 |
| `ministral-14b-latest` | $0.20 | $0.20 |
| `ministral-8b-latest` | $0.15 | $0.15 |
| `ministral-3b-latest` | $0.10 | $0.10 |

The Ministral 3 series (3B / 8B / 14B, released December 2025) are compact edge-class models priced with identical input and output rates. `devstral-medium-latest` / `devstral-small-latest` are the current Devstral 2 API names; the older `devstral-2512` and `labs-devstral-small-2512` ids stay in the catalog for pinned configs.

## DeepSeek

Requires `LLM_DEEPSEEK_API_KEY`. Supported models with cost estimates (input/output per 1M tokens):

| Model | Input | Output |
|-------|-------|--------|
| `deepseek-v4-pro` | $1.32 | $3.96 |
| `deepseek-v4-flash` | $0.44 | $1.32 |
| `deepseek-v4-flash-vision-exp` | $0.44 | $1.32 |
| `deepseek-chat` | $0.28 | $0.42 |
| `deepseek-reasoner` | $0.28 | $0.42 |

`deepseek-chat` and `deepseek-reasoner` are now legacy aliases that route to `deepseek-v4-flash` upstream — they remain in the catalog for backward compatibility. `deepseek-v4-pro` is the new flagship MoE (1.6T total / 49B active params, 1M context). `deepseek-v4-flash-vision-exp` is an experimental multimodal variant of Flash — the only DeepSeek model that accepts image input, and the only one `read_image` will offer. The V4 models bill at two rates: the table shows the peak price (01:00–04:00 and 06:00–10:00 UTC, Monday through Friday), and off-peak requests cost half that. The cost meter in aictl always reports the peak price.

## Kimi

Requires `LLM_KIMI_API_KEY`. Supported models with cost estimates (input/output per 1M tokens):

| Model | Input | Output |
|-------|-------|--------|
| `kimi-k3` | $3.00 | $15.00 |
| `kimi-k2.7-code` | $0.95 | $4.00 |
| `kimi-k2.7-code-highspeed` | $1.90 | $8.00 |
| `kimi-k2.6` | $0.95 | $4.00 |
| `kimi-k2.6-thinking` | $0.95 | $4.00 |
| `kimi-k2.5` | $0.60 | $3.00 |
| `kimi-k2-0905-preview` | $0.60 | $2.50 |
| `kimi-k2-0711-preview` | $0.60 | $2.50 |
| `kimi-k2-turbo-preview` | $1.15 | $8.00 |
| `kimi-k2-thinking` | $0.60 | $2.50 |
| `kimi-k2-thinking-turbo` | $1.15 | $8.00 |
| `moonshot-v1-128k` | $2.00 | $5.00 |
| `moonshot-v1-32k` | $1.00 | $3.00 |
| `moonshot-v1-8k` | $0.20 | $2.00 |
| `moonshot-v1-128k-vision-preview` | $2.00 | $5.00 |
| `moonshot-v1-32k-vision-preview` | $1.00 | $3.00 |
| `moonshot-v1-8k-vision-preview` | $0.20 | $2.00 |

The `moonshot-v1-*-vision-preview` variants accept image inputs (vision) and share pricing with their text-only counterparts. The `kimi-k2.7-code-highspeed` variant trades a higher price for ~180 tok/s throughput on coding workloads. `kimi-k3` (GA July 16, 2026) is Moonshot's always-on-reasoning flagship with flat pricing across a 1M-token context window (reasoning tokens bill as output).

## Z.ai

Requires `LLM_ZAI_API_KEY`. Supported models with cost estimates (input/output per 1M tokens):

| Model | Input | Output |
|-------|-------|--------|
| `glm-5.3` | $1.40 | $4.40 |
| `glm-5.3-flash` | $0.15 | $0.50 |
| `glm-5.2` | $1.40 | $4.40 |
| `glm-5.1` | $1.40 | $4.40 |
| `glm-5-turbo` | $1.20 | $4.00 |
| `glm-5` | $1.00 | $3.20 |
| `glm-5v-turbo` | $1.20 | $4.00 |
| `glm-4.7` | $0.60 | $2.20 |
| `glm-4.7-flashx` | $0.07 | $0.40 |
| `glm-4.7-flash` | Free | Free |
| `glm-4.6` | $0.60 | $2.20 |
| `glm-4.6v` | $0.30 | $0.90 |
| `glm-4.6v-flashx` | $0.04 | $0.40 |
| `glm-4.6v-flash` | Free | Free |
| `glm-4.5` | $0.60 | $2.20 |
| `glm-4.5-x` | $2.20 | $8.90 |
| `glm-4.5-airx` | $1.10 | $4.50 |
| `glm-4.5-air` | $0.20 | $1.10 |
| `glm-4.5-flash` | Free | Free |
| `glm-4.5v` | $0.60 | $1.80 |
| `glm-4-32b-0414-128k` | $0.10 | $0.10 |

The `glm-*v` entries are Z.ai's vision-language line — they accept image inputs and are served through the same OpenAI-compatible Chat Completions endpoint as the text-only GLM tiers.

## Ollama

Ollama runs models locally — no API key required. Install Ollama from [ollama.com](https://ollama.com), pull a model, and start the server:

```bash
ollama pull llama3.2
ollama serve
```

Then configure aictl to use it:

```
AICTL_PROVIDER=ollama
AICTL_MODEL=llama3.2:latest
```

Available models are detected automatically from your local Ollama instance via the REST API. The `/model` command shows only models you have pulled locally. If Ollama is not running, it will not appear in the model menu.

By default, aictl connects to `http://localhost:11434`. To use a different address, set `LLM_OLLAMA_HOST` in `~/.aictl/config`.

All Ollama models are free (self-hosted), so cost estimation shows $0.00.

Any model string can be passed via `--model`; cost estimation uses pattern matching on the model name and falls back to zero if unrecognized.

## Native GGUF (llama.cpp) — experimental

> **Experimental.** Native GGUF inference is a new, work-in-progress feature. It runs, it works, and it talks to the same tools the API providers do — but expect rough edges: small models struggle with tool-call formatting, chat templates are hard-coded to ChatML (so some models respond in a less natural style than their native template would produce), generation parameters are fixed, and performance tuning (GPU offload, context reuse across turns, speculative decoding) has not been wired up yet. The API-provider path remains the recommended default for day-to-day use. Please report issues at [github.com/pwittchen/aictl/issues](https://github.com/pwittchen/aictl/issues).

aictl can run GGUF models in-process via [`llama-cpp-2`](https://crates.io/crates/llama-cpp-2) — no Ollama server required. By default no local models are available; they must be downloaded explicitly by the user, one at a time, into `~/.aictl/models/gguf/`.

Native inference is gated behind the `gguf` cargo feature. **Prebuilt binaries published on GitHub Releases (the ones `install.sh` downloads) ship with `--features gguf` enabled**, so users who install via the one-liner get native GGUF inference out of the box — no extra steps required.

When building from source, the `gguf` feature is **off by default** to keep a plain `cargo install aictl` / `cargo build` working without a C/C++ toolchain. Opt in explicitly (see [INSTALL.md](INSTALL.md#optional-feature-flags)).

**Model management** (works in every build, even without `--features gguf`):

```bash
# Pull a GGUF model from Hugging Face
aictl --pull-gguf-model hf:bartowski/Llama-3.2-3B-Instruct-GGUF/Llama-3.2-3B-Instruct-Q4_K_M.gguf

# Shorthand form
aictl --pull-gguf-model bartowski/Llama-3.2-3B-Instruct-GGUF:Llama-3.2-3B-Instruct-Q4_K_M.gguf

# Direct URL
aictl --pull-gguf-model https://example.com/path/model.gguf

# List, remove, clear
aictl --list-gguf-models
aictl --remove-gguf-model Llama-3.2-3B-Instruct-Q4_K_M
aictl --clear-gguf-models
```

Inside the REPL, `/gguf` opens an interactive menu with the same operations (view downloaded / pull / remove / clear all). Downloads stream to `~/.aictl/models/gguf/<name>.gguf.part` with a progress bar and are atomically renamed on completion, so an interrupted download never leaves a half-written model in place.

Once a model is downloaded it appears in the `/model` picker under the **Native GGUF** header, alongside Ollama models. Configure it as the default:

```
AICTL_PROVIDER=gguf
AICTL_MODEL=Llama-3.2-3B-Instruct-Q4_K_M
```

Inference runs on a `tokio::spawn_blocking` task, so it doesn't block the async runtime. Cost always shows $0.00. Messages are flattened into a ChatML-style prompt, which works well for modern instruction-tuned models; per-model chat templates may be added later. If you try to use a GGUF model in a build without `--features gguf`, aictl prints a clear error telling you to rebuild.

### Tested GGUF models

The following models have been verified end-to-end (download, load, inference, tool calls) via the `/gguf` pull menu's predefined catalog:

| Model | Pull command |
|-------|--------------|
| `Qwen3-4B-Q4_K_M` | `aictl --pull-gguf-model lmstudio-community/Qwen3-4B-GGUF:Qwen3-4B-Q4_K_M.gguf` |

## Native MLX (Apple Silicon) — experimental

> **Experimental.** Native MLX inference is a new feature limited to macOS on Apple Silicon (`aarch64`). Architecture coverage is currently Llama-family — Llama 3.x, Qwen 2.5, Mistral 7B v0.3, DeepSeek-R1 Distill Qwen — plus Gemma 2. Phi-3.5 and MoE models are rejected with a clear error. Llama 3.1/3.2 RoPE scaling is not yet applied (quality degrades past ~8K context), top-p sampling is omitted (temperature only), and the chat-template renderer falls back to ChatML when the per-model jinja template fails to render. Please report issues at [github.com/pwittchen/aictl/issues](https://github.com/pwittchen/aictl/issues).

aictl can run MLX models in-process via [`mlx-rs`](https://crates.io/crates/mlx-rs) — no Python, no `mlx_lm`, no separate server. Quantized 4-bit weights from the [`mlx-community`](https://huggingface.co/mlx-community) Hugging Face organization are loaded directly via `safetensors`. By default no local MLX models are available; they must be downloaded explicitly by the user into `~/.aictl/models/mlx/<name>/`.

The macOS Apple Silicon prebuilt binary on GitHub Releases ships with `--features mlx` enabled and includes a sibling `mlx.metallib` file placed next to the binary at install time (MLX's first runtime fallback is `<exec_dir>/mlx.metallib`). Other platform releases contain only the `aictl` binary — they don't support MLX.

Native inference is gated behind the `mlx` cargo feature. When building from source, the `mlx` feature is **off by default**. Opt in explicitly (Apple Silicon only — see [INSTALL.md](INSTALL.md#optional-feature-flags)).

**Model management** (works in every build, even without `--features mlx` and even on non-Apple-Silicon hosts):

```bash
# Pull an MLX model from Hugging Face (mlx-community)
aictl --pull-mlx-model mlx:mlx-community/Llama-3.2-3B-Instruct-4bit

# Shorthand form
aictl --pull-mlx-model mlx-community/Qwen2.5-7B-Instruct-4bit

# List, remove, clear
aictl --list-mlx-models
aictl --remove-mlx-model mlx-community__Llama-3.2-3B-Instruct-4bit
aictl --clear-mlx-models
```

Inside the REPL, `/mlx` opens an interactive menu with the same operations plus a curated catalog of popular `mlx-community` repos. Downloads stream multi-file safetensors directories with a per-file progress bar.

Once a model is downloaded it appears in the `/model` picker under the **MLX (Apple Silicon)** header. Configure it as the default:

```
AICTL_PROVIDER=mlx
AICTL_MODEL=mlx-community__Llama-3.2-3B-Instruct-4bit
```

Inference runs on a `tokio::spawn_blocking` task, so it doesn't block the async runtime. Cost always shows $0.00. If you try to use an MLX model in a build without `--features mlx`, or on a non-Apple-Silicon host, aictl prints a clear error explaining the constraint.

### Tested MLX models

The following models have been verified end-to-end (download, load, inference, tool calls) on Apple Silicon:

| Model | Pull command |
|-------|--------------|
| `mlx-community__DeepSeek-R1-Distill-Qwen-7B-4bit` | `aictl --pull-mlx-model mlx-community/DeepSeek-R1-Distill-Qwen-7B-4bit` |
| `mlx-community__Llama-3.2-3B-Instruct-4bit` | `aictl --pull-mlx-model mlx-community/Llama-3.2-3B-Instruct-4bit` |
| `mlx-community__gemma-2-9b-it-4bit` | `aictl --pull-mlx-model mlx-community/gemma-2-9b-it-4bit` |

## Apple Intelligence (on-device)

The model that ships with macOS, reached through Apple's `FoundationModels` framework. It needs no API key and no download, and it runs on the Mac itself. Available in the CLI and the desktop app; `aictl-server` does not serve it.

It appears only when all of these are true:

- the Mac has Apple Silicon and supports Apple Intelligence,
- macOS is version 26 or newer,
- Apple Intelligence is turned on in System Settings and its model has finished downloading,
- the binary was built with `--features apple-intelligence` (see [INSTALL.md](INSTALL.md#optional-feature-flags)).

Everywhere else (Linux, Windows, Intel Macs, builds without the feature) the provider does not exist and `apple` is rejected as an invalid value. On a Mac where it is only turned off or not ready, it is left out of `/model` and `--help`, and selecting it by hand prints the reason.

Pick it under the **Apple Intelligence (on-device)** header in `/model`, or run:

```bash
aictl --provider apple --message "What is in this directory?"
```

To make it the default:

```
AICTL_PROVIDER=apple
AICTL_MODEL=apple-on-device
```

Limits to know about:

- **Small context window:** 8192 tokens on macOS 27, 4096 on macOS 26. aictl sends this model a shorter tool prompt, shortens long project prompt files and tool results, and leaves out the oldest messages when a conversation no longer fits. It warns once when that happens.
- **Fewer tools:** the short prompt describes the basic file, shell, git, web and calculator tools. Tools from plugins and MCP servers are listed only as far as they fit.
- **Text only:** attached images are ignored.
- It is a small model. It handles short questions and single-step tool use; use a larger one for coding.

## Cost estimates

The per-token tables above tell you what each model charges; they don't tell you what a realistic workday actually costs. For that, see [LLM_PRICING.md](LLM_PRICING.md) — it models two usage patterns (chat assistant and coding agent) and reports daily and monthly totals for every model in the catalog.

The headline numbers for intensive use (150 chat turns/day or 50 coding tasks/day, 22 working days/month, cached pricing):

| Usage pattern | Cheapest | Flagship cluster | Opus 4.6 |
|---|---|---|---|
| Chat | **$3.08/mo** (gpt-5.4-nano) | ~$35–$48/mo | $69.74/mo |
| Coding agent | **$39.16/mo** (gpt-5.4-nano) | ~$460–$525/mo | $874.50/mo |

A few things worth knowing before you budget:

- **Intensive coding agent use is roughly 60× more expensive than chat use** on any given model, because the agent loop re-sends the growing conversation history each iteration and produces long, code-heavy outputs. Tool call count is not the dominant factor.
- **Prompt caching cuts costs roughly in half**, but the "cached" column is only reliable for Anthropic — aictl explicitly writes to Anthropic's prompt cache via `cache_control` markers. OpenAI, Gemini, Grok, DeepSeek, and Kimi cache automatically server-side, so you'll hit cached rates during sustained sessions but not after idle gaps longer than the provider's TTL (typically 5–10 minutes). Z.ai GLM and Mistral have no cache handling in aictl, so they always bill at the full rate.
- **The cost meter that aictl prints after every turn** reflects actual cached vs. fresh tokens from each provider's response, so it's more accurate than any estimate. If you want to know what your specific workload really costs, run a few typical sessions and watch the per-turn summary.
