import SwiftUI

/// Shared VoiceOver, keyboard, Reduce Motion, and Increase Contrast hooks.
struct A11yChrome: ViewModifier {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.colorSchemeContrast) private var contrast

    func body(content: Content) -> some View {
        content
            .transaction { tx in
                if reduceMotion {
                    tx.animation = nil
                }
            }
            .tint(contrast == .increased ? Color.primary : TernvaleTheme.accent)
    }
}

extension View {
    func ternvaleA11y(label: LocalizedStringKey, hint: LocalizedStringKey? = nil) -> some View {
        modifier(ControlA11y(label: label, hint: hint))
    }

    func ternvaleChrome() -> some View {
        modifier(A11yChrome())
    }
}

private struct ControlA11y: ViewModifier {
    let label: LocalizedStringKey
    let hint: LocalizedStringKey?

    func body(content: Content) -> some View {
        let labeled = content
            .accessibilityLabel(Text(label))
            .focusable()
        if let hint {
            labeled.accessibilityHint(Text(hint))
        } else {
            labeled
        }
    }
}
