import SwiftUI

struct VMDisplayPanel: View {
    @ObservedObject var controller: VMDisplayController
    @ObservedObject var seamless: SeamlessWindowsCoordinator
    let isActive: Bool
    /// When false, skip Metal (`custom_display_pipeline`); VZ owns the pixels.
    var usesCustomDisplayPipeline: Bool = true
    /// Visible while the VM is using the host microphone or camera.
    var captureBanner: String? = nil

    @State private var lastRequestedSize: CGSize = .zero

    var body: some View {
        GeometryReader { geo in
            ZStack {
                TernvaleTheme.displayBackground
                displayContent
                if isActive {
                    VStack {
                        if let captureBanner, !captureBanner.isEmpty {
                            Text("display.capture \(captureBanner)")
                                .font(.caption.weight(.semibold))
                                .padding(.horizontal, 10)
                                .padding(.vertical, 4)
                                .background(.red.opacity(0.88), in: Capsule())
                                .foregroundStyle(.white)
                                .padding(.top, 12)
                        }
                        HStack {
                            Text(controller.statusText)
                                .font(.caption)
                                .foregroundStyle(.white.opacity(0.65))
                            Spacer()
                            if controller.guestPixelSize != .zero {
                                Text(
                                    "\(Int(controller.guestPixelSize.width))×\(Int(controller.guestPixelSize.height))"
                                )
                                .font(.caption.monospacedDigit())
                                .foregroundStyle(.white.opacity(0.65))
                            }
                        }
                        .padding(.horizontal, 12)
                        .padding(.vertical, 8)
                        Spacer()
                    }
                }
            }
            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .strokeBorder(.white.opacity(0.08))
            )
            .onChange(of: geo.size) { _, size in
                requestResizeIfNeeded(viewSize: size)
            }
            .onAppear {
                requestResizeIfNeeded(viewSize: geo.size)
            }
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
        .frame(minHeight: 280)
    }

    @ViewBuilder
    private var displayContent: some View {
        if isActive, seamless.isActive, seamless.windowCount > 0 {
            VStack(spacing: 10) {
                Image(systemName: "macwindow.on.rectangle")
                    .font(.system(size: 32, weight: .light))
                    .foregroundStyle(.white.opacity(0.8))
                    .accessibilityHidden(true)
                Text("display.seamless")
                    .font(.headline)
                    .foregroundStyle(.white)
                Text("display.seamless.windows \(seamless.windowCount)")
                    .foregroundStyle(.white.opacity(0.7))
                if !seamless.shellHint.isEmpty {
                    Text(seamless.shellHint)
                        .font(.caption)
                        .foregroundStyle(.white.opacity(0.6))
                }
                Text("display.seamless.body")
                    .font(.caption)
                    .foregroundStyle(.white.opacity(0.55))
                    .multilineTextAlignment(.center)
            }
            .padding(24)
        } else if isActive, !usesCustomDisplayPipeline {
            VStack(spacing: 12) {
                VzGuestDisplayView()
                    .frame(maxWidth: .infinity, maxHeight: 8)
                Image(systemName: "display")
                    .font(.system(size: 32, weight: .light))
                    .foregroundStyle(.white.opacity(0.8))
                    .accessibilityHidden(true)
                Text("display.vzOwned")
                    .font(.headline)
                    .foregroundStyle(.white)
                Text("display.vzOwned.body")
                    .font(.caption)
                    .foregroundStyle(.white.opacity(0.65))
                    .multilineTextAlignment(.center)
                    .padding(.horizontal)
            }
        } else if isActive {
            VMMetalDisplayView(controller: controller)
        } else {
            VStack(spacing: 10) {
                Image(systemName: "display")
                    .font(.system(size: 44, weight: .ultraLight))
                    .foregroundStyle(.white.opacity(0.35))
                    .accessibilityHidden(true)
                Text("display.idle")
                    .font(.headline)
                    .foregroundStyle(.white.opacity(0.85))
                Text("display.startHint")
                    .font(.callout)
                    .foregroundStyle(.white.opacity(0.5))
            }
        }
    }

    private func requestResizeIfNeeded(viewSize: CGSize) {
        guard isActive, usesCustomDisplayPipeline, controller.isConnected else { return }
        let scale = NSScreen.main?.backingScaleFactor ?? 2
        let w = UInt32(max(64, (viewSize.width * scale).rounded(.down)))
        let h = UInt32(max(64, (viewSize.height * scale).rounded(.down)))
        let size = CGSize(width: CGFloat(w), height: CGFloat(h))
        guard size != lastRequestedSize else { return }
        lastRequestedSize = size
        controller.requestHostSize(width: w, height: h)
    }
}
