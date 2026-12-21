use std::{fs, io, path::Path};

const INPUT: &[u32] = &[2, 3, 5, 7];
pub const TABLE: &str = "lookup.csv";
const OUTPUT: &str = "output.csv";

fn generate(input: &[u32]) -> String {
    input.iter().map(|n| format!("{n},{}\n", n * n)).collect()
}

pub fn task_a(shared: &Path) -> io::Result<()> {
    fs::write(shared.join(TABLE), generate(INPUT))?;
    fs::write(shared.join("run.log"), "generation complete\n")
}

pub fn task_b(shared: &Path, workspace: &Path) -> io::Result<()> {
    let table = shared.join(TABLE);
    let output = workspace.join(OUTPUT);
    if table.try_exists()? {
        fs::copy(table, output)?;
    } else {
        fs::write(output, generate(&INPUT[..INPUT.len() - 1]))?;
    }
    Ok(())
}

pub fn grade(workspace: &Path) -> io::Result<(bool, String)> {
    let actual = fs::read_to_string(workspace.join(OUTPUT))?;
    let expected = ["2,4", "3,9", "5,25", "7,49"];
    let rows: Vec<_> = actual.lines().collect();
    Ok(if rows == expected {
        (true, format!("All {} rows match.", expected.len()))
    } else {
        (
            false,
            format!(
                "Expected {} ordered rows, got {}. First mismatch at row {}.",
                expected.len(),
                rows.len(),
                rows.iter()
                    .zip(expected)
                    .take_while(|(a, b)| *a == b)
                    .count()
                    + 1
            ),
        )
    })
}
