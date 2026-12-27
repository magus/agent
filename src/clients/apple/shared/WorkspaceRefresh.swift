import SwiftUI

extension View {
    // Reload a list every five seconds while it is on screen.
    // Return nil from load when its reply no longer applies.
    func refreshes(
        revision: Int = 0,
        failure: String,
        loaded: @escaping () -> Bool,
        load: @escaping @MainActor () async -> Bool?,
        back: @escaping () -> Void
    ) -> some View {
        modifier(WorkspaceRefresh(revision: revision, failure: failure, loaded: loaded, load: load, back: back))
    }
}

private struct WorkspaceRefresh: ViewModifier {
    let revision: Int
    let failure: String
    let loaded: () -> Bool
    let load: @MainActor () async -> Bool?
    let back: () -> Void

    @Environment(ToastPresenter.self) private var toast
    @Environment(\.scenePhase) private var scene_phase

    func body(content: Content) -> some View {
        content.task(id: scene_phase == .active ? revision : nil) { await refresh() }
    }

    private func refresh() async {
        guard scene_phase == .active else { return }
        var reported_failure = false
        while !Task.isCancelled {
            guard let success = await load() else { return }

            if success {
                reported_failure = false
            } else if !reported_failure {
                toast.show(failure, kind: .error)
                guard loaded() else {
                    back()
                    return
                }
                // Keep the list through a connection loss. AppNavigation checks membership.
                reported_failure = true
            }

            do { try await Task.sleep(for: .seconds(5)) }
            catch { return }
        }
    }
}
