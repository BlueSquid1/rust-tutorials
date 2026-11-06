use std::collections::HashMap;

fn get_median(nums: &Vec<i32>) -> Option<i32> {
    if nums.len() <= 0 {
        return None;
    }

    let mut nums_clone = nums.clone();
    nums_clone.sort();

    let num_size = nums_clone.len();
    if num_size % 2 == 0 {
        // Even
        let middle_index_1 = num_size / 2;
        let middle_index_2 = (num_size / 2) + 1;
        let middle_1 = nums_clone.get(middle_index_1);
        let middle_2 = nums_clone.get(middle_index_2);

        // use "let match" to handle happy path and sad path.
        let avg_middle = match (middle_1, middle_2) {
            (Some(v1), Some(v2)) => Some(v1 + v2),
            _ => None,
        };
        return avg_middle;
    } else {
        // Odd
        let middle_index = num_size / 2;
        return nums_clone.get(middle_index).cloned();
    }
}

fn get_mode(nums: &Vec<i32>) -> Option<i32> {
    if nums.len() <= 0 {
        return None;
    }

    let mut freqs = HashMap::new();

    for num in nums {
        let mut slot = freqs.entry(num.clone()).or_insert(0);
        *slot += 1;
    }

    let mut largestNum = 0;
    let mut largestFreq = 0;
    for (num, freq) in &freqs {
        if *freq > largestFreq {
            largestNum = *num;
            largestFreq = *freq;
        }
    }
    return Some(largestNum);
}

fn main() {
    let nums = vec![5, 8, 3, 9, 2, 9];
    let median = get_median(&nums).unwrap_or(0);
    // If you know a function shouldn't fail then you can use expect() instead of unwrap_or()
    let mode = get_mode(&nums).expect("there should be a mode for the nums list");
    println!("numbers are: {:#?}", nums);
    println!("median is: {median} and mode is: {mode}");

    // let mut x = HashMap::new();

    // let k = String::from("hello");
    // x.insert(k, 5);
    // // objects are moved into the hashmap. So the variable k is no longer valid from this point onwards.

    // let y = x.get("hello").copied().unwrap_or(0);

    // println!("{y}");
}
