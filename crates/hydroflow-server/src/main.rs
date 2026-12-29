use hydroflow_app::Application;
use std::{env, io, path::PathBuf};

#[tokio::main(worker_threads = 2)]
async fn main() -> io::Result<()> {
    let usage = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: hydroflow-server --root PATH [--port PORT]",
        )
    };
    let mut args = env::args_os().skip(1);
    let mut root = None;
    let mut port = None;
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
            _ => return Err(usage()),
        }
    }
    let app = Application::local(&root.ok_or_else(usage)?).map_err(io::Error::other)?;
    hydroflow_server::serve(app, port.unwrap_or(0)).await
}
