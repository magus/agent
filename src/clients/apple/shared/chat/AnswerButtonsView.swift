import SwiftUI

struct AnswerButtonsView: View {
    let entry: Entry
    let request: ToolRequest
    let model: ChatModel
    @State private var submitting = false

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(request.tool["question"]?.string ?? "")
                .textSelection(.enabled)
            if request.finished {
                if request.status == "answered" {
                    Label(entry.text, systemImage: "checkmark")
                } else {
                    Text("Skipped").foregroundStyle(.secondary)
                }
            } else if case .array(let buttons) = request.tool["buttons"] {
                ForEach(buttons.compactMap(\.string), id: \.self) { label in
                    Button(label) { answer(label) }
                        .buttonStyle(.bordered)
                }
                .disabled(submitting || model.running)
            }
        }
    }

    private func answer(_ label: String) {
        guard !submitting else { return }
        submitting = true
        let service = model.service_host
        let id = model.conversation.id
        Task {
            defer { submitting = false }
            await model.perform([
                "action": "answer", "service": service, "id": id,
                "request_id": request.id, "label": label
            ])
        }
    }
}
