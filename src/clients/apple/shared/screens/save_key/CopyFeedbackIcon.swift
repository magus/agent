import SwiftUI

struct CopyFeedbackIcon: View, Animatable {
    var progress: Double
    let reduce_motion: Bool

    var animatableData: Double {
        get { progress }
        set { progress = newValue }
    }

    var body: some View {
        ZStack {
            glyph("doc.on.doc", visibility: 1 - progress)
            glyph("checkmark", visibility: progress)
        }
        .accessibilityHidden(true)
    }

    private func glyph(_ name: String, visibility: Double) -> some View {
        let hidden = 1 - visibility
        return Image(systemName: name)
            .scaleEffect(reduce_motion ? 1 : 1 - 0.60 * hidden)
            .blur(radius: reduce_motion ? 0 : 2 * hidden)
            .opacity(visibility)
    }
}
