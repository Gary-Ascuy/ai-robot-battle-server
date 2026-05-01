//! Binary protocol definitions for robot communication
//!
//! All packets use fixed-size binary structs for minimal latency and parsing overhead.

use std::mem::transmute;

/// Command type for RobotCommand
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandType {
    Motor = 0,
    Weapon = 1,
    Stop = 255,
}

impl TryFrom<u8> for CommandType {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(CommandType::Motor),
            1 => Ok(CommandType::Weapon),
            255 => Ok(CommandType::Stop),
            _ => Err(value),
        }
    }
}

/// Server → Robot command (8 bytes, USB/Serial)
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct RobotCommand {
    pub robot_id: u8,
    pub command_type: u8,
    pub left_motor: i8,
    pub right_motor: i8,
    pub weapon: u8,
    pub checksum: u8,
    pub reserved: u8,
}

impl RobotCommand {
    pub const SIZE: usize = std::mem::size_of::<RobotCommand>();

    /// Create a new motor command
    pub fn motor(robot_id: u8, left: i8, right: i8) -> Self {
        let mut cmd = Self {
            robot_id,
            command_type: CommandType::Motor as u8,
            left_motor: left,
            right_motor: right,
            weapon: 0,
            checksum: 0,
            reserved: 0,
        };
        cmd.checksum = cmd.calculate_checksum();
        cmd
    }

    /// Create a weapon command
    pub fn weapon(robot_id: u8, power: u8) -> Self {
        let mut cmd = Self {
            robot_id,
            command_type: CommandType::Weapon as u8,
            left_motor: 0,
            right_motor: 0,
            weapon: power,
            checksum: 0,
            reserved: 0,
        };
        cmd.checksum = cmd.calculate_checksum();
        cmd
    }

    /// Create a stop command (safety critical)
    pub fn stop(robot_id: u8) -> Self {
        let mut cmd = Self {
            robot_id,
            command_type: CommandType::Stop as u8,
            left_motor: 0,
            right_motor: 0,
            weapon: 0,
            checksum: 0,
            reserved: 0,
        };
        cmd.checksum = cmd.calculate_checksum();
        cmd
    }

    /// Calculate XOR checksum of all bytes except checksum field
    fn calculate_checksum(&self) -> u8 {
        let bytes = [
            self.robot_id,
            self.command_type,
            self.left_motor as u8,
            self.right_motor as u8,
            self.weapon,
            self.reserved,
        ];
        bytes.iter().fold(0u8, |acc, &b| acc ^ b)
    }

    /// Verify checksum
    pub fn is_valid(&self) -> bool {
        self.checksum == self.calculate_checksum()
    }

    /// Serialize to bytes
    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        unsafe { transmute(*self) }
    }

    /// Deserialize from bytes
    pub fn from_bytes(bytes: [u8; Self::SIZE]) -> Option<Self> {
        let cmd: Self = unsafe { transmute(bytes) };
        if cmd.is_valid() {
            Some(cmd)
        } else {
            None
        }
    }
}

/// Robot → Server status (8 bytes, USB/Serial)
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct RobotStatus {
    pub robot_id: u8,
    pub battery: u8,
    pub health: u8,
    pub x: i16,
    pub y: i16,
    pub checksum: u8,
}

impl RobotStatus {
    pub const SIZE: usize = std::mem::size_of::<RobotStatus>();

    pub fn new(robot_id: u8, battery: u8, health: u8, x: i16, y: i16) -> Self {
        let mut status = Self {
            robot_id,
            battery,
            health,
            x,
            y,
            checksum: 0,
        };
        status.checksum = status.calculate_checksum();
        status
    }

    fn calculate_checksum(&self) -> u8 {
        let bytes = [
            self.robot_id,
            self.battery,
            self.health,
            (self.x >> 8) as u8,
            self.x as u8,
            (self.y >> 8) as u8,
        ];
        bytes.iter().fold(0u8, |acc, &b| acc ^ b)
    }

    pub fn is_valid(&self) -> bool {
        self.checksum == self.calculate_checksum()
    }

    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        unsafe { transmute(*self) }
    }

    pub fn from_bytes(bytes: [u8; Self::SIZE]) -> Option<Self> {
        let status: Self = unsafe { transmute(bytes) };
        if status.is_valid() {
            Some(status)
        } else {
            None
        }
    }
}

/// iOS Client → Server command (6 bytes, WebSocket)
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct ClientCommand {
    pub seq: u16,
    pub robot_id: u8,
    pub left_motor: i8,
    pub right_motor: i8,
    pub weapon: u8,
}

impl ClientCommand {
    pub const SIZE: usize = std::mem::size_of::<ClientCommand>();

