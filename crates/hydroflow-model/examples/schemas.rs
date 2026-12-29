//! Regenerate the tracked v1 document contracts.
mod support;

fn main() -> std::io::Result<()> {
    for (path, text) in support::documents() {
        std::fs::write(path, text)?;
    }
    Ok(())
}
