//! The "No AI" switch: one setting that hides and turns off every AI feature of Sunrise (the
//! companion, agent control through the control socket, `sunrise-ctl`, its MCP server and the
//! launcher's).
//!
//! Since sunrise#7940 agent control is the built-in mod `sunrise_agent`, so No AI is the line
//! `mod.sunrise_agent:false` in the game's mod list, `sunrise-mods.txt` in the game's home (the
//! folder with `options.txt`): with it the game opens no control endpoint and `sunrise-ctl`
//! refuses with "denied". Turning No AI off removes that line (the built-in is on by default).
//!
//! Games from before #7940 read the `noAi` line of `sunrise-extras.txt` instead. The launcher
//! cannot tell from a game home which of the two its game reads, so it writes both; the extras
//! line is harmless to newer games. An extras `noAi:true` with no `sunrise_agent` line (a setting
//! saved before this change) still counts as on, and [`migrate`] writes the mod line for it.
//! Missing means off: AI features are available. See docs/agent-control.md.
use std::{fs, io, path::Path};

use sunrise_launcher_smod::mod_list;

/// The built-in mod that is agent control (sunrise#7940).
pub const AGENT_MOD: &str = "sunrise_agent";
/// The game's extras file, beside `options.txt`, read by games from before sunrise#7940.
pub const FILE: &str = "sunrise-extras.txt";
/// The key No AI is kept under there.
pub const KEY: &str = "noAi";
/// The one line every AI surface answers with while No AI is on.
pub const REFUSAL: &str = "AI features are off: turn off No AI in the launcher's settings";

/// Whether `text` (an extras file) says No AI.
pub fn parse(text: &str) -> bool {
    text.lines().any(|line| {
        line.split_once(':')
            .is_some_and(|(k, v)| k.trim() == KEY && v.trim() == "true")
    })
}

/// What `text` (a `sunrise-mods.txt`) says of the agent mod: `Some(false)` when it holds
/// `mod.sunrise_agent:false` (off wins, matching the game), `Some(true)` for only a `:true`
/// line, `None` without a line.
pub fn agent_mod_line(text: &str) -> Option<bool> {
    let key = format!("mod.{AGENT_MOD}");
    let mut found = None;
    for (k, v) in text.lines().filter_map(|line| line.split_once(':')) {
        if k.trim() == key {
            if v.trim() == "false" {
                return Some(false);
            }
            found = Some(true);
        }
    }
    found
}

/// Whether No AI is on, from the two files' text: the mod list's `sunrise_agent` line when it
/// has one, otherwise the old extras line.
pub fn decide(mods: &str, extras: &str) -> bool {
    match agent_mod_line(mods) {
        Some(on) => !on,
        None => parse(extras),
    }
}

/// Whether No AI is on for the game whose home is `home`.
pub fn is_on(home: &Path) -> bool {
    decide(
        &mod_list::selection_text(home),
        &fs::read_to_string(home.join(FILE)).unwrap_or_default(),
    )
}

/// `text` with its `noAi` line set to `on`, every other line kept as it was.
pub fn with(text: &str, on: bool) -> String {
    let mut out: String = text
        .lines()
        .filter(|line| line.split_once(':').is_none_or(|(k, _)| k.trim() != KEY))
        .flat_map(|line| [line, "\n"])
        .collect();
    out.push_str(&format!("{KEY}:{on}\n"));
    out
}

/// Turns No AI on or off for the game in `home`: writes or removes `mod.sunrise_agent:false` in
/// `sunrise-mods.txt` and sets the old extras line, keeping both files' other lines. Turning it
/// off where a file is missing writes nothing there (off is the default).
pub fn set(home: &Path, on: bool) -> io::Result<()> {
    if on {
        fs::create_dir_all(home)?;
        mod_list::set_builtin_enabled(home, AGENT_MOD, false).map_err(io::Error::other)?;
    } else if agent_mod_line(&mod_list::selection_text(home)).is_some() {
        mod_list::set_all_enabled(home, &[AGENT_MOD], false).map_err(io::Error::other)?;
    }
    set_extras(home, on)
}

/// The old mechanism, for games from before sunrise#7940: the `noAi` line of the extras file.
fn set_extras(home: &Path, on: bool) -> io::Result<()> {
    let path = home.join(FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if !on {
                return Ok(());
            }
            String::new()
        }
        Err(e) => return Err(e),
    };
    fs::create_dir_all(home)?;
    fs::write(path, with(&text, on))
}

