//! Safety features for robot operation

use crate::motor::MotorDriver;
use crate::weapon::WeaponDriver;
use std::time::{Duration, Instant};
use tracing::error;

/// Safety manager that monitors for communication loss and triggers emergency stop
pub struct SafetyManager {
    last_command_time: Instant,
    timeout: Duration,
    max_battery: u8,
    critical_battery: u8,
}

impl SafetyManager {
    /// Create a new safety manager
    ///
    /// # Arguments
    /// * `timeout_ms` - Milliseconds without commands before emergency stop (default: 500ms)
    /// * `critical_battery` - Battery level below which robot shuts down (default: 10%)
    pub fn new(timeout_ms: u64, critical_battery: u8) -> Self {
        Self {
            last_command_time: Instant::now(),
            timeout: Duration::from_millis(timeout_ms),
            max_battery: 100,
            critical_battery,
        }
    }

    /// Create safety manager with defaults (500ms timeout, 10% critical battery)
    pub fn with_defaults() -> Self {
        Self::new(500, 10)
    }

    /// Update last command time (call this when receiving valid commands)
    pub fn feed(&mut self) {
        self.last_command_time = Instant::now();
    }

    /// Check if communication has timed out
    pub fn is_timeout(&self) -> bool {
        self.last_command_time.elapsed() > self.timeout
    }

    /// Check if battery level is critical
    pub fn is_battery_critical(&self, battery: u8) -> bool {
        battery < self.critical_battery
    }

    /// Perform safety check and emergency stop if needed
    ///
    /// Returns true if emergency stop was triggered
    pub fn check_and_stop<M: MotorDriver, W: WeaponDriver>(
        &mut self,
        battery: u8,
        motor: &mut M,
        weapon: &mut W,
    ) -> bool {
        let triggered = if self.is_timeout() {
            error!("Communication timeout! Emergency stop triggered.");
            true
        } else if self.is_battery_critical(battery) {
            error!(
                "Critical battery level {}%! Emergency stop triggered.",
                battery
            );
            true
        } else {
            false
        };

        if triggered {
            let _ = motor.stop();
            let _ = weapon.stop();
        }

        triggered
    }
}

impl Default for SafetyManager {
    fn default() -> Self {
        Self::with_defaults()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timeout_detection() {
        let mut safety = SafetyManager::new(10, 10); // 10ms timeout
        assert!(!safety.is_timeout());
        std::thread::sleep(Duration::from_millis(15));
        assert!(safety.is_timeout());
    }

    #[test]
    fn test_feed_resets_timeout() {
        let mut safety = SafetyManager::new(10, 10);
        std::thread::sleep(Duration::from_millis(5));
        safety.feed();
        assert!(!safety.is_timeout());
    }

    #[test]
    fn test_battery_critical() {
        let safety = SafetyManager::new(100, 20);
        assert!(safety.is_battery_critical(10));
        assert!(safety.is_battery_critical(19));
        assert!(!safety.is_battery_critical(20));
        assert!(!safety.is_battery_critical(50));
    }
}
