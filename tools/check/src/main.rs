//! Checks the themes of the package directory given as the only argument with the
//! browser's own rules, so a theme the browser would refuse at install fails here first.
//!
//! Every file `plugin.json` lists in `contributes.themes` must parse with
//! `theme::Theme::parse` (file format, contrast, polarity and hue rules in both
//! variants), and its id must be the plugin's id or start with it and a dot: the browser
//! refuses a theme id that is not the plugin's own.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(dir), None) = (args.next(), args.next()) else {
        eprintln!("usage: check-themes <package directory>");
        return ExitCode::from(2);
    };
    match check(Path::new(&dir)) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// One line per theme checked, or the first refusal.
fn check(dir: &Path) -> Result<Vec<String>, String> {
    let manifest_path = dir.join("plugin.json");
    let manifest = read(&manifest_path)?;
    let manifest: serde_json::Value = serde_json::from_str(&manifest)
        .map_err(|e| format!("{} is not JSON: {e}", manifest_path.display()))?;
    let plugin = manifest["id"]
        .as_str()
        .ok_or_else(|| format!("{} has no id", manifest_path.display()))?;
    let themes = manifest["contributes"]["themes"]
        .as_array()
        .filter(|themes| !themes.is_empty())
        .ok_or_else(|| format!("{} lists no themes", manifest_path.display()))?;
    let mut lines = Vec::new();
    for entry in themes {
        let file = entry["file"]
            .as_str()
            .ok_or_else(|| format!("a theme in {} has no file", manifest_path.display()))?;
        let path = dir.join(file);
        let text = read(&path)?;
        let theme = theme::Theme::parse(&text).map_err(|e| format!("{file}: {e}"))?;
        let own = theme
            .id
            .strip_prefix(plugin)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
        if !own {
            return Err(format!(
                "{file}: theme id {} is not plugin {plugin}'s: it must start with {plugin}.",
                theme.id
            ));
        }
        lines.push(format!("ok {file}: {} ({})", theme.name, theme.id));
    }
    Ok(lines)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}
