//! Independent reader for the small D2 hydraulic export fixture.
use std::{env, error::Error, io::Write, path::PathBuf, sync::Arc};

use zarrs::{array::Array, filesystem::FilesystemStore};

fn main() -> Result<(), Box<dyn Error>> {
    let path = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("expected exported field root")?,
    );
    let store = Arc::new(FilesystemStore::new(path)?);
    let mut output = std::io::BufWriter::new(std::io::stdout().lock());
    for name in ["depth", "velocity_east", "velocity_north"] {
        let grid = Array::open(store.clone(), &format!("/{name}"))?;
        assert_eq!(grid.shape(), &[3, 48, 48]);
        let values: Vec<f64> = grid.retrieve_array_subset(&grid.subset_all())?;
        assert_eq!(values.len(), 3 * 48 * 48);
        for value in values {
            output.write_all(&value.to_le_bytes())?;
        }
    }
    output.flush()?;
    Ok(())
}
