# Robot Battle Arena

Real-time robot battle management system where users rent and control physical battling robots remotely via mobile apps.

## Overview

Users queue up, get assigned to robots, and battle in real-time free-for-all or team combat modes.

**MVP Scope:** Single arena, 6-8 robots, sequential battles, mobile control only (no video streaming).

## System Architecture

```
┌────────────────────────────────────────────────────────────────────┐
│                         ARENA INFRASTRUCTURE                        │
├────────────────────────────────────────────────────────────────────┤
│                                                                     │
│   ┌─────────────────────────────────────────────────────────────┐  │
│   │                    Battle Server (Rust)                      │  │
│   │     - Battle state & physics engine                         │  │
│   │     - Robot connection manager (USB/Serial)                  │  │
│   │     - WebSocket server for mobile clients                    │  │
│   │     - Match scheduling & queue                               │  │
│   └─────────────────────────────────────────────────────────────┘  │
│                              │                                      │
│                    ┌─────────┴─────────┐                            │
│                    ▼                   ▼                            │
│         ┌──────────────────┐  ┌──────────────────┐                 │
│         │  Robot Clients   │  │   iOS App        │                 │
│         │  (Rust)          │  │  (SwiftUI)       │                 │
│         └──────────────────┘  └──────────────────┘                 │
│                                                                     │
└────────────────────────────────────────────────────────────────────┘
```

## Communication Protocol

### Server ↔ Robot (USB/Serial)

Binary protocol for ultra-low latency (<1ms).

```rust
#[repr(C, packed)]
struct RobotCommand {
    robot_id: u8,      // 1 byte - robot identifier
    command_type: u8,  // 1 byte (0=motor, 1=weapon, 255=stop)
    left_motor: i8,    // 1 byte (-127 to 127)
    right_motor: i8,   // 1 byte (-127 to 127)
    weapon: u8,        // 1 byte (0-255)
    checksum: u8,      // 1 byte (XOR of all bytes)
    reserved: u8,      // 1 byte - future use
    // Total: 8 bytes
}
```

### Server ↔ iOS App (WebSocket)

Binary over WebSocket, targeting <50ms round-trip.

```rust
#[repr(C, packed)]
struct ClientCommand {
    seq: u16,         // Sequence number for deduplication
    robot_id: u8,
    left_motor: i8,
    right_motor: i8,
    weapon: u8,
}
```

## Components

### Battle Server (Rust)
- Battle state & physics engine
- Robot connection pool (USB/Serial)
- WebSocket server
- Match scheduling

### Robot Client (Rust)
- Receive commands via USB/Serial
- Motor/weapon control
- Status reporting (battery, health)
- Safety: auto-stop on disconnect

### iOS App (Swift/SwiftUI)
- Queue & matchmaking
- Battle control interface
- Real-time state display

## Project Structure

```
robots/
├── server/                 # Battle Server (Rust)
├── robot-client/           # Robot Client (Rust)
├── ios-app/                # iOS App (Swift)
└── README.md
```

## Getting Started

### Prerequisites
- Rust 1.70+
- Xcode 15+ (for iOS app)
- Robot hardware with USB/Serial interface

### Battle Server
```bash
cd server
cargo run
```

### Robot Client
```bash
cd robot-client
cargo run
```

### iOS App
Open `ios-app/RobotBattle.xcodeproj` in Xcode and run.

## Safety Features

- Auto-stop on disconnect
- Checksum validation on all packets
- Emergency stop command
- Battery monitoring

## License

MIT
