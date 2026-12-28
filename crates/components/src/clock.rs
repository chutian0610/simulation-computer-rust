/// Clock: generates a regular on/off signal.
///
/// In the book, the clock is built from a NOT gate with its output connected
/// back to its input. For simulation, we model it as a state that alternates
/// on each `tick()` call.
///
/// The book derives two timing signals from the clock:
/// - `clk_e` (clock enable): on for longer than it is off
/// - `clk_s` (clock set): off for longer than it is on
///
/// `clk_e` is used to enable the source register, `clk_s` to set the
/// destination register, ensuring enable happens before set.
#[derive(Debug, Clone)]
pub struct Clock {
    state: bool,
    tick_count: u64,
}

impl Clock {
    pub fn new() -> Self {
        Self {
            state: false,
            tick_count: 0,
        }
    }

    /// Advance the clock by one half-cycle (state toggles).
    pub fn tick(&mut self) {
        self.state = !self.state;
        self.tick_count += 1;
    }

    /// Complete one full cycle (on + off).
    pub fn cycle(&mut self) {
        self.tick();
        self.tick();
    }

    /// The raw clock signal (alternates on each tick).
    pub fn clk(&self) -> bool {
        self.state
    }

    /// Clock enable signal: high during the first half of each cycle.
    pub fn clk_e(&self) -> bool {
        self.state
    }

    /// Clock set signal: high during the second half of each cycle.
    pub fn clk_s(&self) -> bool {
        !self.state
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clock_default() {
        let clock = Clock::new();
        assert!(!clock.clk());
        assert_eq!(clock.tick_count(), 0);
    }

    #[test]
    fn test_clock_toggles() {
        let mut clock = Clock::new();
        assert!(!clock.clk());
        clock.tick();
        assert!(clock.clk());
        clock.tick();
        assert!(!clock.clk());
        assert_eq!(clock.tick_count(), 2);
    }

    #[test]
    fn test_clock_cycle() {
        let mut clock = Clock::new();
        assert!(!clock.clk());
        clock.cycle();
        assert!(!clock.clk());
        assert_eq!(clock.tick_count(), 2);
    }

    #[test]
    fn test_clock_e_and_s() {
        let mut clock = Clock::new();
        assert!(!clock.clk_e());
        assert!(clock.clk_s());
        clock.tick();
        assert!(clock.clk_e());
        assert!(!clock.clk_s());
    }
}
