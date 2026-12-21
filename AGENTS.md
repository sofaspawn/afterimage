# Afterimage

Current milestone is Section 1 of “Afterimage — Why did this evaluation pass?” in the owner's conversation. Stop after the local synthetic demonstration. Section 2 is deferred.

Use only trusted fixtures. Keep the grader blind to shared state and trial names. Rebuild each trial independently. Derive findings from captured files and actual grades, including controls and restoration. Treat execution errors separately and withhold conclusions on incomplete or conflicting evidence.

Run cargo fmt --check, cargo clippy --all-targets -- -D warnings and cargo test. Exercise the terminal in a PTY when available.
