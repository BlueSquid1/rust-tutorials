// because rust doesn't have a "NULL" value. it must ensure all
// it's references are valid for the entire program. The borrow checker
// ensures this at compile time. Just like how compilers check variable
// types at compile time, references in rust are check to ensure their
// lifetime is valid for every time it is used.

// Define a lifetime called 'a
// This doesn't increase the lifetime of the parameters but instead
// tells the borrow checker that the return is valid as long as
// BOTH the input parameters are valid.

// In other works lifetimes describe how long the return value is valid
// relative to the input parameters.
fn longest_str<'a>(string1: &'a str, string2: &'a str) -> &'a str {
    if string1.len() > string2.len() {
        return string1;
    } else {
        return string2;
    }
}

// Or with structs it checks to make sure the struct is at least avaliable for the
// member variable references
struct ImportantExcerpt<'a> {
    quote: &'a str,
}

// Unfortunately, need to repeat lifetime for methods implementations.
impl<'a> ImportantExcerpt<'a> {
    // even if we create a function that doesn't use the reference
    fn add_numbers(a: i32, b: i32) -> i32 {
        return a + b;
    }

    fn print_excerpt(&self) {
        println!("excerpt is: {}", self.quote);
    }
}

fn main() {
    let a: String = String::from("Australia");
    let b = String::from("South Africa");
    let longest_str = longest_str(a.as_str(), b.as_str());
    println!("longest string is: {longest_str}");

    let full_quote = "hello world";

    let part = &full_quote[6..];

    let excerpt = ImportantExcerpt { quote: part };
    excerpt.print_excerpt();
}
