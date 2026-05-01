//! Weapon control interface
//!
//! This module provides an abstraction for controlling the robot's weapon.
//! For MVP, this is a mock implementation. In production, this would interface
//! with actual weapon actuators (servo, ESC, relay, etc.).

use anyhow::Result;
use tracing::debug;

/// Weapon driver interface
pub trait WeaponDriver {
    /// Set weapon power (0-255)
    fn set_power(&mut self, power: u8) -> Result<()>;

    /// Stop weapon immediately
    fn stop(&mut self) -> Result<()>;
}

/// Mock weapon driver for development/testing
pub struct MockWeaponDriver {
    power: u8,
}

impl MockWeaponDriver {
    pub fn new() -> Self {
        Self { power: 0 }
    }
}

impl Default for MockWeaponDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl WeaponDriver for MockWeaponDriver {
    fn set_power(&mut self, power: u8) -> Result<()> {
        self.power = power;
        debug!("Weapon power set to {}", power);
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        self.power = 0;
        debug!("Weapon stopped");
        Ok(())
    }
}

/// ESC weapon driver for spinner weapons (placeholder)
pub struct EscWeaponDriver {
    esc_pin: u8,
}

impl EscWeaponDriver {
    pub fn new(esc_pin: u8) -> Self {
        Self { esc_pin }
    }
}

impl WeaponDriver for EscWeaponDriver {
    fn set_power(&mut self, power: u8) -> Result<()> {
        // TODO: Implement actual ESC control via PWM
        debug!("ESC on pin {} set to {}", self.esc_pin, power);
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        self.set_power(0)?;
        Ok(())
    }
}
