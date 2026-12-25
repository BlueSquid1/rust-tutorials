use scraper::Selector;
use tokio::runtime::Runtime;

use std::{thread, time::Duration};
async fn page_title(url: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    println!("downloading website");
    let response_text = reqwest::get(url).await?.text().await?;

    let selector = Selector::parse("title").unwrap();

    scraper::Html::parse_document(&response_text)
        .select(&selector)
        .nth(0)
        .map(|title| title.inner_html())
        .ok_or("failed to find title".into())
}

async fn test1() {
    for i in 1..10 {
        println!("hi number {} from first", i);
        // each async block runs synchronously until the next await.
        // in otherwords only at the next await can the async block be
        // interrupted and switch to another async block.

        // simulate a slow running task.
        thread::sleep(Duration::from_millis(500));

        // If you have a long run async block and are worried it will starve
        // the other async blocks you can run:
        trpl::yield_now().await;
    }
}

async fn test2() {
    for i in 1..10 {
        println!("hi number {} from second", i);

        // notice how this sleep using await which allows the runtime
        // to switch to another async block while it waits.
        trpl::sleep(Duration::from_millis(500)).await;
    }
}

fn main() {
    // Rust doesn't come with a async runtime.
    // a runtime is a library that manages how async code is ran.
    // e.g. how many threads should it use in it's thread pool? How much context switching should occur?
    // are all questions the runtime is responsible for answering.

    // We need to specify which runtime we want like below. Most runtimes also come with a macro
    // so you don't need to remember the syntax below.
    Runtime::new().unwrap().block_on(async {
        println!("start program");
        let title_task = trpl::spawn_task(page_title("https://www.offdev.com.au"));
        println!("can do other work here");

        // Will block on the await as it needs the value to print here
        let title = title_task
            .await
            .expect("spawn_task will succeed")
            .expect("page_title will succeed");
        println!("title is: {title}");

        // Unlike other lanuages. Rust will only run the async code when it is needed.
        // So if the return from an async function is not used then the async function will
        // never be called.

        // the following two calls will be blocking.
        println!("blocking");
        test1().await;
        test2().await;

        // if you want to run them concurrently can do the following:
        println!("joining multiple");
        let fut1 = test1();
        let fut2 = test2();
        trpl::join(fut1, fut2).await;

        println!("task spawning");
        // otherwise you can change it so the async functions are not lazy evaluated with the follow:
        let handle1 = trpl::spawn_task(test1());
        let handle2 = trpl::spawn_task(test2());
        // Note spawn task in tokio is implemented with a green thread which means
        // it's a userland goroutine rather than a heavier new kernel thread.
        // This means you can spawn thousands of tasks.

        // tasks will be running now. Don't need to await for them to run.
        // depending on the runtime configuration they can run in their own thread in the threadpool.
        // so can only share variables that have the 'sync' trait.

        // Can still await the tasks so main thread doesn't exit early.
        handle1.await.unwrap();
        handle2.await.unwrap();
    });
}
