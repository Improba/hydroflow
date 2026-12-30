use hydroflow_app::Application;
use std::{env, io, path::PathBuf};

#[tokio::main(worker_threads = 2)]
async fn main() -> io::Result<()> {
    let usage = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: hydroflow-server --root PATH [--port PORT] [--studio-dir DIST [--terrain-cache PATH]]",
        )
    };
    let mut args = env::args_os().skip(1);
    let mut root = None;
    let mut port = None;
    let mut studio = None;
    let mut terrain_cache = None;
    while let Some(flag) = args.next() {
        match flag.to_str() {
            Some("--root") if root.is_none() => {
                root = Some(PathBuf::from(args.next().ok_or_else(usage)?))
            }
            Some("--port") if port.is_none() => {
                port = Some(
                    args.next()
                        .and_then(|s| s.to_str()?.parse().ok())
                        .ok_or_else(usage)?,
                )
            }
            Some("--studio-dir") if studio.is_none() => {
                studio = Some(PathBuf::from(args.next().ok_or_else(usage)?))
            }
            Some("--terrain-cache") if terrain_cache.is_none() => {
                terrain_cache = Some(PathBuf::from(args.next().ok_or_else(usage)?))
            }
            _ => return Err(usage()),
        }
    }
    if terrain_cache.is_some() && studio.is_none() {
        return Err(usage());
    }
    let app = Application::local(&root.ok_or_else(usage)?).map_err(io::Error::other)?;
    let _shutdown = app.campaign_shutdown()?;
    hydroflow_server::serve_with_studio_cache(app, port.unwrap_or(0), studio, terrain_cache).await
}
