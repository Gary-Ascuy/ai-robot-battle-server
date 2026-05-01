//! Binary protocol definitions for robot communication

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

    pub fn is_valid(&self) -> bool {
        self.checksum == self.calculate_checksum()
    }

    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        unsafe { transmute(*self) }
    }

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
