use restaurant_customers::{
    max_customers_sweep,
    max_customers_two_pointers,
};

#[test]
fn test_example_input() {
    let customers = vec![(5, 8), (2, 4), (3, 9)];

    assert_eq!(max_customers_sweep(&customers), 2);
    assert_eq!(max_customers_two_pointers(&customers), 2);
}

#[test]
fn test_single_customer() {
    let customers = vec![(1, 5)];

    assert_eq!(max_customers_sweep(&customers), 1);
    assert_eq!(max_customers_two_pointers(&customers), 1);
}

#[test]
fn test_customers_do_not_overlap() {
    let customers = vec![(1, 2), (3, 4), (5, 6)];

    assert_eq!(max_customers_sweep(&customers), 1);
    assert_eq!(max_customers_two_pointers(&customers), 1);
}

#[test]
fn test_all_customers_overlap() {
    let customers = vec![(1, 10), (2, 9), (3, 8)];

    assert_eq!(max_customers_sweep(&customers), 3);
    assert_eq!(max_customers_two_pointers(&customers), 3);
}

#[test]
fn test_unsorted_input() {
    let customers = vec![(5, 8), (1, 6), (2, 7), (9, 10)];

    assert_eq!(max_customers_sweep(&customers), 3);
    assert_eq!(max_customers_two_pointers(&customers), 3);
}

#[test]
fn test_both_algorithms_agree() {
    let customers = vec![
        (2, 5),
        (1, 4),
        (6, 9),
        (3, 8),
        (10, 12),
    ];

    assert_eq!(
        max_customers_sweep(&customers),
        max_customers_two_pointers(&customers)
    );
}