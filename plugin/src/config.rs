//! `goodjob.cfg` next to the program: one `key = value` per line, `#` starts a comment.

use std::path::PathBuf;

fn path() -> Option<PathBuf> {
    std::env::var_os("GOODJOB_CFG").map(PathBuf::from).or_else(|| Some(std::env::current_exe().ok()?.with_file_name("goodjob.cfg")))
}

fn split(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split('#').next()?.split_once('=')?;
    Some((k.trim(), v.trim()))
}

pub fn value(key: &str) -> Option<String> {
    let text = std::fs::read_to_string(path()?).ok()?;
    text.lines().filter_map(split).find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.to_string())
}

/// Writes settings, keeping the file's other lines and comments.
pub fn store(values: &[(&str, String)]) {
    let Some(path) = path() else { return };
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let new = updated(&old, values);
    if new == old {
        return;
    }
    // Through a second file, so an interrupted write never loses the settings.
    let temp = path.with_extension("cfg.new");
    if let Err(e) = std::fs::write(&temp, new).and_then(|()| std::fs::rename(&temp, &path)) {
        eprintln!("goodjob: cannot save {}: {e}", path.display());
    }
}

fn updated(old: &str, values: &[(&str, String)]) -> String {
    let end = if old.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = old.lines().map(str::to_string).collect();
    for (key, value) in values {
        let place = lines.iter_mut().find(|l| split(l).is_some_and(|(k, _)| k.eq_ignore_ascii_case(key)));
        match place {
            Some(l) if split(l).is_some_and(|(_, v)| v == value) => {}
            Some(l) => {
                let comment = l.split_once('#').map(|(_, c)| format!("  #{c}")).unwrap_or_default();
                *l = format!("{key} = {value}{comment}");
            }
            None => lines.push(format!("{key} = {value}")),
        }
    }
    lines.iter().map(|l| format!("{l}{end}")).collect()
}

#[cfg(test)]
mod tests {
    use super::updated;

    #[test]
    fn saving_keeps_comments_and_other_lines() {
        let old = "# mine\r\nfps = 30 # slow\r\n# volume = 5\r\nother = x\r\n";
        let new = updated(old, &[("fps", "60".into()), ("volume", "80".into()), ("other", "x".into())]);
        assert_eq!(new, "# mine\r\nfps = 60  # slow\r\n# volume = 5\r\nother = x\r\nvolume = 80\r\n");
        assert_eq!(updated(&new, &[("fps", "60".into())]), new);
    }
}
