use std::collections::HashMap;
use std::hash::Hasher;

struct FunctionCache<I, O> {
    data: HashMap<I, O>,
    func: Box<dyn Fn(I) -> O>,
}

// Multiple traits are implemented with the '+'
impl<I: std::cmp::Eq + std::hash::Hash + std::marker::Copy, O: std::marker::Copy>
    FunctionCache<I, O>
{
    fn new(func: Box<dyn Fn(I) -> O>) -> Self {
        return Self {
            data: HashMap::new(),
            func: func,
        };
    }

    fn call(&mut self, inputs: I) -> O {
        // Check for cache hit
        if let Some(cache_output) = self.data.get(&inputs).copied() {
            println!("HIT!");
            return cache_output;
        }
        println!("miss");

        let output = (self.func)(inputs.clone());
        self.data.insert(inputs, output);
        return output;
    }
}

#[derive(Clone, Copy)]
struct InputArgs {
    num1: i32,
    num2: i32,
}

impl std::cmp::Eq for InputArgs {}

impl std::cmp::PartialEq for InputArgs {
    fn eq(&self, other: &Self) -> bool {
        return self.num1 == other.num1 && self.num2 == other.num2;
    }
}

impl std::hash::Hash for InputArgs {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.num1.hash(state);
        self.num2.hash(state);
    }
}

fn slow_function(inputs: InputArgs) -> i32 {
    let mut sum = 0;
    for y in 0..inputs.num1 {
        for x in 0..inputs.num2 {
            sum += 1;
        }
    }
    return sum;
}

fn main() {
    // second approach - use generics. Can add traits to ensure all items meet a standard interface
    let mut cache = FunctionCache::new(Box::new(|x: InputArgs| -> i32 {
        return slow_function(x);
    }));
    let output = cache.call(InputArgs { num1: 5, num2: 6 });
    println!("{output}");
    let output = cache.call(InputArgs { num1: 5, num2: 7 });
    println!("{output}");
    let output = cache.call(InputArgs { num1: 5, num2: 6 });
    println!("{output}");
}
