fn main() -> std::io::Result<()> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/contracts/openapi.json");
    std::fs::write(path, hydroflow_server::openapi::encoded())
}
