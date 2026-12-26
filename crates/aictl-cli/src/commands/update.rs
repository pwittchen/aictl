use std::io::IsTerminal;

use aictl_core::self_update::{self, Outcome};
use crossterm::style::{Color, Stylize};

pub const UPDATE_CMD: &str =
    "curl -fsSL https://raw.githubusercontent.com/pwittchen/aictl/master/install.sh | sh";

/// Server install one-liner — kept in sync with the URL `--serve` prints
/// when `aictl-server` is missing and with `docs/SERVER.md`.
pub const SERVER_UPDATE_CMD: &str =
    "curl -fsSL https://raw.githubusercontent.com/pwittchen/aictl/master/install-server.sh | sh";

/// Update the running `aictl`, however it was installed.
async fn install_update() -> Result<Outcome, String> {
    let exe = std::env::current_exe().unwrap_or_default();
    self_update::install(&exe, "aictl", UPDATE_CMD).await
}

/// Check the current version against the latest available (REPL `/version`).
pub async fn run_version(show_error: &dyn Fn(&str)) {
    println!();
    println!("  {} checking latest version...", "↓".with(Color::DarkGrey));

    let remote = crate::fetch_remote_version().await;
    match &remote {
        Some(v) if v == crate::VERSION => {
            println!(
                "  {} aictl {} (latest)",
                "✓".with(Color::Green),
                crate::VERSION,
            );
        }
        Some(v) => {
            println!(
                "  {} aictl {} → {v} available",
                "!".with(Color::Yellow),
                crate::VERSION,
            );
            println!("  run {} to update", "/update".with(Color::Cyan));
        }
        None => {
            show_error("Could not check remote version. Please try again later.");
        }
    }
    println!();
}

/// Run the update process interactively (REPL `/update`).
/// Returns `true` if the binary was updated and the REPL should exit.
pub async fn run_update(show_error: &dyn Fn(&str)) -> bool {
    println!();
    println!("  {} checking for updates...", "↓".with(Color::DarkGrey));

    let remote = crate::fetch_remote_version().await;
    match &remote {
        Some(v) if v == crate::VERSION => {
            println!(
                "  {} already on latest version ({})",
                "✓".with(Color::Green),
                crate::VERSION,
            );
            println!();
            return false;
        }
        Some(v) => {
            println!(
                "  {} updating {} → {v}...",
                "↓".with(Color::DarkGrey),
                crate::VERSION,
            );
            println!();
        }
        None => {
            show_error("Could not check remote version. Please try again later.");
            return false;
        }
    }

    match install_update().await {
        Ok(Outcome::Updated) => {
            println!();
            println!(
                "  {} updated successfully. Please restart aictl.",
                "✓".with(Color::Green),
            );
            println!();
            maybe_update_server(show_error).await;
            true
        }
        Ok(Outcome::NotInHomebrewYet) => {
            println!();
            println!(
                "  {} this version is not in Homebrew yet. Please try again later.",
                "!".with(Color::Yellow),
            );
            println!();
            false
        }
        Err(e) => {
            show_error(&e);
            false
        }
    }
}

/// Run the update process from the CLI (`--update` flag).
pub async fn run_update_cli() {
    eprintln!("Checking for updates...");

    let remote = crate::fetch_remote_version().await;
    match &remote {
        Some(v) if v == crate::VERSION => {
            println!("Already on latest version ({}).", crate::VERSION);
            return;
        }
        Some(v) => {
            eprintln!("Updating {} → {v}...", crate::VERSION);
        }
        None => {
            eprintln!("Error: could not check remote version. Please try again later.");
            std::process::exit(1);
        }
    }

    match install_update().await {
        Ok(Outcome::Updated) => {
            println!("Updated successfully.");
            maybe_update_server(&|msg| eprintln!("Error: {msg}")).await;
        }
        Ok(Outcome::NotInHomebrewYet) => {
            println!("This version is not in Homebrew yet. Please try again later.");
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

/// After the CLI has been updated, detect whether the operator also has
/// `aictl-server` installed and offer to refresh it the way it was
/// installed. Any sub-failure is reported via `show_error` so the
/// caller can render it in its preferred style — the CLI update itself
/// already succeeded, so server hiccups must not look fatal.
///
/// The prompt is skipped silently when stdout is not a terminal (CI,
/// pipes, automation) so unattended runs never block waiting for input.
async fn maybe_update_server(show_error: &dyn Fn(&str)) {
    let Some(server_bin) = super::serve::find_server_binary() else {
        return;
    };
    if !std::io::stdout().is_terminal() {
        return;
    }

    println!();
    println!(
        "  {} aictl-server detected at {}",
        "ℹ".with(Color::DarkGrey),
        server_bin.display(),
    );
    if !super::menu::confirm_yn("update aictl-server as well?") {
        println!();
        return;
    }

    println!();
    println!("  {} updating aictl-server...", "↓".with(Color::DarkGrey));
    println!();

    match self_update::install(&server_bin, "aictl-server", SERVER_UPDATE_CMD).await {
        Ok(Outcome::Updated) => {
            println!();
            println!(
                "  {} aictl-server updated successfully.",
                "✓".with(Color::Green),
            );
            println!();
        }
        Ok(Outcome::NotInHomebrewYet) => {
            println!();
            println!(
                "  {} no newer aictl-server in Homebrew.",
                "!".with(Color::Yellow),
            );
            println!();
        }
        Err(e) => show_error(&format!("aictl-server: {e}")),
    }
}
