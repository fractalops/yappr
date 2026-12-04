//! Yappr command line entry point.

mod cli;

use std::io;

/// Stack for the thread that runs the command. The Windows main thread gets
/// 1 MiB, which a debug build overflows while parsing arguments and driving
/// the command's future.
const STACK_SIZE: usize = 8 * 1024 * 1024;

fn main() {
    let worker = std::thread::Builder::new()
        .name("yappr-main".into())
        .stack_size(STACK_SIZE)
        .spawn(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("start the tokio runtime")
                .block_on(run())
        })
        .expect("spawn the main thread");
    // run() always calls process::exit; reaching here means it panicked.
    let _ = worker.join();
    std::process::exit(101);
}

async fn run() {
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    // Pairing may leave a blocking stdin read pending. Exit explicitly so
    // runtime shutdown does not wait for that read.
    match cli::run().await {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            let code = cli::exit_code(&e);
            if code != 0 {
                eprintln!("error: {}", cli::shown(&e));
            }
            std::process::exit(code)
        }
    }
}
