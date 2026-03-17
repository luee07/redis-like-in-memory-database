use tokio::{io::{AsyncWriteExt, AsyncBufReadExt, BufReader}, net::TcpListener};
use socket2::{Socket, Domain, Type};
use std::net::SocketAddr;

use crate::{command::{self, command_parser}, database::db::Database};

pub async fn create_server(address: &str) {
    let addr: SocketAddr = address.parse().expect("Invalid address");
    let socket = Socket::new(Domain::for_address(addr), Type::STREAM, None).expect("Failed to create socket");
    socket.set_reuse_address(true).expect("set_reuse_address failed");
    socket.bind(&addr.into()).expect("bind failed");
    socket.listen(1024).expect("listen failed");
    socket.set_nonblocking(true).expect("set_nonblocking failed");
    let listener = TcpListener::from_std(socket.into()).expect("Failed to create TcpListener");
    let db = Database::new();

    loop {
        let (socket, _) = listener.accept().await.unwrap();
        let db = db.clone();

        tokio::spawn(async move {
            let (reader, mut writer) = tokio::io::split(socket);
            let mut reader = BufReader::new(reader);
            let mut buffer = String::new();

            while reader.read_line(&mut buffer).await.unwrap() > 0 {
                let response = command_parser(&db, buffer.trim())
                    .await
                    .unwrap_or_else(|e| format!("-ERR {}\r\n", e));
                writer.write_all(response.as_bytes()).await.unwrap();
                buffer.clear();
            }
        });
    }
}
