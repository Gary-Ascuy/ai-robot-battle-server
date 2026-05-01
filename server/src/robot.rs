//! Robot connection management via USB/Serial

use crate::protocol::{RobotCommand, RobotStatus};
use anyhow::{Context, Result};
use serialport::SerialPort;
use std::io::{Read, Write};
use std::time::Duration;
use tracing::{debug, error, info, warn};

/// Configuration for a robot's serial connection
#[derive(Debug, Clone)]
pub struct RobotConfig {
    pub id: u8,
    pub port_path: String,
    pub baud_rate: u32,
}

impl RobotConfig {
    pub fn new(id: u8, port_path: impl Into<String>) -> Self {
        Self {
            id,
            port_path: port_path.into(),
            baud_rate: 115_200,
        }
    }
}

/// A connected robot with serial communication
pub struct RobotConnection {
    id: u8,
    port: Box<dyn SerialPort>,
}

impl RobotConnection {
    /// Connect to a robot via serial port
    pub fn connect(config: RobotConfig) -> Result<Self> {
        info!("Connecting to robot {} on {}", config.id, config.port_path);

        let port = serialport::new(&config.port_path, config.baud_rate)
            .timeout(Duration::from_millis(100))
            .open()
            .with_context(|| format!("Failed to open serial port {}", config.port_path))?;

        Ok(Self { id: config.id, port })
    }

    /// Send a command to the robot
    pub fn send_command(&mut self, command: RobotCommand) -> Result<()> {
        let bytes = command.to_bytes();
        self.port
            .write_all(&bytes)
            .context("Failed to write command to robot")?;
        debug!("Sent command to robot {}: {:?}", self.id, command);
        Ok(())
    }

    /// Emergency stop - immediately stop the robot (safety critical)
    pub fn emergency_stop(&mut self) -> Result<()> {
        let stop_cmd = RobotCommand::stop(self.id);
        self.send_command(stop_cmd)?;
        warn!("Emergency stop sent to robot {}", self.id);
        Ok(())
    }

    /// Read status from robot (non-blocking)
    pub fn read_status(&mut self) -> Result<Option<RobotStatus>> {
        let mut buffer = [0u8; RobotStatus::SIZE];

        match self.port.read(&mut buffer) {
            Ok(n) if n == RobotStatus::SIZE => {
                let bytes: [u8; RobotStatus::SIZE] = buffer.try_into().unwrap();
                match RobotStatus::from_bytes(bytes) {
                    Some(status) => {
                        debug!("Received status from robot {}: {:?}", self.id, status);
                        Ok(Some(status))
                    }
                    None => {
                        warn!("Invalid checksum for status from robot {}", self.id);
                        Ok(None)
                    }
                }
            }
            Ok(n) => {
                // Partial read, not a complete packet
                debug!("Partial read of {} bytes from robot {}", n, self.id);
                Ok(None)
            }
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
                // Timeout is expected when no data is available
                Ok(None)
            }
            Err(e) => {
                error!("Error reading from robot {}: {}", self.id, e);
                Err(e.into())
            }
        }
    }

    /// Get the robot ID
    pub fn id(&self) -> u8 {
        self.id
    }

    /// Check if connection is still alive
    pub fn is_alive(&mut self) -> bool {
        // Try to read with zero timeout to check if port is still valid
        self.port.set_timeout(Duration::from_millis(0)).ok();
        let mut buf = [0u8; 1];
        let result = self.port.read(&mut buf);
        self.port.set_timeout(Duration::from_millis(100)).ok();
        !matches!(result, Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe)
    }
}

impl Drop for RobotConnection {
    fn drop(&mut self) {
        // Safety: Always send stop command when dropping connection
        if let Err(e) = self.emergency_stop() {
            error!("Failed to send emergency stop on disconnect: {}", e);
        }
        info!("Robot {} disconnected", self.id);
    }
}

/// Manager for multiple robot connections
pub struct RobotPool {
    robots: Vec<Option<RobotConnection>>,
}

impl RobotPool {
    pub fn new() -> Self {
        Self {
            robots: Vec::new(),
        }
    }

    /// Connect to a robot and add to pool
    pub fn connect_robot(&mut self, config: RobotConfig) -> Result<()> {
        let connection = RobotConnection::connect(config)?;

        // Ensure we have space for this robot ID
        let id = connection.id() as usize;
        while self.robots.len() <= id {
            self.robots.push(None);
        }

        self.robots[id] = Some(connection);
        info!("Robot {} added to pool", id);
        Ok(())
    }

    /// Get mutable reference to a robot connection
    pub fn get_robot(&mut self, id: u8) -> Option<&mut RobotConnection> {
        let id = id as usize;
        if id < self.robots.len() {
            self.robots[id].as_mut()
        } else {
            None
        }
    }

    /// Send command to a specific robot
    pub fn send_to_robot(&mut self, id: u8, command: RobotCommand) -> Result<()> {
        match self.get_robot(id) {
            Some(robot) => robot.send_command(command),
            None => anyhow::bail!("Robot {} not found in pool", id),
        }
    }

    /// Emergency stop all robots (safety critical)
    pub fn emergency_stop_all(&mut self) {
        warn!("Emergency stop ALL robots");
        for robot in &mut self.robots {
            if let Some(conn) = robot {
                let _ = conn.emergency_stop();
            }
        }
    }

    /// Read status from all connected robots
    pub fn read_all_statuses(&mut self) -> Vec<(u8, Option<RobotStatus>)> {
        let mut statuses = Vec::new();
        for robot in &mut self.robots {
            if let Some(conn) = robot {
                let id = conn.id();
                let status = conn.read_status().unwrap_or(None);
                statuses.push((id, status));
            }
        }
        statuses
    }

    /// Get count of connected robots
    pub fn count(&self) -> usize {
        self.robots.iter().filter(|r| r.is_some()).count()
    }

    /// List all available serial ports
    pub fn list_ports() -> Result<Vec<serialport::SerialPortInfo>> {
        let ports = serialport::available_ports()
            .context("Failed to list serial ports")?;
        Ok(ports)
    }
}

impl Default for RobotPool {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_robot_config() {
        let config = RobotConfig::new(1, "/dev/ttyUSB0");
        assert_eq!(config.id, 1);
        assert_eq!(config.port_path, "/dev/ttyUSB0");
        assert_eq!(config.baud_rate, 115_200);
    }

    #[test]
    fn test_robot_pool() {
        let mut pool = RobotPool::new();
        assert_eq!(pool.count(), 0);
        assert!(pool.get_robot(0).is_none());
    }
}
