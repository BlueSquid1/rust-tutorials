use std::{fmt::Display, rc::Rc};

enum List<T> {
    Nil,
    Cons(T, Rc<List<T>>),
}

fn print_list<T>(head: &List<T>)
where
    T: Display,
{
    let mut cur_item = head;
    while let List::Cons(val, next_item) = cur_item {
        println!("{}", val);
        cur_item = next_item;
    }
    println!("");
}

fn main() {
    let a = Rc::new(List::Cons(5, Rc::new(List::Cons(10, Rc::new(List::Nil)))));
    let b = List::Cons(3, a.clone());
    let c = List::Cons(4, Rc::clone(&a));

    print_list(&a);
    print_list(&b);
    print_list(&c);
}
