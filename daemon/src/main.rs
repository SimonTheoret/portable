use daemon::daemon_server::{Daemon, DaemonServer};
pub mod daemon {
    tonic::include_proto!("interface");
}

#[derive(Debug)]
struct DaemonService;

fn main() {
    println!("Hello, world!");
}
