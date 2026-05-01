//! Robot Client
//!
//! Runs on the robot hardware, receives commands from the battle server via USB/Serial,
//! and controls motors and weapons. Includes safety features for automatic emergency stop.

mod motor;
mod protocol;
mod safety;
mod weapon;

use anyhow::{Context, Result};
use motor::{MotorDriver, MockMotorDriver};
use protocol::{RobotCommand, RobotStatus};
use safety::SafetyManager;
use serialport::SerialPort;
use std::io::{Read, Write};
use std::time::Duration;
use tracing::{error, info, warn};
use tracing_subscriber;
use weapon::{WeaponDriver, MockWeaponDriver};

/// Robot client configuration
struct Config {
    port_path: String,
    baud_rate: u32,
    robot_id: u8,
    safety_timeout_ms: u64,
    critical_battery: u8,
}

impl Config {
    fn from_args() -> Self {
        let args: Vec<String> = std::env::args().collect();

        Self {
            port_path: args.get(1).cloned().unwrap_or_else(|| {
                // Try to detect available port
                match serialport::available_ports()
                    .ok()
                    .and_then(|ports| ports.first().map(|p| p.port_name.clone()))
                {
                    Some(port) => {
                        warn!("No port specified, using detected port: {}", port);
                        port
                    }
                    None => {
                        panic!("No serial port specified and none detected. Usage: {} <port> [robot_id]", args[0]);
                    }
                }
            }),
            baud_rate: args
                .get(3)
                .and_then(|s| s.parse().ok())
                .unwrap_or(115_200),
            robot_id: args
                .get(2)
                .and_then(|s| s.parse().ok())
                .unwrap_or(1),
            safety_timeout_ms: 500,
            critical_battery: 10,
        }
    }
}

/// Main robot client
struct RobotClient<M: MotorDriver, W: WeaponDriver> {
    config: Config,
    port: Box<dyn SerialPort>,
    motor: M,
    weapon: W,
    safety: SafetyManager,
    battery: u8,
    health: u8,
}

impl<M: MotorDriver, W: WeaponDriver> RobotClient<M, W> {
    fn new(config: Config, port: Box<dyn SerialPort>, motor: M, weapon: W) -> Self {
        let safety = SafetyManager::new(config.safety_timeout_ms, config.critical_battery);

        Self {
            config,
            port,
            motor,
            weapon,
            safety,
            battery: 100,
            health: 100,
        }
    }

    /// Run the robot client main loop
    fn run(&mut self) -> Result<()> {
        info!("Robot client {} starting...", self.config.robot_id);

        // Set non-blocking read with timeout
        self.port
            .set_timeout(Duration::from_millis(100))
            .context("Failed to set serial port timeout")?;

        loop {
            // Read command from server
            match self.read_command() {
                Ok(Some(cmd)) => {
                    if cmd.robot_id == self.config.robot_id || cmd.robot_id == 0xFF {
                        // 0xFF = broadcast to all robots
                        self.handle_command(cmd)?;
                    }
                }
                Ok(None) => {
                    // No data available, continue
                }
                Err(e) => {
                    error!("Error reading command: {}", e);
                }
            }

            // Safety check - emergency stop if needed
            if self.safety.check_and_stop(self.battery, &mut self.motor, &mut self.weapon) {
                // Safety triggered, wait for connection to be restored
                warn!("Safety triggered, waiting for new commands...");
                std::thread::sleep(Duration::from_millis(100));
            }

            // Send status periodically
            if let Err(e) = self.send_status() {
                error!("Error sending status: {}", e);
            }

            // Small sleep to prevent tight loop
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Read a command from the serial port
    fn read_command(&mut self) -> Result<Option<RobotCommand>> {
        let mut buffer = [0u8; RobotCommand::SIZE];

        match self.port.read(&mut buffer) {
            Ok(n) if n == RobotCommand::SIZE => {
                let bytes: [u8; RobotCommand::SIZE] = buffer.try_into().unwrap();
                match RobotCommand::from_bytes(bytes) {
                    Some(cmd) => {
                        info!("Received command: type={}, left={}, right={}, weapon={}",
                              cmd.command_type, cmd.left_motor, cmd.right_motor, cmd.weapon);
                        Ok(Some(cmd))
                    }
                    None => {
                        warn!("Invalid checksum on command");
                        Ok(None)
                    }
                }
            }
            Ok(0) => {
                // Zero bytes read - connection closed
                Ok(None)
            }
            Ok(n) => {
                // Partial read - discard and try again
                warn!("Partial read of {} bytes", n);
                Ok(None)
            }
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
                // Timeout is expected when no data
                Ok(None)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Handle a received command
    fn handle_command(&mut self, cmd: RobotCommand) -> Result<()> {
        // Update safety watchdog
        self.safety.feed();

        match cmd.command_type {
            0 => {
                // Motor command
                self.motor.set_left(cmd.left_motor)?;
                self.motor.set_right(cmd.right_motor)?;
            }
            1 => {
                // Weapon command
                self.weapon.set_power(cmd.weapon)?;
            }
            255 => {
                // Stop command (safety critical)
                warn!("Received STOP command");
                self.motor.stop()?;
                self.weapon.stop()?;
            }
            _ => {
                warn!("Unknown command type: {}", cmd.command_type);
            }
        }

        Ok(())
    }

    /// Send status to server
    fn send_status(&mut self) -> Result<()> {
        let status = RobotStatus::new(
            self.config.robot_id,
            self.battery,
            self.health,
            0, // x - TODO: implement position tracking
            0, // y - TODO: implement position tracking
        );

        let bytes = status.to_bytes();
        self.port
            .write_all(&bytes)
            .context("Failed to write status")?;

        Ok(())
    }
}

fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    let config = Config::from_args();
    info!(
        "Robot client connecting to {} at {} baud (robot_id: {})",
        config.port_path, config.baud_rate, config.robot_id
    );

    // Connect to serial port
    let port = serialport::new(&config.port_path, config.baud_rate)
        .timeout(Duration::from_millis(100))
        .open()
        .with_context(|| format!("Failed to open serial port {}", config.port_path))?;

    // Setup Ctrl+C handler
    let rt = tokio::runtime::Handle::current();
    ctrlc::set_handler(move || {
        warn!("Shutdown signal received");
        rt.spawn(async {
            info!("Shutting down...");
            std::process::exit(0);
        });
    })
    .expect("Error setting Ctrl+C handler");

    // Create mock motor and weapon drivers
    // In production, replace with actual hardware drivers
    let motor = MockMotorDriver::new();
    let weapon = MockWeaponDriver::new();

    // Create and run client
    let mut client = RobotClient::new(config, port, motor, weapon);

    // This will run until Ctrl+C or fatal error
    client.run()?;

    Ok(())
}
