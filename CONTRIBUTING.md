# Submit a station

A station needs a name, three original greetings, a success line and a failure line. Send them in an issue or add the greetings to MODES and the reactions to react in src/main.rs. Keep lines short enough for an 80-column terminal. Keep the [sudo] label visible. Never ask users to share a password, log or command history.

For code changes, run cargo fmt and cargo build --offline --release. Copy target/release/uwu to bin/uwu in a disposable checkout, regenerate SHA256SUMS with `sha256sum bin/uwu integrations/retry.sh integrations/retry.fish > SHA256SUMS` and run sh tests/check.sh. Leave binary changes out of pull requests. CI rebuilds from source.

For a bug report include the version, shell, expected behavior and a harmless reproducer such as uwu --cheer false. Remove personal paths from diagnostics.