    pub fn new(seq: u16, robot_id: u8, left: i8, right: i8, weapon: u8) -> Self {
        Self {
            seq,
            robot_id,
            left_motor: left,
            right_motor: right,
            weapon,
        }
    }

    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        unsafe { transmute(*self) }
    }

    pub fn from_bytes(bytes: [u8; Self::SIZE]) -> Self {
        unsafe { transmute(bytes) }
    }
}

/// Single robot state in battle broadcast
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct RobotState {
    pub id: u8,
    pub x: i16,
    pub y: i16,
    pub rotation: u8,
    pub health: u8,
    pub weapon_active: u8, // bool as u8 for packed struct
}

impl RobotState {
    pub const SIZE: usize = std::mem::size_of::<RobotState>();

    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        unsafe { std::mem::transmute(*self) }
    }

    pub fn from_bytes(bytes: [u8; Self::SIZE]) -> Self {
        unsafe { std::mem::transmute(bytes) }
    }
}

/// Server → iOS Client battle state broadcast (WebSocket)
/// Variable size: 4 + (robot_count * RobotState::SIZE)
#[derive(Debug, Clone)]
pub struct BattleState {
    pub tick: u16,
    pub robot_count: u8,
    pub robots: Vec<RobotState>,
}

impl BattleState {
    pub fn new(tick: u16, robots: Vec<RobotState>) -> Self {
        let robot_count = robots.len() as u8;
        Self {
            tick,
            robot_count,
            robots,
        }
    }

    /// Serialize to binary (variable length)
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(4 + self.robots.len() * RobotState::SIZE);
        bytes.extend_from_slice(&self.tick.to_le_bytes());
        bytes.push(self.robot_count);
        for robot in self.robots.iter() {
            let robot_bytes = robot.to_bytes();
            bytes.extend_from_slice(&robot_bytes);
        }
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 3 {
            return None;
        }

        let tick = u16::from_le_bytes([bytes[0], bytes[1]]);
        let robot_count = bytes[2] as usize;

        if bytes.len() < 3 + robot_count * RobotState::SIZE {
            return None;
        }

        let mut robots = Vec::with_capacity(robot_count);
        for i in 0..robot_count {
            let offset = 3 + i * RobotState::SIZE;
            let robot_bytes: [u8; RobotState::SIZE] = bytes[offset..offset + RobotState::SIZE]
                .try_into()
                .ok()?;
            robots.push(RobotState::from_bytes(robot_bytes));
        }

        Some(Self {
            tick,
            robot_count: robot_count as u8,
            robots,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_robot_command_checksum() {
        let cmd = RobotCommand::motor(1, 50, -30);
        assert!(cmd.is_valid());
    }

    #[test]
    fn test_robot_command_serialization() {
        let cmd = RobotCommand::motor(5, 100, -100);
        let bytes = cmd.to_bytes();
        let decoded = RobotCommand::from_bytes(bytes);
        assert!(decoded.is_some());
        let decoded = decoded.unwrap();
        assert_eq!(decoded.robot_id, 5);
        assert_eq!(decoded.left_motor, 100);
        assert_eq!(decoded.right_motor, -100);
    }

    #[test]
    fn test_robot_stop_command() {
        let cmd = RobotCommand::stop(1);
        assert_eq!(cmd.command_type, CommandType::Stop as u8);
        assert!(cmd.is_valid());
    }

    #[test]
    fn test_client_command_serialization() {
        let cmd = ClientCommand::new(123, 1, 50, -50, 255);
        let bytes = cmd.to_bytes();
        let decoded = ClientCommand::from_bytes(bytes);
        assert_eq!(decoded.seq, 123);
        assert_eq!(decoded.robot_id, 1);
        assert_eq!(decoded.left_motor, 50);
        assert_eq!(decoded.weapon, 255);
    }

    #[test]
    fn test_battle_state_serialization() {
        let robots = vec![
            RobotState {
                id: 1,
                x: 100,
                y: 200,
                rotation: 45,
                health: 100,
                weapon_active: 0,
            },
            RobotState {
                id: 2,
                x: 300,
                y: 400,
                rotation: 180,
                health: 75,
                weapon_active: 1,
            },
        ];
        let state = BattleState::new(1000, robots);
        let bytes = state.to_bytes();
        let decoded = BattleState::from_bytes(&bytes);
        assert!(decoded.is_some());
        let decoded = decoded.unwrap();
        assert_eq!(decoded.tick, 1000);
        assert_eq!(decoded.robot_count, 2);
        assert_eq!(decoded.robots[0].id, 1);
        assert_eq!(decoded.robots[1].health, 75);
    }
}
