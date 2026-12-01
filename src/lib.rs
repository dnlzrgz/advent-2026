use std::{fs, path::PathBuf};

/// Reads the puzzle input for `day` from `inputs/dayNN.txt`.
/// Inputs are not committed (see `.gitignore`).
pub fn read_input(day: u8) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"));

    fs::read_to_string(&path).unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()))
}
