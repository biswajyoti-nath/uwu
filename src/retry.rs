// Interactive shell helpers pipe one failed line here. No evaluation, history file or sudo.
use super::{fix, R};
use std::{
    ffi::OsString,
    fs::OpenOptions,
    io::{self, BufRead, Read, Write},
    os::unix::process::CommandExt,
    process::Command,
};

pub fn word(host: &str) -> &'static str {
    match host {
        "gentleman" => "heavens",
        "alastor" => "encore",
        "metal" => "again",
        "cosmos" => "relaunch",
        "espresso" => "refill",
        "tiny" => "meep",
        _ => "pwease",
    }
}

fn correct(line: &str) -> Result<Vec<String>, String> {
    if line.len() > 4096
        || line
            .bytes()
            .any(|x| !(x.is_ascii_alphanumeric() || b" \t-_./+:=@,".contains(&x)))
    {
        return Err("Use Ctrl+X u in Zsh to review complex lines. Nothing ran.".into());
    }
    let tokens: Vec<_> = line.split_ascii_whitespace().collect();
    let args: Vec<_> = tokens.iter().take(2).map(OsString::from).collect();
    let prefix = fix::suggestion(&args).ok_or("No clear typo. Nothing ran.")?;
    let mut result: Vec<String> = prefix.split_whitespace().map(str::to_string).collect();
    let skip = result.len();
    result.extend(tokens[skip..].iter().map(|s| s.to_string()));
    if result[0] == "uwu"
        && !result
            .get(1)
            .is_some_and(|s| s.starts_with("--") && s != "--" && s != "--retry" && s != "--cheer")
    {
        return Err("No elevated or nested retries.".into());
    }
    Ok(result)
}
fn automatic(v: &[String]) -> bool {
    let args: Vec<_> = v.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["git", "status", rest @ ..] => rest.iter().all(|flag| {
            matches!(
                *flag,
                "-s" | "-b"
                    | "-sb"
                    | "-bs"
                    | "--short"
                    | "--branch"
                    | "--porcelain"
                    | "--porcelain=v1"
                    | "--porcelain=v2"
            )
        }),
        ["git", "branch"]
        | ["git", "remote"]
        | ["git", "remote", "-v"]
        | ["docker", "ps"]
        | ["docker", "images"]
        | ["uwu", "--help" | "--version" | "--radio" | "--card" | "--demo" | "--doctor"] => true,
        ["git" | "cargo" | "rustc" | "python3" | "node" | "docker", "--version"] => true,
        _ => false,
    }
}
pub fn run(host: &str, spoken: &str, exit: &str) -> R {
    let expected = word(host);
    if spoken != expected {
        return Err(format!(
            "In {host} mode, use {expected} after a failed command."
        ));
    }
    if !matches!(exit.parse::<u8>(), Ok(1..=255)) {
        return Err("The last command did not fail. Nothing ran.".into());
    }
    let mut raw = String::new();
    io::stdin()
        .take(4097)
        .read_to_string(&mut raw)
        .map_err(|e| e.to_string())?;
    let v = correct(&raw)?;
    let mut tty = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .map_err(|_| "Retry needs a terminal.")?;
    eprintln!("  {spoken}  →  {}", v.join(" "));
    if !automatic(&v) || std::env::var_os("UWU_REVIEW").is_some() {
        write!(tty, "  Run this correction? [y/N] ").map_err(|e| e.to_string())?;
        let mut answer = String::new();
        io::BufReader::new(&tty)
            .read_line(&mut answer)
            .map_err(|e| e.to_string())?;
        if !matches!(answer.trim(), "y" | "Y" | "yes") {
            return Err("Cancelled.".into());
        }
    }
    Err(Command::new(&v[0])
        .args(&v[1..])
        .stdin(tty)
        .exec()
        .to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typo() {
        assert_eq!(
            correct("gti statos --short").unwrap(),
            ["git", "status", "--short"]
        );
        assert!(automatic(&correct("gti statos").unwrap()));
        for s in [
            "git psuh origin main",
            "cargo biuld",
            "gti status --ignore-submodules",
        ] {
            assert!(!automatic(&correct(s).unwrap()))
        }
    }
    #[test]
    fn refuses() {
        for s in [
            "",
            "git status",
            "gti statos; ls",
            "gti statos | cat",
            "gti statos\nwhoami",
            "sudo gti status",
            "uwu whoami",
            "gti statos $(id)",
            "gti statos > file",
        ] {
            assert!(correct(s).is_err(), "{s}")
        }
    }
}
