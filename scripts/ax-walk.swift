#!/usr/bin/env swift
// VoiceOver analog: dump AX labels for the Ternvale process; fail on empty labels.
import AppKit
import ApplicationServices
import Foundation

let name = "Ternvale"
let running = NSWorkspace.shared.runningApplications.filter { $0.localizedName == name }
guard let app = running.first, let pid = Optional(app.processIdentifier) else {
    fputs("ax-walk: Ternvale is not running\n", stderr)
    exit(2)
}

let appEl = AXUIElementCreateApplication(pid)
var windows: AnyObject?
let err = AXUIElementCopyAttributeValue(appEl, kAXWindowsAttribute as CFString, &windows)
guard err == .success, let list = windows as? [AXUIElement], !list.isEmpty else {
    fputs("ax-walk: no windows (Accessibility permission?)\n", stderr)
    exit(2)
}

var unlabeled: [String] = []
var visited = 0

func role(_ el: AXUIElement) -> String {
    var v: AnyObject?
    AXUIElementCopyAttributeValue(el, kAXRoleAttribute as CFString, &v)
    return (v as? String) ?? "?"
}

func attr(_ el: AXUIElement, _ name: CFString) -> String {
    var v: AnyObject?
    AXUIElementCopyAttributeValue(el, name, &v)
    return (v as? String) ?? ""
}

func title(_ el: AXUIElement) -> String {
    let keys = [
        kAXTitleAttribute as CFString,
        kAXDescriptionAttribute as CFString,
        kAXHelpAttribute as CFString,
        "AXAttributedDescription" as CFString,
    ]
    for key in keys {
        let s = attr(el, key).trimmingCharacters(in: .whitespacesAndNewlines)
        if !s.isEmpty { return s }
    }
    return ""
}

let chrome = Set(["AXCloseButton", "AXMinimizeButton", "AXZoomButton", "AXFullScreenButton"])

func walk(_ el: AXUIElement, path: String) {
    visited += 1
    let r = role(el)
    let interactive = ["AXButton", "AXCheckBox", "AXPopUpButton", "AXTextField", "AXRadioButton", "AXSlider"]
    if interactive.contains(r) {
        let sub = attr(el, kAXSubroleAttribute as CFString)
        if chrome.contains(sub) {
            // Standard traffic lights: VoiceOver uses the subrole.
        } else {
            let t = title(el).trimmingCharacters(in: .whitespacesAndNewlines)
            if t.isEmpty {
                unlabeled.append("\(path) role=\(r) subrole=\(sub)")
            }
        }
    }
    var kids: AnyObject?
    guard AXUIElementCopyAttributeValue(el, kAXChildrenAttribute as CFString, &kids) == .success,
          let children = kids as? [AXUIElement]
    else { return }
    for (i, child) in children.enumerated() {
        walk(child, path: "\(path)/\(role(child))[\(i)]")
    }
}

for (i, win) in list.enumerated() {
    walk(win, path: "window[\(i)]")
}

print("ax-walk: visited=\(visited) unlabeled=\(unlabeled.count)")
for u in unlabeled {
    print("UNLABELED \(u)")
}
if !unlabeled.isEmpty {
    exit(1)
}
print("ax-walk: ok (zero unlabeled interactive controls)")
