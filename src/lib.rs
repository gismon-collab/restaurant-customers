// Algorithm 1: Sorting + Sweep Line

pub fn max_customers_sweep(customers: &[(u64, u64)]) -> usize {
    let mut events = Vec::new();

    for &(arrival, leaving) in customers {
        events.push((arrival, 1));
        events.push((leaving, -1));
    }

    events.sort_by_key(|event| event.0);

    let mut current = 0;
    let mut maximum = 0;

    for (_, change) in events {
        if change == 1 {
            current += 1;
            maximum = maximum.max(current);
        } else {
            current -= 1;
        }
    }

    maximum
}
// Algorithm 2: Two Pointers

pub fn max_customers_two_pointers(customers: &[(u64, u64)]) -> usize {
    let mut arrivals: Vec<u64> =
        customers.iter().map(|customer| customer.0).collect();

    let mut departures: Vec<u64> =
        customers.iter().map(|customer| customer.1).collect();

    arrivals.sort_unstable();
    departures.sort_unstable();

    let mut arrival_index = 0;
    let mut departure_index = 0;

    let mut current = 0;
    let mut maximum = 0;

    while arrival_index < arrivals.len() {
        if arrivals[arrival_index] < departures[departure_index] {
            current += 1;
            maximum = maximum.max(current);
            arrival_index += 1;
        } else {
            current -= 1;
            departure_index += 1;
        }
    }

    maximum
}