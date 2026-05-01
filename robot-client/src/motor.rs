//! Motor control interface
//!
//! This module provides an abstraction for controlling motors.
//! For MVP, this is a mock implementation that logs commands.
//! In production, this would interface with actual motor drivers (PWM, GPIO, etc.).

use anyhow::Result;
use tracing::{debug, info};

/// Motor driver interface
pub trait MotorDriver {
    /// Set left motor speed (-127 to 127)
    fn set_left(&mut self, speed: i8) -> Result<()>;

    /// Set right motor speed (-127 to 127)
    fn set_right(&mut self, speed: i8) -> Result<()>;

    /// Stop both motors immediately
    fn stop(&mut self) -> Result<()>;
}

/// Mock motor driver for development/testing
pub struct MockMotorDriver {
    left_speed: i8,
    right_speed: i8,
}

impl MockMotorDriver {
    pub fn new() -> Self {
        Self {
            left_speed: 0,
            right_speed: 0,
        }
    }
}

impl Default for MockMotorDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl MotorDriver for MockMotorDriver {
    fn set_left(&mut self, speed: i8) -> Result<()> {
        self.left_speed = speed;
        debug!("Left motor set to {}", speed);
        Ok(())
    }

    fn set_right(&mut self, speed: i8) -> Result<()> {
        self.right_speed = speed;
        debug!("Right motor set to {}", speed);
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        self.left_speed = 0;
        self.right_speed = 0;
        info!("Motors stopped (EMERGENCY)");
        Ok(())
    }
}

/// PWM motor driver for production (placeholder)
pub struct PwmMotorDriver {
    // TODO: Add PWM pin references
    left_pwm_pin: u8,
    right_pwm_pin: u8,
}

impl PwmMotorDriver {
    pub fn new(left_pwm_pin: u8, right_pwm_pin: u8) -> Self {
        Self {
            left_pwm_pin,
            right_pwm_pin,
        }
    }
}

impl MotorDriver for PwmMotorDriver {
    fn set_left(&mut self, speed: i8) -> Result<()> {
        // TODO: Implement actual PWM control
        debug!("PWM pin {} set to {}", self.left_pwm_pin, speed);
        Ok(())
    }

    fn set_right(&mut self, speed: i8) -> Result<()> {
        // TODO: Implement actual PWM control
        debug!("PWM pin {} set to {}", self.right_pwm_pin, speed);
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        self.set_left(0)?;
        self.set_right(0)?;
        info!("PWM motors stopped");
        Ok(())
    }
}
