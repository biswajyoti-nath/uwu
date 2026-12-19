mod fix;
mod retry;
// Radio UwU. All command arguments stay as OS strings until a local option needs text.
use std::{
    env,
    ffi::OsString,
    fs,
    io::{self, IsTerminal, Write},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    thread::sleep,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
type R = Result<(), String>;
const MODES: &[(&str, &str, [&str; 3])] = &[
    (
        "catgirl",
        "[sudo] Passwowd for %u, pwease~ ",
        [
            "Requesting woot privileges :3",
            "Paws off the keyboard. I got this.",
            "One tiny paw for catkind. One giant leap for UID 0.",
        ],
    ),
    (
        "alastor",
        "[sudo] Your password, dear %u~ ",
        [
            "Good evening, dear listener. The root channel is on air!",
            "A little static, a little power. Shall we?",
            "Smile, darling. The machine is listening.",
        ],
    ),
    (
        "tsundere",
        "[sudo] Password, %u. Hurry up! ",
        [
            "Fine. ONE command.",
            "I was going to run that anyway, baka.",
            "D-don't get used to this.",
        ],
    ),
    (
        "gentleman",
        "[sudo] Your password, %u, if you please. ",
        [
            "Your carriage awaits.",
            "Shall I inform the kernel, sir?",
            "A most distinguished request.",
        ],
    ),
    (
        "espresso",
        "[sudo] Password for %u, extra shot? ",
        [
            "Double shot. Single command.",
            "Foam art is temporary. Logs are forever.",
            "One root latte to go.",
        ],
    ),
    (
        "cosmos",
        "[sudo] Mission control • password for %u: ",
        [
            "T minus one password.",
            "Trajectory plotted. Awaiting clearance.",
            "Houston, we have a permission request.",
        ],
    ),
    (
        "metal",
        "[sudo] Password for %u • turn it up! ",
        [
            "WELCOME TO THE KERNEL.",
            "Guitars tuned. Permissions pending.",
            "One skull on boot. One kitten at the wheel.",
        ],
    ),
    ("tiny", "[sudo] %u: ", ["meep.", "uwu.", "🎀"]),
];
const THEMES: &[(&str, u8)] = &[
    ("caramel", 216),
    ("rose", 211),
    ("nebula", 141),
    ("mint", 121),
    ("ember", 203),
    ("mono", 0),
];
fn pick<T>(xs: &[T]) -> &T {
    &xs[(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        % xs.len() as u128) as usize]
}
fn paint(s: &str, c: u8) -> String {
    if c != 0
        && io::stderr().is_terminal()
        && env::var_os("NO_COLOR").is_none()
        && env::var("TERM").as_deref() != Ok("dumb")
    {
        format!("\x1b[38;5;{c}m{s}\x1b[0m")
    } else {
        s.into()
    }
}
fn save(d: &Path, key: &str, v: &str) -> R {
    fs::create_dir_all(d).map_err(|e| e.to_string())?;
    let tmp = d.join(format!(".{key}.{}", std::process::id()));
    let mut f = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
    f.write_all(v.as_bytes())
        .and_then(|_| fs::rename(&tmp, d.join(key)))
        .map_err(|e| e.to_string())
}
fn read(d: &Path, k: &str) -> String {
    fs::read_to_string(d.join(k))
        .unwrap_or_default()
        .trim()
        .into()
}
fn pet(d: &Path, action: &str) -> R {
    let mut n = read(d, "purrs").parse::<u64>().unwrap_or(0);
    let line = match action {
        "pet" => "Chibi leans into your hand. +1 purr",
        "feed" => "Chibi ate the semicolon. +1 purr",
        "play" => "Chibi caught the cursor! +1 purr",
        "nap" => "Chibi is asleep on the warm GPU.",
        "" => "Chibi guards the throne. Try pet, feed, play or nap.",
        _ => return Err("uwu --pet [pet|feed|play|nap]".into()),
    };
    if matches!(action, "pet" | "feed" | "play") {
        n = n.saturating_add(1);
        save(d, "purrs", &n.to_string())?
    }
    let rank = match n {
        0..=2 => "Tiny intern",
        3..=9 => "Kernel kitten",
        10..=24 => "Chief mouse officer",
        _ => "Sovereign of the Nine Shells",
    };
    let face = if action == "nap" {
        "-.-"
    } else if n >= 3 {
        "^.^"
    } else {
        "o.o"
    };
    println!(" /\\_/\\   CHIBI  •  {rank}\n( {face} )  {n} purrs\n > ^ <   {line}");
    Ok(())
}
fn timer(d: &Path, m: u64) -> R {
    let start = Instant::now();
    let total = m * 60;
    while start.elapsed().as_secs() < total {
        let left = total - start.elapsed().as_secs().min(total);
        if io::stderr().is_terminal() {
            let p = ((total - left) * 24 / total) as usize;
            eprint!(
                "\r  ☕  [{}{}]  {:02}:{:02}  Ctrl+C to stop ",
                "=".repeat(p),
                ".".repeat(24 - p),
                left / 60,
                left % 60
            );
        }
        sleep(Duration::from_secs(1))
    }
    let count = read(d, "minutes")
        .parse::<u64>()
        .unwrap_or(0)
        .saturating_add(m);
    save(d, "minutes", &count.to_string())?;
    eprintln!("\r  ☕  [========================]  Done! Stretch time.        \x07");
    println!("{count} total focus minutes.");
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("uwu • {e}");
        std::process::exit(2)
    }
}
fn run() -> R {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let arg = |i: usize| args.get(i).and_then(|x| x.to_str()).unwrap_or("");
    let d = PathBuf::from(env::var_os("HOME").ok_or("Missing HOME")?).join(".config/uwu-radio");
    let mode = env::var("UWU_MODE").unwrap_or_else(|_| read(&d, "mode"));
    let theme = env::var("UWU_THEME").unwrap_or_else(|_| read(&d, "theme"));
    let m = MODES.iter().find(|x| x.0 == mode).unwrap_or(&MODES[0]);
    let t = THEMES.iter().find(|x| x.0 == theme).unwrap_or(&THEMES[0]);
    let sudo = ["/usr/bin/sudo", "/bin/sudo"]
        .into_iter()
        .find(|x| Path::new(x).is_file());
    let banner = || {
        eprintln!(
            "{}\n  {}  /  {}  /  {} min focused",
            paint("  /ᐠ｡ꞈ｡ᐟ\\   RADIO UWU   •   1.3.0", t.1),
            m.0,
            t.0,
            read(&d, "minutes").parse::<u64>().unwrap_or(0)
        )
    };
    match arg(0) {
        "" if !args.is_empty() => return Err("Empty or invalid command".into()),
        "" | "-h" | "--help" => {
            banner();
            eprintln!(
                "
  FIX      --word                show the active shell retry word\n           --fix [CMD [SUB]]     suggest a typo fix or recall the last hint\n  PLAY     --cheer CMD [ARGS]    react to a command without elevation\n           --react CODE          preview a reaction to an exit code\n           --card                share Chibi’s scorecard\n  POWER    uwu COMMAND [ARGS]    run through system sudo
           uwu -- COMMAND ...    force command interpretation
           uwu --demo            preview without sudo
  STUDIO   --menu                interactive lounge (no sudo)\n           --mode [NAME]         list or save a personality
           --theme [NAME]        list or save a palette
           --radio               audition all personalities
  LOUNGE   --pet [ACTION]        visit Chibi
           --focus [MINUTES]     study timer (default 25)
           --say TEXT            uwuify a message
           --roll [SIDES]        roll a die
           --oracle              ask the cosmic cat
           --quest               draw a tiny side quest
           --doctor              check setup
           --version             show version
  Tip: uwu --pet play   •   uwu --mode alastor"
            )
        }
        "--retry" => retry::run(m.0, arg(1), arg(2))?,
        "--word" => println!("{}", retry::word(m.0)),
        "--fix" => fix::show(&d, &args[1..])?,
        "--cheer" => cheer(&d, &args[1..], m.0, t.1)?,
        "fix" | "cheer" | "help" | "menu" | "mode" | "pet" | "radio" | "card" | "demo" => {
            return Err(format!(
                "Use uwu --{} for the local feature or uwu -- {} to invoke sudo",
                arg(0),
                arg(0)
            ))
        }
        "--card" => card(&d, m.0, t.0),
        "--react" => react(
            m.0,
            arg(1)
                .parse::<u8>()
                .map_err(|_| "Choose an exit code from 0 to 255")?
                .into(),
            t.1,
        ),
        "--menu" => menu()?,
        "--version" => println!("uwu 1.3.0"),
        "--mode" | "--theme" => {
            let key = &arg(0)[2..];
            let choice = match (key, arg(1)) {
                ("mode", "uwu") => "catgirl",
                ("mode", "british") => "gentleman",
                ("mode", "tsudere") => "tsundere",
                _ => arg(1),
            };
            let names: Vec<_> = if key == "mode" {
                MODES.iter().map(|x| x.0).collect()
            } else {
                THEMES.iter().map(|x| x.0).collect()
            };
            if args.len() == 1 {
                banner();
                println!("{}", names.join("  "))
            } else if args.len() == 2 && names.contains(&choice) {
                save(&d, key, choice)?;
                println!("Saved {key} • {choice}");
                if key == "mode" {
                    println!("Retry word • {}", retry::word(choice))
                }
            } else {
                return Err(names.join(" | "));
            }
        }
        "--demo" => {
            banner();
            eprintln!(
                "  {}\n  {}[preview only]",
                paint(*pick(&m.2), t.1),
                m.1.replace("%u", &env::var("USER").unwrap_or("listener".into()))
            )
        }
        "--radio" => {
            for (i, x) in MODES.iter().enumerate() {
                eprintln!(
                    "  {:10}  {}",
                    x.0,
                    paint(*pick(&x.2), if t.1 == 0 { 0 } else { THEMES[i % 5].1 })
                )
            }
        }
        "--pet" => pet(&d, arg(1))?,
        "--focus" => timer(
            &d,
            if args.len() == 1 {
                25
            } else {
                arg(1)
                    .parse()
                    .ok()
                    .filter(|x| (1..=180).contains(x))
                    .ok_or("Choose 1–180 minutes")?
            },
        )?,
        "--roll" => {
            let sides = if args.len() == 1 {
                20
            } else {
                arg(1)
                    .parse::<usize>()
                    .ok()
                    .filter(|x| (2..=10000).contains(x))
                    .ok_or("Choose 2–10000 sides")?
            };
            println!("d{sides}  →  {}", pick(&(1..=sides).collect::<Vec<_>>()))
        }
        "--say" => {
            let msg = args[1..].join(std::ffi::OsStr::new(" "));
            println!(
                "{} {}",
                msg.to_string_lossy()
                    .replace(['r', 'l'], "w")
                    .replace(['R', 'L'], "W"),
                pick(&[":3", "uwu", "(˶ᵔ ᵕ ᵔ˶)"])
            )
        }
        "--oracle" => println!(
            "{}",
            pick(&[
                "Yes, after a cup of chai.",
                "The stars say no. The cat says meow.",
                "Ask again after one good night's sleep.",
                "Absolutely. Start small.",
                "The sample size is too small.",
                "Only in a parallel universe."
            ])
        ),
        "--quest" => println!(
            "{}",
            pick(&[
                "Sketch a galaxy in five lines.",
                "Explain your last bug to Chibi in two sentences.",
                "Find a shorter expression for your favourite equation.",
                "Name a variable after a radio villain, then give it a sensible name.",
                "Do a 20-second shoulder roll.",
                "Look outside and find three shades of caramel.",
                "Write one test that would have saved you an hour."
            ])
        ),
        "--doctor" => {
            banner();
            println!(
                "Binary: {}\nParent: {}\nLogin hint: {}\nSettings: {}\nsudo: {}",
                env::current_exe().unwrap_or_default().display(),
                parent(),
                env::var("SHELL").unwrap_or_default(),
                d.display(),
                sudo.unwrap_or("missing • toys still work")
            )
        }
        first => {
            if first.starts_with('-') && first != "--" {
                return Err("Unknown option. Use uwu --help".into());
            }
            let cmd = &args[usize::from(first == "--")..];
            if cmd.is_empty() {
                return Err("Supply a command".into());
            }
            let program = sudo.ok_or("System sudo missing. Try uwu --demo")?;
            if io::stderr().is_terminal() && env::var_os("UWU_QUIET").is_none() {
                eprintln!("{}", paint(*pick(&m.2), t.1))
            }
            let err = Command::new(program)
                .args(["-p", m.1, "--"])
                .args(cmd)
                .exec();
            return Err(err.to_string());
        }
    }
    Ok(())
}
fn parent() -> String {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("PPid:").map(|id| id.trim().to_string()))
        })
        .and_then(|id| fs::read_to_string(format!("/proc/{id}/comm")).ok())
        .unwrap_or_default()
        .trim()
        .into()
}
fn menu() -> R {
    if !io::stdin().is_terminal() {
        return Err("The menu needs a terminal. Try uwu --help".into());
    }
    loop {
        eprintln!("\n  /ᐠ｡ꞈ｡ᐟ\\  RADIO UWU   •   THE LOUNGE\n\n  1  Audition voices      5  Play with Chibi\n  2  Change voice         6  Side quest\n  3  Change palette       7  Cosmic oracle\n  4  Preview prompt       8  Roll a d20\n  9  Focus for 25 min     c  Chibi card\\n  w  Preview a win        f  Preview a fail\\n  q  Leave\n");
        let ask = |msg: &str| -> Result<String, String> {
            eprint!("  {msg} › ");
            let mut buf = String::new();
            io::stdin().read_line(&mut buf).map_err(|e| e.to_string())?;
            Ok(buf.trim().to_lowercase())
        };
        let choice = ask("Tune in")?;
        let mut cmd = Command::new(env::current_exe().map_err(|e| e.to_string())?);
        match choice.as_str() {
            "q" | "" => return Ok(()),
            "1" => cmd.arg("--radio"),
            "2" | "3" => {
                let key = if choice == "2" { "--mode" } else { "--theme" };
                cmd.arg(key).status().map_err(|e| e.to_string())?;
                let name = ask("Type a name or Enter to return")?;
                if name.is_empty() {
                    continue;
                }
                cmd.arg(name)
            }
            "4" => cmd.arg("--demo"),
            "5" => cmd.args(["--pet", "play"]),
            "6" => cmd.arg("--quest"),
            "7" => cmd.arg("--oracle"),
            "8" => cmd.arg("--roll"),
            "9" => cmd.arg("--focus"),
            "c" => cmd.arg("--card"),
            "w" => cmd.args(["--react", "0"]),
            "f" => cmd.args(["--react", "1"]),
            _ => {
                eprintln!("  Pick a menu key or q.");
                continue;
            }
        };
        cmd.status().map_err(|e| e.to_string())?;
    }
}

