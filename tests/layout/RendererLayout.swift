import Foundation
import WebKit

@MainActor
func checkRendererLayout(page: URL, script: URL) async throws {
    let view = WKWebView(frame: CGRect(x: 0, y: 0, width: 390, height: 500))
    #if os(iOS)
    let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
    let window = scene.map(UIWindow.init(windowScene:)) ?? UIWindow(frame: view.frame)
    let controller = UIViewController()
    window.rootViewController = controller
    controller.view.addSubview(view)
    window.isHidden = false
    defer { window.isHidden = true }
    #else
    let window = NSWindow(contentRect: view.frame, styleMask: [.borderless], backing:.buffered, defer:false)
    window.contentView = view
    window.orderBack(nil)
    defer { window.orderOut(nil) }
    #endif
    view.loadFileURL(page, allowingReadAccessTo: page.deletingLastPathComponent())
    let deadline = ContinuousClock.now + .seconds(15)
    while (try? await view.evaluateJavaScript("typeof window.render_message === 'function'") as? Bool) != true {
        guard ContinuousClock.now < deadline else { throw LayoutFailure.pageLoad }
        try await Task.sleep(for: .milliseconds(30))
    }
    let line = String(repeating: "long JSON string ", count: 100) + "END_MARKER"
    let source = "```json\n\"\(line)\"\n```"
    _ = try await view.callAsyncJavaScript("""
        document.documentElement.classList.add('document-view');
        await window.render_message({source, active:false, dark:false, font_size:14});
        """, arguments: ["source":source], in:nil, contentWorld:.page)
    let checks = try String(contentsOf: script, encoding: .utf8)
    _ = try await view.callAsyncJavaScript(checks, arguments: [:], in:nil, contentWorld:.page)
}

private enum LayoutFailure: Error { case pageLoad }
