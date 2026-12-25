use bytes::Bytes;
use mini_redis::client;
use tokio::sync::{mpsc, oneshot};

type Error = Box<dyn std::error::Error + Send + Sync>;
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
enum Command {
    Get {
        key: String,
        resp: oneshot::Sender<Result<Option<Bytes>>>,
    },
    Set {
        key: String,
        val: Bytes,
        resp: oneshot::Sender<Result<()>>,
    },
}

#[tokio::main]
async fn main() {
    let (tx1, mut rx) = mpsc::channel(32);

    let h0 = tokio::spawn(async move {
        // Open a connection to the mini-redis address.
        let mut client = client::connect("127.0.0.1:6379").await.unwrap();
        while let Some(command) = rx.recv().await {
            match command {
                Command::Get { key, resp } => {
                    let result = client.get(&key).await;
                    let _ = resp.send(result);
                }
                Command::Set { key, val, resp } => {
                    let result = client.set(&key, val).await;
                    let _ = resp.send(result);
                }
            }
        }
    });

    let tx2 = tx1.clone();

    // Send two commands at the same time
    let h1 = tokio::spawn(async move {
        let (resp_tx, resp_rx) = oneshot::channel();
        tx1.send(Command::Set {
            key: "hello".to_string(),
            val: "world".into(),
            resp: resp_tx,
        })
        .await
        .unwrap();

        let result = resp_rx.await.unwrap();
        result.unwrap();
    });

    let h2 = tokio::spawn(async move {
        let (resp_tx, resp_rx) = oneshot::channel();
        tx2.send(Command::Get {
            key: "hello".to_string(),
            resp: resp_tx,
        })
        .await
        .unwrap();

        let result = resp_rx.await.unwrap();
        println!("{:?}", result);
    });

    h0.await.unwrap();
    h1.await.unwrap();
    h2.await.unwrap();
}
