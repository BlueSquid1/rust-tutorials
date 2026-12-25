use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration,
};

fn communicate_with_channels() {
    let (tx1, rx) = mpsc::channel();
    let tx2 = tx1.clone();

    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];

        for val in vals {
            // Notice how send() takes ownership of val so it can't be used again.
            tx1.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    thread::spawn(move || {
        let vals = vec![
            String::from("more"),
            String::from("messages"),
            String::from("for"),
            String::from("you"),
        ];

        for val in vals {
            // Notice how send() takes ownership of val so it can't be used again.
            tx2.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    for msg in rx {
        println!("{}", msg);
    }
}

fn count_with_threads() {
    // Arc = Atomic Refernce Counter = thread safe version of Rc
    // Note Mutex has interior mutability so it does the mutability borrowing
    // checking at runtime.
    let counter = Arc::new(Mutex::new(0));
    let mut handlers = Vec::new();

    for _ in 0..11 {
        let thread_counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut count = thread_counter.lock().expect("lock is needed");
            *count += 1;
        });
        handlers.push(handle);
    }

    for handle in handlers {
        handle.join().expect("thread shouldn't panic");
    }

    println!("{}", counter.lock().unwrap());
}

fn main() {
    // Two main ways to handle memory between threads
    // mutex locks around the memory you want to share
    count_with_threads();

    // Or have 1 thread act as a dedicated server
    // can't have multi-threading problems if there
    // is only 1 thread managing the memory.
    // Note: this explain shows multiple senders
    // so it's clear that's possible as well.
    communicate_with_channels();
}
