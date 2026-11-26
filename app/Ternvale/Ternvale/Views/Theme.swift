import SwiftUI

/// Shared chrome: accent, guest glyphs, phase pills, status callouts.
enum TernvaleTheme {
    static let accent = Color(red: 0.12, green: 0.58, blue: 0.53)
    static let displayBackground = Color(red: 0.07, green: 0.08, blue: 0.10)
    static let logBackground = Color(nsColor: .textBackgroundColor)
}

struct GuestGlyph: View {
    let profile: String
    var size: CGFloat = 30

    var body: some View {
        Image(systemName: symbol)
            .font(.system(size: size * 0.42, weight: .semibold))
            .foregroundStyle(.white)
            .frame(width: size, height: size)
            .background(tint.gradient, in: RoundedRectangle(cornerRadius: size * 0.28, style: .continuous))
            .accessibilityHidden(true)
    }

    private var symbol: String {
        switch profile {
        case "macos": "apple.logo"
        case "windows": "square.grid.2x2.fill"
        default: "terminal.fill"
        }
    }

    private var tint: Color {
        switch profile {
        case "macos": Color(red: 0.55, green: 0.55, blue: 0.58)
        case "windows": Color(red: 0.05, green: 0.45, blue: 0.85)
        default: Color(red: 0.85, green: 0.45, blue: 0.12)
        }
    }
}

struct PhaseBadge: View {
    let phase: VMRuntimePhase

    var body: some View {
        HStack(spacing: 6) {
            Circle()
                .fill(phase.badgeColor)
                .frame(width: 7, height: 7)
            Text(phase.catalogKey)
                .font(.caption.weight(.semibold))
        }
        .padding(.horizontal, 8)
        .padding(.vertical, 4)
        .foregroundStyle(phase.badgeColor)
        .background(phase.badgeColor.opacity(0.14), in: Capsule())
        .accessibilityElement(children: .combine)
        .accessibilityLabel(Text(phase.catalogKey))
    }
}

struct StatusBanner: View {
    enum Kind {
        case info, warning, error
    }

    let kind: Kind
    let text: String

    var body: some View {
        HStack(alignment: .top, spacing: 8) {
            Image(systemName: icon)
                .foregroundStyle(color)
                .accessibilityHidden(true)
            Text(text)
                .font(.callout)
                .foregroundStyle(.primary)
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(10)
        .background(color.opacity(0.12), in: RoundedRectangle(cornerRadius: 10, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(color.opacity(0.28))
        )
    }

    private var color: Color {
        switch kind {
        case .info: TernvaleTheme.accent
        case .warning: .orange
        case .error: .red
        }
    }

    private var icon: String {
        switch kind {
        case .info: "info.circle.fill"
        case .warning: "exclamationmark.triangle.fill"
        case .error: "xmark.octagon.fill"
        }
    }
}

extension VMRuntimePhase {
    var catalogKey: LocalizedStringKey {
        switch self {
        case .stopped: "vm.phase.stopped"
        case .starting: "vm.phase.starting"
        case .running: "vm.phase.running"
        case .paused: "vm.phase.paused"
        case .stopping: "vm.phase.stopping"
        case .crashed: "vm.phase.crashed"
        }
    }

    var badgeColor: Color {
        switch self {
        case .running: .green
        case .paused: .orange
        case .starting, .stopping: TernvaleTheme.accent
        case .crashed: .red
        case .stopped: .secondary
        }
    }
}
