# Afterimage

![Afterimage start screen explaining how to compare grades, inspect shared files and replay a task](docs/walkthrough/start.png)

Afterimage is a terminal app for investigating a suspicious pass. In this **synthetic demo**, a task fails on its own but passes after another task runs. Which file made the difference?

## Compare the trials

Press **Enter** to run the experiment. Select a trial with **↑/↓** or **j/k**. The exposed run gets all four rows right, and two files survived from the earlier task.

![Trials view with Clean marked FAIL and Exposed marked PASS alongside the grader’s explanation and both shared files](docs/walkthrough/exposed.png)

## Inspect the files

Press **Enter** again. The **Without** column shows the grade when each file is removed. Select a file to see its size, whether it was present in the selected trial, and its SHA-256 digest.

![Files view showing lookup.csv and run.log, their removal grades and the original table digest](docs/walkthrough/files.png)

## Replay without one file

Select `lookup.csv` and press **r**. The new run gets only three rows right. Afterimage appends the replay so you can compare it with the original trials.

![Failed replay with the lookup table missing and the log still present](docs/walkthrough/removed.png)

Press **Enter**, select `run.log`, and press **r** again. This replay starts from the same exposed snapshot. The table is present, the log is gone, and the task passes.

![Successful control replay with only the log removed](docs/walkthrough/control.png)

## Check the conclusion

Press **c**. Restoring the original table brought the pass back. That supports a dependency on the table in this fixture. It tells us nothing about how common this is in real benchmarks.

![Conclusion summarizing the reversible effect of the table and the negative control](docs/walkthrough/conclusion.png)

## Run locally

With stable Rust installed, run these commands from the repository root. The demo runs offline without credentials.

```sh
cargo build --release --locked
./target/release/afterimage
```

**Tab** switches views, **?** opens help, **Esc** goes back and **q** quits.

<details>
<summary>How the fixture works and how to verify the export</summary>

The [scripted worker](src/fixture.rs) copies a shared table of squares if available. Otherwise it omits the last row. An independent grader checks only the workspace output. Missing output counts as an execution error.

The [runner](src/experiment.rs) gives each trial a fresh workspace and rebuilds shared state from a snapshot. After a failed removal it restores the original bytes. Incomplete or conflicting evidence makes the finding inconclusive.

![Restoration trial passing with both original files present](docs/walkthrough/restored.png)

Press **e** to save `afterimage.json` in the current directory. Compare the restoration trial’s `starting_manifest` with `exposed`. Paths, byte counts and SHA-256 digests should match. The versioned export includes timings and grader explanations, omits raw file contents and never overwrites an existing file.

[Snapshots](src/snapshot.rs) cover only regular files directly in the shared directory. Temporary directories provide no security isolation.

![Keyboard shortcuts for navigation, replays, scrolling and JSON export](docs/walkthrough/help.png)

</details>

## Watch the investigation

[![Animated walkthrough from the opening screen through both replays and the conclusion](docs/walkthrough/demo.gif)](docs/walkthrough/demo.mp4)

[Watch the 24-second video (MP4)](docs/walkthrough/demo.mp4)
