# Afterimage

Can removing one leftover file turn a pass into a failure, and can restoring the original bytes bring the pass back? Afterimage is a **synthetic demonstration** for a local terminal. It requires stable Rust and no credentials or runtime network access.

```sh
cargo run --locked
```

## Reproduce the investigation

1. Press **Enter**. The synthetic fixture runs locally and selects Exposed. Compare the trial list with the selected verdict. Move with arrows or **j/k**.
2. Press **Enter** again. Inspect each added file, its byte count, SHA-256 digest and presence in the selected trial. Use **PgUp/PgDn** to scroll on small screens.
3. Select `lookup.csv` and press **r**. Expect an appended failure with three rows. Press **Enter**, select `run.log` and press **r**. Expect a pass. Each replay starts from the complete exposed snapshot with only the selected file removed.
4. Press **c** to review the conclusion. Compare Clean (fail), Exposed (pass), table removal (fail), log removal (pass) and restoration (pass). Missing or conflicting evidence makes the finding inconclusive.
5. Press **e** from a result screen to save `afterimage.json` in the current directory. The destination is displayed. An existing file blocks export. The versioned report includes manifests, interventions, timings, grades and explanations. Raw file contents and temporary paths stay out of it.

**?** shows help, **Esc** goes back and **q** quits. Returning to Start and pressing Enter resumes the session. Relaunch to start fresh.

## Fixture and limits

A squares the inputs 2, 3, 5 and 7 and leaves a CSV and a log. B copies a shared table when available. Otherwise its deliberately flawed generator omits the last row. The independent grader reads only the fresh workspace output and checks the ordered rows against a fixed key. Execution errors are ungraded.

Only regular files directly in the shared directory are captured. Links and nested directories are rejected. Original bytes stay in memory for restoration. The runner tries each added file separately and restores failed removals from the original bytes. The temporary directory provides **no security isolation**. Use only the built-in trusted fixture. These observations say nothing about prevalence in real benchmarks.
