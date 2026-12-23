import SwiftUI

struct Workspaces: View {
    let list: WorkspaceList
    let selected_id: String
    let covered: Bool
    let select: (WorkspaceMembership) -> Void
    let add: () -> Void
    let refresh: () -> Void

    @Environment(ToastPresenter.self) private var toast
    @State private var cancelling: String?

    var body: some View {
        if #available(iOS 26, macOS 26, *) {
            rows
                .safeAreaBar(edge: .top, spacing: 12) { bar }
                .scrollEdgeEffectStyle(.soft, for: .vertical)
        } else {
            rows.safeAreaInset(edge: .top, spacing: 12) { bar }
        }
    }

    private var bar: some View {
        header
            // accessibilityHidden does not reach controls in a safe area bar.
            .accessibilityRepresentation { if !covered { header } }
            .padding(.top, 24)
    }

    private var header: some View {
        HStack {
            Text("Workspaces").font(.title.bold())
            Spacer()
            Button(action: add) {
                Image(systemName: "plus").font(.title3.weight(.medium))
                    .frame(width: 44, height: 44)
                    .contentShape(Circle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Add workspace")
        }
        .padding(.horizontal, 24)
    }

    private var rows: some View {
        ScrollView {
            VStack(spacing: 0) {
                ForEach(list.memberships) { membership in
                    choice(membership)
                }
                ForEach(list.pending_requests) { request in
                    pending_row(request)
                }
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 4)
            .background(.quaternary, in: RoundedRectangle(cornerRadius: 20))
            .padding(.horizontal, 24)
        }
        .contentMargins(.bottom, 24, for: .scrollContent)
        #if os(iOS)
        .scrollBounceBehavior(.always, axes: .vertical)
        #endif
    }

    private func choice(_ membership: WorkspaceMembership) -> some View {
        let selected = membership.id == selected_id
        let row = HStack {
            Text(membership.name)
            Spacer()
            if selected {
                Image(systemName: "checkmark")
                    .fontWeight(.semibold)
                    .frame(width: 44)
                    .accessibilityHidden(true)
            }
        }
        .frame(minHeight: 52)
        .contentShape(Rectangle())
        .multilineTextAlignment(.leading)

        #if os(iOS)
        return row
            .gesture(WorkspaceTap { select(membership) })
            .accessibilityElement(children: .combine)
            .accessibilityLabel(membership.name)
            .accessibilityAddTraits(selected ? [.isButton, .isSelected] : .isButton)
            .accessibilityAction { select(membership) }
        #else
        return Button { select(membership) } label: { row }
            .buttonStyle(.plain)
            .accessibilityAddTraits(selected ? .isSelected : [])
        #endif
    }

    private func pending_row(_ request: WorkspaceList.Request) -> some View {
        HStack {
            VStack(alignment: .leading, spacing: 4) {
                Text(request.name)
                TimelineView(.periodic(from: .now, by: 1)) { context in
                    let remaining = request.expires_at - context.date.timeIntervalSince1970
                    let minutes = max(1, Int(ceil(remaining / 60)))
                    Text(minutes == 1 ? "Pending · Expires in 1 minute" : "Pending · Expires in \(minutes) minutes")
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                }
            }
            Spacer()
            Button {
                cancelling = request.id
                Task {
                    if !(await request.cancel()) {
                        toast.show("Failed to cancel request", kind: .error)
                    }
                    cancelling = nil
                    refresh()
                }
            } label: {
                Image(systemName: "xmark")
                    .frame(width: 44, height: 44)
                    .contentShape(Circle())
            }
            .buttonStyle(.plain)
            .disabled(cancelling != nil)
            .accessibilityLabel("Cancel request for \(request.name)")
        }
        .padding(.vertical, 10)
    }
}

#if os(iOS)
private struct WorkspaceTap: UIGestureRecognizerRepresentable {
    let select: () -> Void

    func makeUIGestureRecognizer(context: Context) -> Recognizer {
        Recognizer()
    }

    func handleUIGestureRecognizerAction(_ recognizer: Recognizer, context: Context) {
        select()
    }

    final class Recognizer: UITapGestureRecognizer {
        private static let drag_distance = DragGesture().minimumDistance
        private var origin = CGPoint.zero

        override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent) {
            super.touchesBegan(touches, with: event)

            // The row can move under the finger as the list scrolls.
            if let touch = touches.first { origin = touch.location(in: nil) }
        }

        override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent) {
            super.touchesMoved(touches, with: event)
            reject_drag(touches)
        }

        override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent) {
            // A quick swipe can cover most of its distance on the last event.
            reject_drag(touches)
            super.touchesEnded(touches, with: event)
        }

        private func reject_drag(_ touches: Set<UITouch>) {
            guard state == .possible, let touch = touches.first else { return }

            let point = touch.location(in: nil)
            let distance = hypot(point.x - origin.x, point.y - origin.y)
            if distance >= Self.drag_distance { state = .failed }
        }
    }
}
#endif
