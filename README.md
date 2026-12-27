![Afterimage — Did a previous task leave the answer behind?](docs/banner.svg)

Afterimage is a terminal app for testing whether files left by one task helped another task pass.

In this **synthetic demo**, a task fails on its own but passes when it finds a leftover lookup table. Remove `lookup.csv` and it fails again. Restore the table and it passes. Removing the unrelated `run.log` has no effect.

## Run locally

![Afterimage start screen explaining how to compare grades, inspect shared files and replay a task](docs/walkthrough/start.png)

With stable Rust installed, run these commands from the repository root. The demo runs offline without credentials.

```sh
cargo build --release --locked
./target/release/afterimage
```

1. **Compare trials.** Press **Enter** to run the experiment. Move with **↑/↓** or **j/k**. Press **b** to compare a trial with Exposed, or Exposed with Clean. Press **b** again to return.
2. **Inspect files.** Press **Enter** again. Removal trials highlight the file you removed. The **Without** column shows how the task scored when each file was removed.
3. **Replay and verify.** Select a file and press **r** to rerun without it. Each replay starts from the same snapshot and appears alongside the original trials. Press **c** for the conclusion or **e** to export the evidence.

**Tab** switches views, **?** opens help, **Esc** goes back and **q** quits.

<details>
<summary>How the fixture works and how to verify the export</summary>

The [scripted worker](src/fixture.rs) copies a shared table of squares if available. Otherwise it omits the last row. An independent grader checks only the workspace output. Missing output counts as an execution error.

The [runner](src/experiment.rs) gives each trial a fresh workspace and rebuilds shared state from a snapshot. After a failed removal it restores the original bytes. Incomplete or conflicting evidence makes the finding inconclusive.

Press **e** to save `afterimage.json` in the current directory. Later exports use numbered names such as `afterimage-2.json`. Compare the restoration trial’s `starting_manifest` with `exposed`. Paths, byte counts and SHA-256 digests should match. The versioned export includes timings and grader explanations, omits raw file contents and never overwrites an existing file.

[Snapshots](src/snapshot.rs) cover only regular files directly in the shared directory. Temporary directories provide no security isolation. This demo cannot tell us how often leftover files affect real benchmarks.

</details>

## Watch the investigation

[![Animated walkthrough from the opening screen through both replays and the conclusion](docs/walkthrough/demo.gif)](docs/walkthrough/demo.mp4)

[Watch the 24-second video (MP4)](docs/walkthrough/demo.mp4)
