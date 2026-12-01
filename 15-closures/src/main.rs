use std::thread;

// Closures will automatically implement 1, 2 or 3 of the following traits in an additive fashion.
// FnOnce() - can only be called once because they move ownership of captured values from their callee environment.
// FnMut() - are allowed to mutate captured values from their callee environment.
// Fn() - closures that only use immutable references or no references to their callee environment.

fn call_multiple_times<F>(mut f: F, num: usize)
where
    F: FnMut(),
{
    for i in 0..num {
        println!("loop: {i}");
        f();
    }
}

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let mut my_list = vec![1, 2, 3];
    // Three ways to capture values from their environment
    // 1. immutable reference
    let reference_closure = || println!("{:?}", my_list);
    reference_closure();

    call_multiple_times(reference_closure, 3);

    // 2. mutable reference
    let mut mut_reference_closure = || {
        my_list.push(4);
        println!("{:?}", my_list)
    };
    mut_reference_closure();
    call_multiple_times(mut_reference_closure, 3);

    // 3. move ownership
    let move_closure = move || println!("From thread: {my_list:?}");

    // particularly useful if you want a new thread to own the values data.
    thread::spawn(move_closure).join().unwrap();

    // Can also parse arguments and specify the variable types
    let calc_size = |r: &Rectangle| -> u32 { return r.height * r.width };

    let mut rects = [
        Rectangle {
            width: 10,
            height: 1,
        },
        Rectangle {
            width: 3,
            height: 5,
        },
        Rectangle {
            width: 7,
            height: 12,
        },
    ];

    rects.sort_by_key(calc_size);
    println!("sorted rects are: {:?}", rects);
}
