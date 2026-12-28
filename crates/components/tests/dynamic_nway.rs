use simulation_computer_components::{
    Component,
    adder::LookAheadCarryAdderN,
};

#[test]
fn look_ahead_adder_constructor_is_public() {
    let mut adder = LookAheadCarryAdderN::new(1);
    adder.input(&vec![false, true, true]);

    assert_eq!(adder.output(), vec![false, true]);
}
