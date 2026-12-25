use bytes::Bytes;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

// avoid using use tokio::sync::Mutex; as it a slower version of Mutex
// as it implements the Send trait.
use tokio::net::{TcpListener, TcpStream};

use mini_redis::{Command, Connection, Frame};

#[tokio::main]
async fn main() {
    let kv = Arc::new(Mutex::new(HashMap::new()));
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();
    println!("listening");

    loop {
        let (socket, _) = listener.accept().await.unwrap();
        tokio::spawn(handle_session(socket, kv.clone()));
    }
}

async fn handle_session(socket: TcpStream, kv: Arc<Mutex<HashMap<String, Bytes>>>) {
    println!("new session");
    let mut connection = Connection::new(socket);
    while let Some(frame) = connection.read_frame().await.unwrap() {
        let Ok(command) = Command::from_frame(frame) else {
            println!("failed to parse frame");
            continue;
        };
        let response = match command {
            Command::Get(get) => {
                println!("get request");
                if let Some(value) = kv.lock().unwrap().get(get.key()) {
                    Frame::Bulk(value.clone().into())
                } else {
                    Frame::Null
                }
            }
            Command::Set(set) => {
                println!("set request");
                kv.lock()
                    .unwrap()
                    .insert(set.key().to_string(), set.value().clone());
                Frame::Simple("OK".to_string())
            }
            cmd => panic!("unimplemented {:?}", cmd),
        };

        connection.write_frame(&response).await.unwrap();
    }
    println!("closed session");
}
