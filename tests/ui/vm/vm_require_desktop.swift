import Accessibility
import AppKit
import ColorSync
import CoreGraphics
import Foundation

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

let model = Process()
model.executableURL = URL(fileURLWithPath: "/usr/sbin/sysctl")
model.arguments = ["-n", "hw.model"]
let output = Pipe()
model.standardOutput = output
try model.run()
model.waitUntilExit()
let data = output.fileHandleForReading.readDataToEndOfFile()
let hardware = String(decoding: data, as: UTF8.self)
guard model.terminationStatus == 0, hardware.hasPrefix("VirtualMac") else {
    fail("Run Mac UI tests in the local macOS VM with tests/run.sh.")
}

let session = CGSessionCopyCurrentDictionary() as? [String: Any]
guard session?[kCGSessionOnConsoleKey] as? Bool == true,
      session?[kCGSessionUserNameKey] as? String == NSUserName() else {
    fail("Run Mac UI tests in the VM user's graphical session.")
}

let appearance = NSApplication.shared.effectiveAppearance
guard appearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua else {
    fail("The gallery VM needs Dark appearance for captures.")
}

guard AccessibilitySettings.prefersNonBlinkingTextInsertionIndicator else {
    fail("The gallery VM needs a steady text cursor for captures.")
}

let display = CGMainDisplayID()
func fits_gallery(_ mode: CGDisplayMode) -> Bool {
    mode.width >= 1280 && mode.height >= 900 && mode.pixelWidth == mode.width * 2
}

guard let current = CGDisplayCopyDisplayMode(display) else {
    fail("The gallery VM has no active display mode")
}

if !fits_gallery(current) {
    let options = [kCGDisplayShowDuplicateLowResolutionModes as String: true] as CFDictionary
    let modes = CGDisplayCopyAllDisplayModes(display, options) as? [CGDisplayMode] ?? []
    let suitable = modes.filter(fits_gallery).min { $0.pixelWidth < $1.pixelWidth }
    guard let suitable else {
        let available = modes.map { "\($0.width)x\($0.height)pt @ \($0.pixelWidth)px" }
        fail("No suitable 2× gallery display. Available modes: \(available)")
    }

    var config: CGDisplayConfigRef?
    guard CGBeginDisplayConfiguration(&config) == .success, let config else {
        fail("Could not configure the VM display")
    }
    guard CGConfigureDisplayWithDisplayMode(config, display, suitable, nil) == .success else {
        CGCancelDisplayConfiguration(config)
        fail("Could not select the VM display mode")
    }
    guard CGCompleteDisplayConfiguration(config, .forSession) == .success else {
        fail("Could not apply the VM display mode for the test session")
    }
}

// Match the display profile embedded in the existing Mac references.
let profile = URL(fileURLWithPath: "/System/Library/ColorSync/Profiles/Display P3.icc")
let profiles = [kColorSyncDeviceDefaultProfileID.takeUnretainedValue() as String: profile] as CFDictionary
guard let device = CGDisplayCreateUUIDFromDisplayID(display)?.takeRetainedValue(),
      ColorSyncDeviceSetCustomProfiles(kColorSyncDisplayDeviceClass.takeUnretainedValue(), device, profiles) else {
    fail("Could not select the Display P3 profile in the VM")
}
