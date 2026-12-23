import Foundation

extension Bundle {
    // packaging/apple/build_app.py writes the version, build time and commit.
    var build_label: String {
        object(forInfoDictionaryKey: "AgentBuildLabel") as? String ?? ""
    }
}
