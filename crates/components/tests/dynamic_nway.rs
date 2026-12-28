use simulation_computer_components::{
    Component,
    adder::LookAheadCarryAdderN,
    decoder::DecoderN,
    encoder::{EncoderN, PriorityEncoderN},
};

#[test]
fn look_ahead_adder_constructor_is_public() {
    let mut adder = LookAheadCarryAdderN::new(1);
    adder.input(&vec![false, true, true]);

    assert_eq!(adder.output(), vec![false, true]);
}

#[test]
fn generic_decoder_and_encoders_are_public() {
    let mut decoder = DecoderN::new(2);
    decoder.input(&vec![true, false]);
    assert_eq!(decoder.output(), vec![false, true, false, false]);

    let mut encoder = EncoderN::new(3);
    encoder.input(&vec![false, true, false]);
    assert_eq!(encoder.output(), vec![true, false]);

    let mut priority = PriorityEncoderN::new(4);
    priority.input(&vec![true, false, true, false]);
    assert_eq!(priority.output(), vec![false, true, true]);
}
