import SwiftUI

extension Font {
    #if os(macOS)
    static let dialog_body = Font.title3
    #elseif os(iOS)
    static let dialog_body = Font.body
    #else
    #error("unsupported platform dialog_body")
    #endif
}
