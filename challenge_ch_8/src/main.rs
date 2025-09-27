use std::collections::HashMap;

use rand::Rng;

/// Given a list of integers, use a vector and return
/// the median (when sorted, the value in the middle position) and
/// mode (the value that occurs most often; a hash map will be helpful here)
/// of the list.
fn median_and_mode() {
    // Create a vector with a list of integers.
    let mut vals = Vec::new();
    let mut random = rand::thread_rng();
    for _i in 1..=10 {
        vals.push(random.gen_range(1..=10));
    }
    // for i in vals {
    //     println!("{i}")
    // }

    // Sort

    // Report median (middlest).

    // Count frequency per number.

    // Report mode (most common).
}

fn main() {
    median_and_mode();
}