// A reaction never inspects command output or arguments.
fn react(host: &str, code: i32, color: u8) {
    let (win, loss) = match host {
        "alastor" => (
            "And that, dear listeners, is a wrap.",
            "A little dead air. Back after the fix.",
        ),
        "tsundere" => (
            "Fine. That was impressive.",
            "Tch. Show me the first error.",
        ),
        "gentleman" => (
            "Flawless execution, as expected.",
            "A small setback. Shall we inspect the logs?",
        ),
        "espresso" => (
            "Freshly brewed. No grounds for concern.",
            "That shot ran bitter. Adjust the grind.",
        ),
        "cosmos" => ("Payload safely in orbit.", "Houston, we missed the orbit."),
        "metal" => (
            "THE CROWD GOES WILD.",
            "Guitar string snapped. Tune up and go again.",
        ),
        "tiny" => ("yay!", "oof."),
        _ => ("Paws up. You did it!", "A bug! I shall sit on it."),
    };
    let (face, msg) = if code == 0 {
        ("(^.^)", win)
    } else {
        ("(o.o)", loss)
    };
    eprintln!(
        "{}",
        paint(&format!("  {face}  {msg}  [exit {code}]"), color)
    );
}
fn cheer(d: &Path, args: &[OsString], host: &str, color: u8) -> R {
    use std::os::unix::process::ExitStatusExt;
    let (program, rest) = args.split_first().ok_or("Try uwu --cheer cargo test")?;
    let result = Command::new(program)
        .args(rest)
        .status()
        .unwrap_or_else(|e| {
            eprintln!("uwu • {e}");
            if e.kind() == io::ErrorKind::NotFound {
                fix::remember(d, args)
            }
            std::process::exit(if e.kind() == io::ErrorKind::NotFound {
                127
            } else {
                126
            })
        });
    let code = result
        .code()
        .unwrap_or_else(|| 128 + result.signal().unwrap_or(1));
    if code != 0 {
        fix::remember(d, args)
    }
    if env::var_os("UWU_QUIET").is_none() {
        react(host, code, color)
    }
    std::process::exit(code)
}
fn card(d: &Path, host: &str, palette: &str) {
    let count = |key| read(d, key).parse::<u64>().unwrap_or(0);
    let n = count("purrs");
    let (rank, next) = match n {
        0..=2 => ("Tiny intern", 3),
        3..=9 => ("Kernel kitten", 10),
        10..=24 => ("Chief mouse officer", 25),
        _ => ("Sovereign of the Nine Shells", 0),
    };
    let goal = if next == 0 {
        "max rank".to_string()
    } else {
        format!("{} to rank up", next - n)
    };
    println!("  /\\_/\\    RADIO UWU   /   {host} + {palette}\n ( ^.^ )   Chibi  •  {rank}\n  > ^ <    {n} purrs  •  {goal}\n           {} min focused",count("minutes"));
}
