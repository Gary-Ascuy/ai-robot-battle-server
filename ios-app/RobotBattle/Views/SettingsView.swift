import SwiftUI

struct SettingsView: View {
    @State private var serverAddress: String = "192.168.1.100:8080"
    @State private var hapticFeedback: Bool = true
    @State private var showDebugInfo: Bool = false
    let onClose: () -> Void

    var body: some View {
        NavigationView {
            Form {
                Section("Connection") {
                    TextField("Server Address", text: $serverAddress)
                        .textContentType(.URL)
                        .autocapitalization(.none)

                    Button("Test Connection") {
                        // TODO: Implement connection test
                    }
                }

                Section("Controls") {
                    Toggle("Haptic Feedback", isOn: $hapticFeedback)
                }

                Section("Debug") {
                    Toggle("Show Debug Info", isOn: $showDebugInfo)

                    if showDebugInfo {
                        VStack(alignment: .leading, spacing: 8) {
                            Text("Build: 1.0.0 (1)")
                                .font(.caption)
                            Text("Ping: -- ms")
                                .font(.caption)
                            Text("Packet Loss: --%")
                                .font(.caption)
                        }
                        .foregroundStyle(.secondary)
                    }
                }

                Section("About") {
                    HStack {
                        Text("Version")
                        Spacer()
                        Text("1.0.0")
                            .foregroundStyle(.secondary)
                    }
                }
            }
            .navigationTitle("Settings")
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Done") {
                        onClose()
                    }
                }
            }
        }
    }
}

#Preview {
    SettingsView {
        print("Settings closed")
    }
}
