// Only offer a unique one-edit match from this small, printable vocabulary.
use super::{read, save, R};
use std::{ffi::OsString, path::Path};
const WORDS:&[(&str,&str)]=&[
("git","status add branch checkout clone commit diff fetch init log merge pull push rebase restore show stash switch tag remote"),
("cargo","build check clean clippy doc fmt init install new run test update"),
("docker","build compose images logs ps pull run start stop version"),
("npm","install list run start test update"),
("pnpm","add build dev install run start test update"),
("pip","install list show freeze"),
("pip3","install list show freeze"),
("apt","install list search show update upgrade"),
("python",""),("python3",""),("rustc",""),("node",""),("grep",""),("echo",""),("mkdir",""),("curl",""),("systemctl","status start stop restart enable disable"),
("kubectl","get describe logs apply version"),
("uwu","--mode --menu --radio --theme --pet --cheer --fix --react --doctor --quest --focus --demo --help --version --card --say --roll --oracle")];

fn near(a: &[u8], b: &[u8]) -> bool {
    if a.len() > b.len() {
        return near(b, a);
    }
    let i = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    match b.len() - a.len() {
        0 if i < a.len() => {
            a[i + 1..] == b[i + 1..]
                || (i + 1 < a.len()
                    && a[i] == b[i + 1]
                    && a[i + 1] == b[i]
                    && a[i + 2..] == b[i + 2..])
        }
        1 => a[i..] == b[i + 1..],
        _ => false,
    }
}
fn best<'a>(word: &str, choices: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    if word.len() < 3 || !word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return None;
    }
    let mut hit = None;
    for x in choices {
        if word == x {
            return Some(x);
        }
        if near(word.as_bytes(), x.as_bytes()) {
            if hit.is_some() {
                return None;
            }
            hit = Some(x);
        }
    }
    hit
}
pub fn suggestion(args: &[OsString]) -> Option<String> {
    let raw = args.first()?.to_str()?;
    let name = if let Some((s, _)) = WORDS.iter().find(|x| x.0 == raw) {
        *s
    } else {
        best(raw, WORDS.iter().map(|x| x.0))?
    };
    let subs = WORDS.iter().find(|x| x.0 == name)?.1;
    let mut result = name.to_owned();
    if let Some(second) = args.get(1) {
        let s = second.to_str()?;
        if subs.is_empty() || s.starts_with('-') && name != "uwu" {
            return (raw != name).then_some(result);
        }
        let sub = if let Some(v) = subs.split_whitespace().find(|v| *v == s) {
            v
        } else {
            best(s, subs.split_whitespace())?
        };
        if raw == name && sub == s {
            return None;
        }
        result.push(' ');
        result.push_str(sub);
    } else if raw == name {
        return None;
    }
    Some(result)
}
pub fn show(d: &Path, args: &[OsString]) -> R {
    if args.is_empty() {
        let last = read(d, "suggestion");
        if !WORDS.iter().any(|(name, subs)| {
            last == *name
                || subs
                    .split_whitespace()
                    .any(|s| last == format!("{name} {s}"))
        }) {
            return Err("No saved suggestion. Try uwu --fix gti statsu".into());
        }
        println!("{last}");
    } else {
        println!(
            "{}",
            suggestion(args).ok_or("No clear typo in that command prefix.")?
        )
    }
    Ok(())
}
pub fn remember(d: &Path, args: &[OsString]) {
    if let Some(prefix) = suggestion(args) {
        if std::env::var_os("UWU_QUIET").is_none() {
            eprintln!("  Did you mean: {prefix}   (prefix only, not run)")
        }
        if std::env::var_os("UWU_NO_MEMORY").is_none() {
            let _ = save(d, "suggestion", &prefix);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixes() {
        for (entry, expected) in [
            ("gti statsu", "git status"),
            ("git sttus", "git status"),
            ("cargo builld", "cargo build"),
            ("uwu --chear", "uwu --cheer"),
            ("npm instsll secret", "npm install"),
        ] {
            let args: Vec<_> = entry.split_whitespace().map(OsString::from).collect();
            assert_eq!(suggestion(&args).as_deref(), Some(expected));
        }
    }
    #[test]
    fn skips() {
        for entry in [
            "git status",
            "git push",
            "/tmp/gti",
            "git $(id)",
            "git --version",
            "git",
            "sudo",
            "git p",
            "git show",
        ] {
            let args: Vec<_> = entry.split_whitespace().map(OsString::from).collect();
            assert_eq!(suggestion(&args), None);
        }
        assert_eq!(best("cat", ["bat", "rat"].into_iter()), None);
    }
}
