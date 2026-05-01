# Robot Battle iOS App

Native iOS app for controlling robots in real-time battles.

## Building

1. Open Xcode
2. Create a new SwiftUI project named "RobotBattle"
3. Replace the contents with the files in this directory
4. Add the files to your target:
   - App.swift
   - ContentView.swift
   - Views/QueueView.swift
   - Views/BattleView.swift
   - Views/SettingsView.swift
   - Models/BattleState.swift
   - Services/WebSocketService.swift
   - Info.plist

## Features

- Queue matchmaking system
- Virtual joystick controls for movement and weapon
- Real-time battle state updates via WebSocket
- Health tracking
- Settings for server configuration

## Requirements

- iOS 17+
- Xcode 15+
- Local network access permission

## Usage

1. Configure server address in Settings
2. Join the queue from the main screen
3. Wait for match assignment
4. Control your robot using the joysticks and attack button
