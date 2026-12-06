use std::{
    cell::RefCell,
    fmt::Display,
    rc::{Rc, Weak},
};

// Box<T> = std::unique_ptr<T>
// Rc<T> = std::shared_ptr<T>
// wrapping something in a RefCell<T> allows you disable the borrower checker at compile time
// and move the checks to runtime if you know your code won't cause a data race condition.

// Rc<T> almost always needs to be wrapped in RefCell<T> otherwise the borrow checker will only all
// multiple read only copies of T.

struct Node<T> {
    val: T,
    // can get away with children: Vec<Box<Node<T>>> if we don't need a parent member variable.
    // Adding the parent member variable means we need to make a weak smart pointer which requires a
    // Rc source. And to prevent the borrow checker from complaining we need to wrap this in a RefCell.
    // Hence why the children type is so messy.
    children: RefCell<Vec<Rc<Node<T>>>>,
    parent: RefCell<Weak<Node<T>>>,
}

impl<T> Node<T> {
    // Check like C++, we return a shared pointer so the callee doesn't need to worry about
    // memory management.
    fn new(val: T) -> Rc<Self> {
        Rc::new(Self {
            val: val,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    // Notice how it takes in a mutable borrow of a shared pointer.
    // This is so we can create a weak pointer from it.
    // we actually don't need to make self mut however it enforces that the
    // callee mark the node and mutable if they add to it.
    fn add_child(self: &mut Rc<Self>, node: Rc<Node<T>>) {
        *node.parent.borrow_mut() = Rc::downgrade(self);
        self.children.borrow_mut().push(node);
    }
}
impl<T: Display> Display for Node<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} and children: [", self.val)?;
        for child in self.children.borrow().iter() {
            write!(f, "{}, ", child.val)?;
        }
        writeln!(f, "]")?;
        return Ok(());
    }
}

fn main() {
    let leaf1 = Node::new(1);
    let leaf2 = Node::new(2);

    let mut trunk1 = Node::new(10);
    let mut trunk2 = Node::new(20);

    trunk1.add_child(leaf1);
    trunk1.add_child(leaf2);
    trunk2.add_child(Rc::clone(&trunk1));

    println!("trunk1 {}", trunk1);
    println!("trunk2 {}", trunk2);
}
