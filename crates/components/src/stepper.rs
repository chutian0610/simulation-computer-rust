/// Stepper: a 7-step state machine that advances one step per clock cycle.
///
/// In the book, the stepper is built from a chain of memory bits. Step 1
/// turns on first, then step 2, etc. When step 7 is reached, the stepper
/// resets back to step 1. An external reset signal can also force it back
/// to step 1 at any time.
#[derive(Debug, Clone)]
pub struct Stepper {
    current_step: usize,
    n_steps: usize,
}

impl Stepper {
    pub const N_STEPS: usize = 7;

    pub fn new() -> Self {
        Self {
            current_step: 1,
            n_steps: Self::N_STEPS,
        }
    }

    /// Advance to the next step. After step 7, wraps back to step 1.
    pub fn tick(&mut self) {
        self.current_step += 1;
        if self.current_step > self.n_steps {
            self.current_step = 1;
        }
    }

    /// Reset the stepper back to step 1.
    pub fn reset(&mut self) {
        self.current_step = 1;
    }

    /// Current active step (1-indexed: 1..7).
    pub fn current_step(&self) -> usize {
        self.current_step
    }

    /// Returns true if the given step number is currently active.
    pub fn is_active(&self, step: usize) -> bool {
        self.current_step == step
    }
}

impl Default for Stepper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stepper_default() {
        let stepper = Stepper::new();
        assert_eq!(stepper.current_step(), 1);
        assert!(stepper.is_active(1));
    }

    #[test]
    fn test_stepper_advances() {
        let mut stepper = Stepper::new();
        for step in 1..=Stepper::N_STEPS {
            assert_eq!(stepper.current_step(), step);
            stepper.tick();
        }
    }

    #[test]
    fn test_stepper_wraps_around() {
        let mut stepper = Stepper::new();
        for _ in 0..Stepper::N_STEPS {
            stepper.tick();
        }
        assert_eq!(stepper.current_step(), 1);
    }

    #[test]
    fn test_stepper_reset() {
        let mut stepper = Stepper::new();
        stepper.tick();
        stepper.tick();
        assert_eq!(stepper.current_step(), 3);
        stepper.reset();
        assert_eq!(stepper.current_step(), 1);
    }
}
