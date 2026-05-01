import Foundation

/// Robot state in the battle
struct RobotState: Codable, Identifiable {
    let id: UInt8
    var x: Int16
    var y: Int16
    var rotation: UInt8
    var health: UInt8
    var weaponActive: Bool

    enum CodingKeys: String, CodingKey {
        case id
        case x
        case y
        case rotation
        case health
        case weaponActive = "weapon_active"
    }
}

/// Battle state broadcast from server
struct BattleState: Codable {
    let tick: UInt16
    let robotCount: UInt8
    let robots: [RobotState]

    enum CodingKeys: String, CodingKey {
        case tick
        case robotCount = "robot_count"
        case robots
    }
}

/// Client command sent to server
struct ClientCommand: Codable {
    let sequence: UInt16
    let robotId: UInt8
    let leftMotor: Int8
    let rightMotor: Int8
    let weapon: UInt8

    enum CodingKeys: String, CodingKey {
        case sequence
        case robotId = "robot_id"
        case leftMotor = "left_motor"
        case rightMotor = "right_motor"
        case weapon
    }
}

/// Match configuration
struct MatchConfig: Codable {
    let mode: MatchMode
    let robotId: UInt8
    let teamId: UInt8?

    enum CodingKeys: String, CodingKey {
        case mode
        case robotId = "robot_id"
        case teamId = "team_id"
    }
}

/// Battle mode
enum MatchMode: String, Codable {
    case freeForAll = "free_for_all"
    case team2v2 = "team_2v2"
    case team3v3 = "team_3v3"
}
