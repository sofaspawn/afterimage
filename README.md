# Afterimage

**Did the task pass because an earlier run left the answer behind?**

Afterimage is a terminal app for testing that question. In this synthetic demo, removing `lookup.csv` turns a pass into a failure. Restoring the exact bytes brings the pass back. Removing `run.log` changes nothing.

![Afterimage running the five trials, replaying both removals and showing the conclusion](docs/demo/afterimage.gif)

[Watch the 24-second demo (MP4)](docs/demo/afterimage.mp4) · [Passing run](docs/demo/exposed.png) · [Failed replay](docs/demo/removed.png)

## Try it

From the repository root with stable Rust installed, build and launch the binary.

```sh
cargo build --release --locked
./target/release/afterimage
```

1. Press **Enter** to run the trials, then **Enter** again to inspect the files.
2. Select `lookup.csv` with **↑/↓** or **j/k** and press **r** to rerun without it.
3. Press **Enter**, select `run.log`, and press **r**. Compare the two replays with **c**.

**e** exports to `afterimage.json` without overwriting it. **?** opens help, **Esc** goes back, and **q** quits.

## Why it passes

Task A saves a table of squares and a log. Task B copies the table if it exists. Otherwise its deliberately flawed script misses the last row. An independent grader checks only B’s output. Each trial gets a fresh workspace.

The demo runs offline without credentials. It tracks only regular files in the shared directory. Temporary directories provide no security isolation, and this example tells us nothing about how often this happens in real benchmarks.
