import SwiftUI

struct BattleView: View {
    @State private var leftJoystickOffset: CGSize = .zero
    @State private var rightJoystickOffset: CGSize = .zero
    @State private var isWeaponActive = false
    @State private var robotHealth: Int = 100
    @State private var opponentHealth: Int = 100
    let onExit: () -> Void

    private let joystickSize: CGFloat = 120
    private let knobSize: CGFloat = 50
    private let maxOffset: CGFloat = 35

    var body: some View {
        ZStack {
            Color.black.ignoresSafeArea()

            VStack {
                // Health bars
                healthBars
                    .padding()

                Spacer()

                // Battle status
                Text("BATTLE IN PROGRESS")
                    .font(.caption)
                    .foregroundStyle(.red)

                Spacer()

                // Joysticks
                HStack(spacing: 60) {
                    // Left joystick - movement
                    VStack {
                        joystick(offset: $leftJoystickOffset)
                        Text("Move")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }

                    // Right joystick - weapon
                    VStack {
                        joystick(offset: $rightJoystickOffset)
                        Text("Weapon")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }

                Spacer()

                // Attack button
                Button(action: { /* TODO */ }) {
                    Text("ATTACK")
                        .font(.title)
                        .fontWeight(.bold)
                        .frame(width: 120, height: 120)
                        .background(isWeaponActive ? Color.red : Color.red.opacity(0.5))
                        .foregroundStyle(.white)
                        .clipShape(Circle())
                        .overlay {
                            Circle()
                                .stroke(Color.white, lineWidth: 4)
                        }
                }
                .simultaneousGesture(
                    DragGesture(minimumDistance: 0)
                        .onChanged { _ in isWeaponActive = true }
                        .onEnded { _ in isWeaponActive = false }
                )

                Spacer()

                // Exit button
                Button("Exit Battle") {
                    onExit()
                }
                .foregroundStyle(.white)
                .padding()
            }
        }
    }

    private var healthBars: some View {
        VStack(spacing: 8) {
            // Your health
            HStack {
                Text("YOU")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                ZStack(alignment: .leading) {
                    Capsule()
                        .fill(.gray.opacity(0.3))
                        .frame(width: 200, height: 12)

                    Capsule()
                        .fill(colorForHealth(robotHealth))
                        .frame(width: CGFloat(robotHealth) * 2, height: 12)
                }

                Text("\(robotHealth)")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            // Opponent health
            HStack {
                Text("OPPONENT")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                ZStack(alignment: .leading) {
                    Capsule()
                        .fill(.gray.opacity(0.3))
                        .frame(width: 200, height: 12)

                    Capsule()
                        .fill(colorForHealth(opponentHealth))
                        .frame(width: CGFloat(opponentHealth) * 2, height: 12)
                }

                Text("\(opponentHealth)")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private func joystick(offset: Binding<CGSize>) -> some View {
        GeometryReader { geometry in
            ZStack {
                // Joystick base
                Circle()
                    .fill(.gray.opacity(0.3))
                    .frame(width: joystickSize, height: joystickSize)

                // Joystick knob
                Circle()
                    .fill(.white)
                    .frame(width: knobSize, height: knobSize)
                    .offset(offset.wrappedValue)
                    .gesture(
                        DragGesture()
                            .onChanged { value in
                                let clampedX = min(max(value.translation.width, -maxOffset), maxOffset)
                                let clampedY = min(max(value.translation.height, -maxOffset), maxOffset)
                                offset.wrappedValue = CGSize(width: clampedX, height: clampedY)
                            }
                            .onEnded { _ in
                                withAnimation(.spring()) {
                                    offset.wrappedValue = .zero
                                }
                            }
                    )
            }
            .frame(width: joystickSize, height: joystickSize)
        }
        .frame(width: joystickSize, height: joystickSize)
    }

    private func colorForHealth(_ health: Int) -> Color {
        if health > 60 {
            return .green
        } else if health > 30 {
            return .yellow
        } else {
            return .red
        }
    }
}

#Preview {
    BattleView {
        print("Exited battle")
    }
}
