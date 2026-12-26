//! Installs the latest release of one of our binaries the way the present
//! copy was installed: through Homebrew when it lives in a Homebrew Cellar,
//! else with the published install script. Shared by `aictl --update` and
//! `aictl-server --update`.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub enum Outcome {
    Updated,
    /// The release exists, but the Homebrew tap doesn't offer it yet.
    NotInHomebrewYet,
}

/// Update the binary at `exe`, whose formula in our tap is `formula`.
/// `script` is the shell one-liner for installs made without Homebrew.
pub async fn install(exe: &Path, formula: &str, script: &str) -> Result<Outcome, String> {
    let exe = std::fs::canonicalize(exe).unwrap_or_default();
    let Some((prefix, keg)) = homebrew_install(&exe, formula) else {
        run_step("sh", &["-c", script]).await?;
        return Ok(Outcome::Updated);
    };

    let brew = prefix.join("bin/brew");
    // `brew upgrade` refreshes taps only now and then, so do it explicitly.
    run_step(&brew, &["update"]).await?;
    // The full name always resolves to our tap.
    let full_name = format!("pwittchen/tap/{formula}");
    run_step(&brew, &["upgrade", "--formula", &full_name]).await?;

    // `brew upgrade` also succeeds when there is nothing newer to install.
    match std::fs::canonicalize(prefix.join("opt").join(formula)) {
        Ok(current) if current == keg => Ok(Outcome::NotInHomebrewYet),
        _ => Ok(Outcome::Updated),
    }
}

/// The Homebrew prefix and the versioned install directory (keg) that `exe`
/// belongs to: `<prefix>/Cellar/<formula>/<version>/...`. `None` when it was
/// not installed with Homebrew.
fn homebrew_install(exe: &Path, formula: &str) -> Option<(PathBuf, PathBuf)> {
    exe.ancestors().find_map(|keg| {
        let rack = keg.parent()?;
        let cellar = rack.parent()?;
        if rack.file_name()? != formula || cellar.file_name()? != "Cellar" {
            return None;
        }
        Some((cellar.parent()?.to_path_buf(), keg.to_path_buf()))
    })
}

async fn run_step(program: impl AsRef<OsStr>, args: &[&str]) -> Result<(), String> {
    match tokio::process::Command::new(program)
        .args(args)
        .status()
        .await
    {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!(
            "Update failed with exit code: {}",
            s.code().unwrap_or(-1)
        )),
        Err(e) => Err(format!("Failed to run update: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn homebrew_install_finds_prefix_and_keg() {
        for (prefix, formula, rest) in [
            ("/opt/homebrew", "aictl", "libexec/aictl"),
            ("/usr/local", "aictl", "bin/aictl"),
            (
                "/home/linuxbrew/.linuxbrew",
                "aictl-server",
                "bin/aictl-server",
            ),
        ] {
            let keg = format!("{prefix}/Cellar/{formula}/0.50.0");
            assert_eq!(
                homebrew_install(Path::new(&format!("{keg}/{rest}")), formula),
                Some((PathBuf::from(prefix), PathBuf::from(&keg)))
            );
        }
    }

    #[test]
    fn homebrew_install_ignores_other_locations() {
        for exe in [
            "/home/me/.local/bin/aictl",
            "/home/me/.cargo/bin/aictl",
            "/opt/homebrew/Cellar/aictl-server/1.0.0/bin/aictl-server",
            "",
        ] {
            assert_eq!(homebrew_install(Path::new(exe), "aictl"), None);
        }
    }
}
