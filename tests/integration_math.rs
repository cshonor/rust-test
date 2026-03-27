use rust_test_demo::add;

#[test]
fn test_add_integration() {
    assert_eq!(add(40, 2), 42);
}
