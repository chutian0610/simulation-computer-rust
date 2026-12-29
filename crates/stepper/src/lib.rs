use simulation_computer_circuit::{ANDGate, NOTGate, Wire};
use simulation_computer_components::{memory_bit::MemoryBit, Component};

const N_CHAIN_BITS: usize = 12;

/// Seven-step sequencer built from a chain of book-style memory bits.
///
/// The chain advances one memory bit per clock half-cycle. Even memory bits
/// are set by `NOT(clk)`, odd memory bits by `clk`; the step outputs are the
/// windows between every other pair of chain bits.
#[derive(Debug, Clone)]
pub struct Stepper {
    bits: Vec<MemoryBit>,
    input_clk: bool,
    input_reset: bool,
    clock_level: bool,
    not_gates: [NOTGate; 6],
    and_gates: [ANDGate; 5],
    outputs: [Wire; Self::N_STEPS],
}

impl Stepper {
    pub const N_STEPS: usize = 7;

    pub fn new() -> Self {
        let mut stepper = Self {
            bits: (0..N_CHAIN_BITS).map(|_| MemoryBit::new()).collect(),
            input_clk: false,
            input_reset: false,
            clock_level: false,
            not_gates: std::array::from_fn(|_| NOTGate::default()),
            and_gates: std::array::from_fn(|_| ANDGate::default()),
            outputs: [Wire::default(); Self::N_STEPS],
        };
        stepper.refresh_outputs();
        stepper
    }

    /// Advance through one complete clock cycle.
    pub fn tick(&mut self) {
        if self.current_step() == 7 {
            self.reset();
            return;
        }

        self.advance_phase(self.clock_level);
        self.clock_level = !self.clock_level;
        self.advance_phase(self.clock_level);
        self.clock_level = !self.clock_level;
        self.input_clk = self.clock_level;
    }

    /// Reset the memory-bit chain to the first step.
    pub fn reset(&mut self) {
        let mut previous = false;
        for bit in &mut self.bits {
            bit.input(&vec![previous, true]);
            previous = bit.output()[0];
        }
        for bit in &mut self.bits {
            bit.input(&vec![false, false]);
        }

        self.clock_level = false;
        self.input_clk = false;
        self.input_reset = false;
        self.refresh_outputs();
    }

    /// Return the currently active step, numbered from 1 to 7.
    pub fn current_step(&self) -> usize {
        self.outputs
            .iter()
            .position(|output| output.output())
            .map(|position| position + 1)
            .unwrap_or(1)
    }

    pub fn is_active(&self, step: usize) -> bool {
        self.current_step() == step
    }

    fn advance_phase(&mut self, clk: bool) {
        let mut previous = true;
        for (index, bit) in self.bits.iter_mut().enumerate() {
            let set = if index % 2 == 0 { !clk } else { clk };
            bit.input(&vec![previous, set]);
            previous = bit.output()[0];
        }
        self.refresh_outputs();
    }

    fn refresh_outputs(&mut self) {
        let boundary = |index: usize| self.bits[index].output()[0];

        self.not_gates[0].input(&boundary(1));
        self.outputs[0].input(&self.not_gates[0].output());

        for step in 1..6 {
            self.not_gates[step].input(&boundary(2 * step + 1));
            self.and_gates[step - 1].input(&boundary(2 * step - 1), &self.not_gates[step].output());
            self.outputs[step].input(&self.and_gates[step - 1].output());
        }

        self.outputs[6].input(&boundary(11));
    }
}

impl Default for Stepper {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for Stepper {
    fn get_pin_count(&self) -> (usize, usize) {
        (2, Self::N_STEPS)
    }

    fn set_pin_input(&mut self, position: usize, value: &bool) {
        assert!(position < 2, "position must be less than 2");
        if position == 0 {
            self.input_clk = *value;
        } else {
            self.input_reset = *value;
        }
    }

    fn get_pin_output(&self, position: usize) -> bool {
        assert!(position < Self::N_STEPS, "position must be less than 7");
        self.outputs[position].output()
    }

    fn update_state(&mut self) {
        if self.input_reset {
            self.reset();
            return;
        }

        if self.input_clk != self.clock_level {
            self.advance_phase(self.input_clk);
            self.clock_level = self.input_clk;
        }
    }
}

#[cfg(test)]
mod tests {
    use simulation_computer_components::Component;

    use super::Stepper;

    #[test]
    fn starts_at_step_one() {
        let stepper = Stepper::new();

        assert_eq!(stepper.current_step(), 1);
        assert!(stepper.is_active(1));
    }

    #[test]
    fn advances_one_step_per_clock_cycle() {
        let mut stepper = Stepper::new();

        for expected_step in 2..=7 {
            stepper.tick();
            assert_eq!(stepper.current_step(), expected_step);
        }
    }

    #[test]
    fn step_seven_resets_on_the_next_cycle() {
        let mut stepper = Stepper::new();

        for _ in 0..6 {
            stepper.tick();
        }
        assert_eq!(stepper.current_step(), 7);

        stepper.tick();
        assert_eq!(stepper.current_step(), 1);
    }

    #[test]
    fn reset_clears_the_stepper_chain() {
        let mut stepper = Stepper::new();

        stepper.tick();
        stepper.tick();
        stepper.reset();

        assert_eq!(stepper.current_step(), 1);
        assert!(stepper.is_active(1));
    }

    #[test]
    fn exposes_step_outputs_through_component_pins() {
        let mut stepper = Stepper::new();

        stepper.input(&vec![true, false]);
        stepper.input(&vec![false, false]);
        stepper.input(&vec![true, false]);

        assert_eq!(
            stepper.output(),
            vec![false, true, false, false, false, false, false]
        );
    }
}
