use simulation_computer_circuit::{ANDGate, NOTGate, ORGate, Potential, Wire};
use simulation_computer_components::Component;

/// A gate-level clock based on the clock circuit in the book.
///
/// The raw clock is the output of a NOT gate whose output is fed back to its
/// input. `clk_d` is a delayed sample of that output. The book's timing
/// signals are then derived as `clk_e = clk OR clk_d` and
/// `clk_s = clk AND clk_d`.
#[derive(Debug, Clone)]
pub struct Clock {
    oscillator: NOTGate,
    clk: Wire,
    clk_d: Wire,
    delay_wire: Wire,
    clk_e_gate: ORGate,
    clk_s_gate: ANDGate,
    oscillator_phase: bool,
    tick_count: u64,
}

impl Clock {
    pub fn new() -> Self {
        Self {
            oscillator: NOTGate::default(),
            clk: Wire::default(),
            clk_d: Wire::default(),
            delay_wire: Wire::default(),
            clk_e_gate: ORGate::default(),
            clk_s_gate: ANDGate::default(),
            oscillator_phase: false,
            tick_count: 0,
        }
    }

    /// Advance one discrete propagation phase.
    ///
    /// The raw oscillator changes every second propagation phase. This gives
    /// the simulated delay wire one phase to catch up, producing the overlap
    /// required by the OR/AND timing gates.
    pub fn tick(&mut self) {
        self.oscillator_phase = !self.oscillator_phase;
        if !self.oscillator_phase {
            self.oscillator.input(&self.clk.output());
            self.clk.input(&self.oscillator.output());
        }

        let delayed = self.delay_wire.output();
        self.clk_d.input(&delayed);
        self.delay_wire.input(&self.clk.output());

        self.clk_e_gate
            .input(&self.clk.output(), &self.clk_d.output());
        self.clk_s_gate
            .input(&self.clk.output(), &self.clk_d.output());
        self.tick_count += 1;
    }

    /// Advance one complete raw-clock period (four propagation phases).
    pub fn cycle(&mut self) {
        for _ in 0..4 {
            self.tick();
        }
    }

    pub fn clk(&self) -> bool {
        self.clk.output()
    }

    pub fn clk_e(&self) -> bool {
        self.clk_e_gate.output()
    }

    pub fn clk_s(&self) -> bool {
        self.clk_s_gate.output()
    }

    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for Clock {
    fn get_pin_count(&self) -> (usize, usize) {
        (0, 3)
    }

    fn set_pin_input(&mut self, _position: usize, _value: &Potential) {
        panic!("Clock has no input pins");
    }

    fn get_pin_output(&self, position: usize) -> Potential {
        match position {
            0 => self.clk(),
            1 => self.clk_e(),
            2 => self.clk_s(),
            _ => panic!("position must be less than 3"),
        }
    }

    fn update_state(&mut self) {
        self.tick();
    }
}

#[cfg(test)]
mod tests {
    use super::Clock;

    #[test]
    fn starts_with_all_clock_signals_low() {
        let clock = Clock::new();

        assert!(!clock.clk());
        assert!(!clock.clk_e());
        assert!(!clock.clk_s());
        assert_eq!(clock.tick_count(), 0);
    }

    #[test]
    fn delayed_clock_generates_enable_and_set_windows() {
        let mut clock = Clock::new();

        clock.tick();
        assert!(!clock.clk());
        assert!(!clock.clk_e());
        assert!(!clock.clk_s());

        clock.tick();
        assert!(clock.clk());
        assert!(clock.clk_e());
        assert!(!clock.clk_s());

        clock.tick();
        assert!(clock.clk());
        assert!(clock.clk_e());
        assert!(clock.clk_s());

        clock.tick();
        assert!(!clock.clk());
        assert!(clock.clk_e());
        assert!(!clock.clk_s());

        clock.tick();
        assert!(!clock.clk());
        assert!(!clock.clk_e());
        assert!(!clock.clk_s());
    }

    #[test]
    fn cycle_advances_one_raw_clock_period() {
        let mut clock = Clock::new();

        clock.cycle();

        assert!(!clock.clk());
        assert_eq!(clock.tick_count(), 4);
    }
}
