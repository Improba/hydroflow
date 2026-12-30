use std::{env, io, path::PathBuf};

use hydroflow_app::Application;
use hydroflow_mcp::{HydroTools, serve_stdio};

#[tokio::main(worker_threads = 2)]
async fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let root = match (args.next(), args.next(), args.next()) {
        (Some(flag), Some(root), None) if flag == "--root" => PathBuf::from(root),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: hydroflow-mcp --root PATH",
            ));
        }
    };
    let app = Application::local(&root).map_err(io::Error::other)?;
    let _shutdown = app.campaign_shutdown()?;
    serve_stdio(HydroTools::new(app)).await
}
