import SwiftUI

struct AboutCommand: Commands {
    var body: some Commands {
        CommandGroup(replacing: .appInfo) {
            Button("About Agent") {
                NSApp.orderFrontStandardAboutPanel(options: [
                    .applicationVersion: Bundle.main.build_label,
                    .version: "",
                ])
            }
        }
    }
}
