mod database;
mod server;
mod command;

use self::server::create_server;

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:9067";
    eprint!("Starting server on {:?}...", address);

    create_server(address).await;
}
