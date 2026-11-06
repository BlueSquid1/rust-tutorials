// Can write integration tests here
// Can create as many files here. Each will be their own crate.

mod common;

#[test]
fn integration_test_1() {
    let setup = common::setup();
    let mut mat1 = setup.0;
    let mat2 = setup.1;

    assert!(*mat1.get_mut(0, 0).unwrap() == 1);
    mat1.add(&mat2);
    assert!(*mat1.get_mut(0, 0).unwrap() == 2);
}
