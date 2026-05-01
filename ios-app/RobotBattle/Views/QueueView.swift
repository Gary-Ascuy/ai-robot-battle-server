import SwiftUI

struct QueueView: View {
    @State private var isInQueue = false
    @State private var queuePosition: Int = 0
    @State private var estimatedWaitTime: Int = 0
    let onBattleStart: () -> Void

    var body: some View {
        NavigationView {
            VStack(spacing: 30) {
                Spacer()

                // Logo/Title
                Text("ROBOT BATTLE")
                    .font(.largeTitle)
                    .fontWeight(.bold)
                    .foregroundStyle(.red)

                Text("ARENA")
                    .font(.title2)
                    .foregroundStyle(.secondary)

                Spacer()

                if isInQueue {
                    // Queue status
                    VStack(spacing: 20) {
                        ProgressView()
                            .scaleEffect(1.5)

                        Text("Finding Match...")
                            .font(.title2)

                        Text("Position in queue: \(queuePosition)")
                            .font(.headline)

                        if estimatedWaitTime > 0 {
                            Text("Estimated wait: \(estimatedWaitTime)s")
                                .font(.subheadline)
                                .foregroundStyle(.secondary)
                        }
                    }
                    .padding()
                    .background {
                        RoundedRectangle(cornerRadius: 16)
                            .fill(.ultraThinMaterial)
                    }
                } else {
                    // Not in queue
                    VStack(spacing: 20) {
                        Image(systemName: "robot.fill")
                            .font(.system(size: 80))
                            .foregroundStyle(.red)

                        Text("Ready for Battle")
                            .font(.title)
                            .fontWeight(.semibold)

                        Text("Join the queue to be assigned a robot")
                            .font(.body)
                            .foregroundStyle(.secondary)
                            .multilineTextAlignment(.center)
                    }
                }

                Spacer()

                // Join/Leave queue button
                Button(action: toggleQueue) {
                    Text(isInQueue ? "Leave Queue" : "Join Queue")
                        .font(.headline)
                        .frame(maxWidth: .infinity)
                        .padding()
                        .background(isInQueue ? Color.red : Color.blue)
                        .foregroundStyle(.white)
                        .cornerRadius(12)
                }
                .padding(.horizontal, 40)

                // Battle mode selection
                if !isInQueue {
                    Picker("Battle Mode", selection: .constant(0)) {
                        Text("Free-for-All").tag(0)
                        Text("2v2 Team").tag(1)
                        Text("3v3 Team").tag(2)
                    }
                    .pickerStyle(.segmented)
                    .padding(.horizontal, 40)
                }

                Spacer()
            }
            .navigationTitle("Arena")
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Settings") {
                        // TODO: Navigate to settings
                    }
                }
            }
        }
    }

    private func toggleQueue() {
        isInQueue.toggle()

        if isInQueue {
            // Simulate joining queue
            queuePosition = Int.random(in: 1...5)
            estimatedWaitTime = queuePosition * 30

            // Simulate finding a match after delay
            DispatchQueue.main.asyncAfter(deadline: .now() + Double(estimatedWaitTime) / 3.0) {
                if isInQueue {
                    onBattleStart()
                }
            }
        }
    }
}

#Preview {
    QueueView {
        print("Battle started")
    }
}
