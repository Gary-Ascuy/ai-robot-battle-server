import Foundation
import Combine

/// WebSocket service for real-time battle communication
class WebSocketService: NSObject, ObservableObject {
    @Published var isConnected = false
    @Published var battleState: BattleState?
    @Published var connectionError: Error?

    private var webSocket: URLSessionWebSocketTask?
    private var urlSession: URLSession?
    private var serverURL: URL

    // Sequence number for commands
    private var sequence: UInt16 = 0

    init(serverURL: URL) {
        self.serverURL = serverURL
        super.init()

        let config = URLSessionConfiguration.default
        config.timeoutIntervalForRequest = 30
        urlSession = URLSession(configuration: config, delegate: self, delegateQueue: nil)
    }

    convenience init?(stringURL: String) {
        guard let url = URL(string: stringURL) else { return nil }
        self.init(serverURL: url)
    }

    // MARK: - Connection

    func connect() {
        guard !isConnected else { return }

        webSocket = urlSession?.webSocketTask(with: serverURL)
        webSocket?.resume()

        isConnected = true
        receiveMessage()
    }

    func disconnect() {
        webSocket?.cancel(with: .goingAway, reason: nil)
        webSocket = nil
        isConnected = false
    }

    // MARK: - Sending

    /// Send a command to the server
    func sendCommand(_ command: ClientCommand) {
        guard isConnected, let webSocket = webSocket else { return }

        do {
            // Serialize as binary (6 bytes)
            var data = Data()
            data.append(contentsOf: withUnsafeBytes(of: command.sequence.littleEndian) { Array($0) })
            data.append(command.robotId)
            data.append(withUnsafeBytes(of: command.leftMotor) { Array($0)[0] })
            data.append(withUnsafeBytes(of: command.rightMotor) { Array($0)[0] })
            data.append(command.weapon)

            let message = URLSessionWebSocketTask.Message.data(data)
            webSocket.send(message) { [weak self] error in
                if let error = error {
                    DispatchQueue.main.async {
                        self?.connectionError = error
                    }
                }
            }
        }
    }

    /// Send motor and weapon commands
    func sendMotorCommand(left: Int8, right: Int8, weapon: UInt8) {
        guard let robotId = battleState?.robots.first(where: { $0.id > 0 })?.id else {
            return
        }

        let command = ClientCommand(
            sequence: sequence,
            robotId: robotId,
            leftMotor: left,
            rightMotor: right,
            weapon: weapon
        )

        sequence = sequence &+ 1
        sendCommand(command)
    }

    // MARK: - Receiving

    private func receiveMessage() {
        webSocket?.receive { [weak self] result in
            guard let self = self else { return }

            switch result {
            case .success(let message):
                switch message {
                case .data(let data):
                    self.parseBattleState(data: data)
                case .string(let text):
                    // Handle text messages (JSON for non-time-critical data)
                    self.handleTextMessage(text)
                @unknown default:
                    break
                }

                // Continue receiving
                self.receiveMessage()

            case .failure(let error):
                DispatchQueue.main.async {
                    self.connectionError = error
                    self.isConnected = false
                }
            }
        }
    }

    private func parseBattleState(data: Data) {
        guard data.count >= 3 else { return }

        // Parse binary battle state
        let tick = UInt16(data[0]) | (UInt16(data[1]) << 8)
        let robotCount = Int(data[2])

        var robots: [RobotState] = []
        let robotStateSize = 7 // id(1) + x(2) + y(2) + rotation(1) + health(1) + weapon_active(1)

        for i in 0..<min(robotCount, (data.count - 3) / robotStateSize) {
            let offset = 3 + i * robotStateSize
            guard offset + robotStateSize <= data.count else { break }

            let id = data[offset]
            let x = Int16(data[offset + 1]) | (Int16(data[offset + 2]) << 8)
            let y = Int16(data[offset + 3]) | (Int16(data[offset + 4]) << 8)
            let rotation = data[offset + 5]
            let health = data[offset + 6]
            let weaponActive = data.count > offset + 7 ? data[offset + 7] != 0 : false

            robots.append(RobotState(
                id: id,
                x: x,
                y: y,
                rotation: rotation,
                health: health,
                weaponActive: weaponActive
            ))
        }

        DispatchQueue.main.async {
            self.battleState = BattleState(
                tick: tick,
                robotCount: UInt8(robotCount),
                robots: robots
            )
        }
    }

    private func handleTextMessage(_ text: String) {
        // Handle JSON messages for non-time-critical data
        if let data = text.data(using: .utf8) {
            // TODO: Parse JSON messages (match assignments, errors, etc.)
        }
    }
}

// MARK: - URLSessionWebSocketDelegate

extension WebSocketService: URLSessionWebSocketDelegate {
    func urlSession(_ session: URLSession, webSocketTask: URLSessionWebSocketTask, didOpenWithProtocol protocol: String?) {
        DispatchQueue.main.async {
            self.isConnected = true
        }
    }

    func urlSession(_ session: URLSession, webSocketTask: URLSessionWebSocketTask, didCloseWith closeCode: URLSessionWebSocketTask.CloseCode, reason: Data?) {
        DispatchQueue.main.async {
            self.isConnected = false
        }
    }
}
