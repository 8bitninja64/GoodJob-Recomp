//! `goodjob.cfg` beside the program: one `key=value` per line, `#` starts a comment. The launcher, F1 and the
//! game's own Settings screen all change this file; the launcher wants lines without spaces or trailing comments,
//! so that is how they are written.

use std::path::PathBuf;

fn path() -> Option<PathBuf> {
    std::env::var_os("GOODJOB_CFG").map(PathBuf::from).or_else(|| Some(std::env::current_exe().ok()?.with_file_name("goodjob.cfg")))
}

fn split(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split('#').next()?.split_once('=')?;
    Some((k.trim(), v.trim()))
}

fn read() -> String {
    // An editor may have put a byte order mark in front.
    path().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| t.trim_start_matches('\u{feff}').to_string()).unwrap_or_default()
}

pub fn value(key: &str) -> Option<String> {
    find(&read(), key)
}

fn find(text: &str, key: &str) -> Option<String> {
    text.lines().filter_map(split).find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.to_string())
}

/// Writes settings, keeping the file's other lines and comments, and takes out the keys in `old`.
pub fn store(values: &[(String, String)], old_keys: &[&str]) {
    let Some(path) = path() else { return };
    let old = read();
    let new = updated(&old, values, old_keys);
    if std::fs::read_to_string(&path).is_ok_and(|now| now == new) {
        return;
    }
    // Through a second file, so an interrupted write never loses the settings.
    let temp = path.with_extension("cfg.new");
    if let Err(e) = std::fs::write(&temp, new).and_then(|()| std::fs::rename(&temp, &path)) {
        eprintln!("goodjob: cannot save {}: {e}", path.display());
    }
}

/// Adds what is missing from `defaults`, so that every setting can be seen and changed in the file.
pub fn complete(defaults: &[(String, String)], old_keys: &[&str]) {
    let text = read();
    let values: Vec<_> = defaults.iter().map(|(k, v)| (k.clone(), find(&text, k).unwrap_or_else(|| v.clone()))).collect();
    store(&values, old_keys);
}

fn updated(old: &str, values: &[(String, String)], old_keys: &[&str]) -> String {
    let end = if old.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = Vec::new();
    let mut written = vec![false; values.len()];
    if old.is_empty() {
        lines.push("# Good Job! settings. The launcher and the game (F1, or Recomp Options in Settings) change them too.".into());
    }
    for line in old.lines() {
        let Some((key, value)) = split(line) else {
            lines.push(line.to_string());
            continue;
        };
        if old_keys.iter().any(|k| k.eq_ignore_ascii_case(key)) {
            continue;
        }
        let at = values.iter().position(|(k, _)| k.eq_ignore_ascii_case(key));
        if at.is_some_and(|i| std::mem::replace(&mut written[i], true)) {
            continue; // the first line of a key counts
        }
        if let Some((_, comment)) = line.split_once('#') {
            lines.push(format!("# {}", comment.trim()));
        }
        lines.push(at.map_or_else(|| format!("{key}={value}"), |i| format!("{}={}", values[i].0, values[i].1)));
    }
    lines.extend(values.iter().zip(written).filter(|(_, done)| !done).map(|((k, v), _)| format!("{k}={v}")));
    lines.iter().map(|l| format!("{l}{end}")).collect()
}

#[cfg(test)]
mod tests {
    use super::updated;

    fn own(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn saving_keeps_comments_and_other_lines() {
        let old = "# mine\r\nfps = 30 # slow\r\n# volume = 5\r\nother = x\r\nbuttons = a:l\r\nFPS=90\r\n";
        let new = updated(old, &own(&[("fps", "60"), ("volume", "80")]), &["buttons"]);
        assert_eq!(new, "# mine\r\n# slow\r\nfps=60\r\n# volume = 5\r\nother=x\r\nvolume=80\r\n");
        assert_eq!(updated(&new, &own(&[("fps", "60")]), &["buttons"]), new);
        assert!(updated("", &own(&[("fps", "60")]), &[]).ends_with("\nfps=60\n"));
    }
}