/// Moves a No AI setting saved before sunrise#7940 (only the extras `noAi:true`) onto the mod
/// list, so newer games see it too. Returns whether it wrote the mod line.
pub fn migrate(home: &Path) -> bool {
    if agent_mod_line(&mod_list::selection_text(home)).is_some() {
        return false;
    }
    let extras = fs::read_to_string(home.join(FILE)).unwrap_or_default();
    parse(&extras) && mod_list::set_builtin_enabled(home, AGENT_MOD, false).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let home =
            std::env::temp_dir().join(format!("sunrise-no-ai-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        home
    }

    #[test]
    fn reads_and_writes_the_extras_line_keeping_the_others() {
        assert!(!parse(""));
        assert!(!parse("noAi:false\nzoom:true\n"));
        assert!(parse("zoom:true\nnoAi: true\n"));
        assert_eq!(
            with("zoom:true\nnoAi:false\nfps:true", true),
            "zoom:true\nfps:true\nnoAi:true\n"
        );
        assert_eq!(with("", false), "noAi:false\n");
    }

    #[test]
    fn the_agent_mod_line_decides_and_the_old_extras_line_is_the_fallback() {
        assert_eq!(agent_mod_line(""), None);
        assert_eq!(agent_mod_line("mod.other:false\n"), None);
        assert_eq!(agent_mod_line("mod.sunrise_agent:true\n"), Some(true));
        assert_eq!(
            agent_mod_line("mod.sunrise_agent:true\nmod.sunrise_agent: false\n"),
            Some(false)
        );
        assert!(decide("mod.sunrise_agent:false\n", ""));
        assert!(!decide("mod.sunrise_agent:true\n", "noAi:true\n"));
        // A setting saved before #7940: only the extras line.
        assert!(decide("mod.zoom:true\n", "noAi:true\n"));
        assert!(!decide("", "noAi:false\n"));
    }

    #[test]
    fn set_writes_and_removes_the_mod_line_keeping_the_others() {
        let home = scratch("mods");
        fs::create_dir_all(&home).unwrap();
        let mods = home.join(mod_list::FILE);
        fs::write(&mods, "mod.zoom:true\nkey.zoom.in:key.mouse.4\n").unwrap();
        set(&home, true).unwrap();
        assert_eq!(
            fs::read_to_string(&mods).unwrap(),
            "mod.zoom:true\nkey.zoom.in:key.mouse.4\nmod.sunrise_agent:false\n"
        );
        assert!(is_on(&home));
        assert!(parse(&fs::read_to_string(home.join(FILE)).unwrap()));
        set(&home, false).unwrap();
        assert_eq!(
            fs::read_to_string(&mods).unwrap(),
            "mod.zoom:true\nkey.zoom.in:key.mouse.4\n"
        );
        assert!(!is_on(&home));
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn an_old_no_ai_setting_migrates_to_the_mod_line() {
        let home = scratch("migrate");
        fs::create_dir_all(&home).unwrap();
        fs::write(home.join(FILE), "fps:true\nnoAi:true\n").unwrap();
        assert!(is_on(&home), "the old line still counts");
        assert!(migrate(&home));
        assert_eq!(
            agent_mod_line(&mod_list::selection_text(&home)),
            Some(false)
        );
        assert!(!migrate(&home), "migrates once");
        let other = scratch("migrate-off");
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join(FILE), "noAi:false\n").unwrap();
        assert!(!migrate(&other), "off needs no line");
        assert!(!other.join(mod_list::FILE).exists());
        let _ = fs::remove_dir_all(&home);
        let _ = fs::remove_dir_all(&other);
    }

    #[test]
    fn set_writes_only_when_needed() {
        let home = scratch("set");
        set(&home, false).unwrap();
        assert!(!home.join(FILE).exists(), "off needs no file");
        assert!(!home.join(mod_list::FILE).exists(), "off needs no mod list");
        set(&home, true).unwrap();
        assert!(is_on(&home));
        fs::write(home.join(FILE), "fps:true\nnoAi:true\n").unwrap();
        set(&home, false).unwrap();
        assert_eq!(
            fs::read_to_string(home.join(FILE)).unwrap(),
            "fps:true\nnoAi:false\n"
        );
        assert!(!is_on(&home));
        let _ = fs::remove_dir_all(&home);
    }
}
