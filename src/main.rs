use std::io::{self, Read};
use restaurant_customers::max_customers_two_pointers;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut values = input.split_whitespace();

    let n: usize = values.next().unwrap().parse().unwrap();

    let mut customers = Vec::with_capacity(n);

    for _ in 0..n {
        let arrival: u64 = values.next().unwrap().parse().unwrap();
        let leaving: u64 = values.next().unwrap().parse().unwrap();

        customers.push((arrival, leaving));
    }

    let result = max_customers_two_pointers(&customers);

    println!("{}", result);
}