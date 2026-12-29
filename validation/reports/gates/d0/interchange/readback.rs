//! Separate interoperability trial. No HydroFlow crate is linked.
use std::{env, error::Error, path::PathBuf, sync::Arc};
use zarrs::array::{Array, ArrayBuilder, codec::GzipCodec, data_type};
use zarrs::filesystem::FilesystemStore;

fn main() -> Result<(), Box<dyn Error>> {
    let source = PathBuf::from(env::args_os().nth(1).ok_or("supply the fields directory")?);
    let output = PathBuf::from(
        env::args_os()
            .nth(2)
            .ok_or("supply a new output directory")?,
    );
    std::fs::create_dir(&output)?;
    let store = Arc::new(FilesystemStore::new(source)?);
    let other = Arc::new(FilesystemStore::new(&output)?);
    zarrs::group::GroupBuilder::new()
        .build(other.clone(), "/")?
        .store_metadata()?;
    let mut matched = 0;
    for (variable, name) in [
        "dummy_signal",
        "dummy_east_component",
        "dummy_north_component",
    ]
    .into_iter()
    .enumerate()
    {
        let path = format!("/{name}");
        let grid = Array::open(store.clone(), &path)?;
        assert_eq!(grid.shape(), &[2, 600, 400]);
        let actual: Vec<f32> = grid.retrieve_array_subset(&grid.subset_all())?;
        assert_eq!(actual.len(), 480_000);
        // Binary fractions with a distinct offset for each time and variable.
        for (index, value) in actual.iter().enumerate() {
            let frame = index / 240_000;
            let position = index % 240_000;
            let code = (1 + frame * 3 + variable) * 250_000 + position;
            assert_eq!(
                value.to_bits(),
                (code as f32 / 16.0).to_bits(),
                "{name}[{index}]"
            );
        }
        let rewritten = ArrayBuilder::new(
            vec![2, 600, 400],
            vec![1, 600, 400],
            data_type::float32(),
            f32::NAN,
        )
        .bytes_to_bytes_codecs(vec![Arc::new(GzipCodec::new(6)?)])
        .dimension_names(["time", "y", "x"].into())
        .build(other.clone(), &path)?;
        rewritten.store_metadata()?;
        for (time, chunk) in actual.chunks_exact(240_000).enumerate() {
            rewritten.store_chunk(&[time as u64, 0, 0], chunk)?;
        }
        let check = Array::open(other.clone(), &path)?;
        let reread: Vec<f32> = check.retrieve_array_subset(&check.subset_all())?;
        assert!(
            actual
                .iter()
                .map(|x| x.to_bits())
                .eq(reread.iter().map(|x| x.to_bits()))
        );
        matched += actual.len();
    }
    // Withhold one chunk from the new comparison store only.
    let chunk = output.join("dummy_signal/c/0/0/0");
    let held = output.join("held");
    std::fs::rename(&chunk, &held)?;
    let check = Array::open(other, "/dummy_signal")?;
    let filled: Vec<f32> = check.retrieve_chunk(&[0, 0, 0])?;
    std::fs::rename(held, chunk)?;
    assert_eq!(filled.len(), 240_000);
    assert!(filled.iter().all(|value| value.is_nan()));
    println!("Missing chunk produced {} fill values", filled.len());
    println!(
        "zarrs read and rewrote {matched} exact f32 values, {} bytes",
        matched * 4
    );
    Ok(())
}
