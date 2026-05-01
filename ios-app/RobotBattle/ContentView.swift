import SwiftUI

struct ContentView: View {
    @State private var currentScreen: Screen = .queue

    enum Screen {
        case queue
        case battle
        case settings
    }

    var body: some View {
        switch currentScreen {
        case .queue:
            QueueView(onBattleStart: {
                currentScreen = .battle
            })
        case .battle:
            BattleView(onExit: {
                currentScreen = .queue
            })
        case .settings:
            SettingsView {
                currentScreen = .queue
            }
        }
    }
}

#Preview {
    ContentView()
}
