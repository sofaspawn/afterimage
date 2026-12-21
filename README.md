# Afterimage

**Did the task pass because an earlier run left the answer behind?**

Afterimage is a terminal app for testing that question one file at a time. In this synthetic demo, removing `lookup.csv` turns a pass into a failure. Restoring it brings the pass back. Removing `run.log` has no effect.

![Afterimage’s trial catalog showing the grades, shared files and two manual reruns](docs/catalog/afterimage.gif)

[24-second video](docs/catalog/afterimage.mp4) · [Passing run](docs/catalog/exposed.png) · [Failed replay](docs/catalog/removed.png)

## Try it

With stable Rust installed, run these commands from the project root. The demo runs offline without credentials.

```sh
cargo build --release --locked
./target/release/afterimage
```

1. **Trials** — Press **Enter** to run. Select a trial with **↑/↓** or **j/k** to see its grade, explanation and shared files.
2. **Files** — Press **Enter**, select `lookup.csv`, then press **r** to rerun without it. Repeat with `run.log` to compare.
3. **Conclusion** — Press **c** to see which file the evidence implicates.

**Tab** switches views. **e** exports JSON. **?** opens help, **Esc** goes back and **q** quits.

<details>
<summary>How the experiment works and how to verify it</summary>

The [Rust fixture](src/fixture.rs) gives Task A four numbers to square. It saves the table and a log. Task B copies the table if available. Otherwise its deliberately flawed script misses the last row. The grader checks only B’s output against four expected rows.

The [runner](src/experiment.rs) creates a fresh workspace for each trial. It compares empty and exposed shared state, removes each added file independently, then restores the original bytes after a failing removal. Missing output is an execution error. Incomplete or contradictory evidence makes the finding inconclusive.

To verify restoration, press **e** and compare the restored trial’s `starting_manifest` with `exposed` in `afterimage.json`. Paths, byte counts and SHA-256 digests should match. The export omits file contents and never overwrites an existing file.

[Snapshots](src/snapshot.rs) cover only regular files directly in the shared directory. Temporary directories provide no security isolation. This synthetic result says nothing about how often real benchmarks are affected.

</details>
