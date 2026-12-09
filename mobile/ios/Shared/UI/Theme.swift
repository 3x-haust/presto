import SwiftUI
import LocalAuthentication

func L(_ key: String) -> String {
    NSLocalizedString(key, bundle: .main, comment: "")
}

func L(_ key: String, _ args: CVarArg...) -> String {
    String(format: NSLocalizedString(key, bundle: .main, comment: ""), arguments: args)
}

enum Theme {
    static func rgb(_ hex: UInt32, _ alpha: CGFloat = 1) -> UIColor {
        UIColor(red: CGFloat((hex >> 16) & 0xff) / 255, green: CGFloat((hex >> 8) & 0xff) / 255,
                blue: CGFloat(hex & 0xff) / 255, alpha: alpha)
    }

    static func dynamic(_ light: UIColor, _ dark: UIColor) -> Color {
        Color(UIColor { $0.userInterfaceStyle == .dark ? dark : light })
    }

    static let fill = dynamic(rgb(0x1B1D22), rgb(0xECECEF))
    static let fillPressed = dynamic(rgb(0x2A2D33), rgb(0xFFFFFF))
    static let onFill = dynamic(rgb(0xFFFFFF), rgb(0x0B0C0E))
    static let accent = dynamic(rgb(0x1B1D22), rgb(0xECECEF))
    static let accentSoft = dynamic(rgb(0xEEF0F3), rgb(0x24262B))
    static let ok = dynamic(rgb(0x1F9D5C), rgb(0x6FE398))
    static let focus = dynamic(rgb(0x67C3CE), rgb(0x5AA9B2))
    static let background = Color(UIColor.systemGroupedBackground)
    static let card = Color(UIColor.secondarySystemGroupedBackground)
    static let tile = dynamic(rgb(0xF1F2F5), rgb(0x2B2D32))
    static let tileFg = dynamic(rgb(0x2B2E35), rgb(0xE6E7EA))
    static let tileEdge = dynamic(rgb(0x141828, 0.09), rgb(0xFFFFFF, 0.07))
    static let iconTile = dynamic(rgb(0xF4F7F5), rgb(0x101513))
    static let quiet = Color(UIColor.tertiarySystemFill)
    static let danger = Color(UIColor.systemRed)
    static let radius: CGFloat = 12
}

enum Biometry {
    static var name: String {
        let ctx = LAContext()
        _ = ctx.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil)
        switch ctx.biometryType {
        case .touchID: return L("bio.touchID")
        case .opticID: return L("bio.opticID")
        default: return L("bio.faceID")
        }
    }

    static var symbol: String {
        let ctx = LAContext()
        _ = ctx.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil)
        switch ctx.biometryType {
        case .touchID: return "touchid"
        case .opticID: return "opticid"
        default: return "faceid"
        }
    }
}

struct PrestoMark: View {
    var size: CGFloat = 44

    var body: some View {
        RoundedRectangle(cornerRadius: size * 0.225, style: .continuous)
            .fill(Theme.iconTile)
            .overlay(
                RoundedRectangle(cornerRadius: size * 0.225, style: .continuous)
                    .strokeBorder(Theme.tileEdge, lineWidth: max(0.5, size / 103)))
            .overlay(PrestoSymbol().padding(size * 0.12))
            .frame(width: size, height: size)
            .accessibilityHidden(true)
    }
}

struct Monogram: View {
    let title: String
    var symbol: String?
    var size: CGFloat = 32

    var body: some View {
        let letter = title.trimmingCharacters(in: .whitespaces).first.map { String($0).uppercased() } ?? "?"
        RoundedRectangle(cornerRadius: size * 0.24, style: .continuous)
            .fill(Theme.tile)
            .overlay(RoundedRectangle(cornerRadius: size * 0.24, style: .continuous).strokeBorder(Theme.tileEdge, lineWidth: 0.5))
            .overlay(Group {
                if let symbol {
                    Image(systemName: symbol).font(.system(size: size * 0.42, weight: .regular))
                } else {
                    Text(letter).font(.system(size: size * 0.45, weight: .semibold))
                }
            }.foregroundStyle(Theme.tileFg))
            .frame(width: size, height: size)
            .accessibilityHidden(true)
    }
}

struct CodeRing: View {
    let seconds: Double
    let period: Double

    var body: some View {
        ZStack {
            Circle().stroke(Theme.quiet, lineWidth: 2.5)
            Circle().trim(from: 0, to: max(0, min(1, seconds / max(period, 1))))
                .stroke(Theme.ok, style: StrokeStyle(lineWidth: 2.5, lineCap: .round))
                .rotationEffect(.degrees(-90))
        }
        .frame(width: 16, height: 16)
        .accessibilityHidden(true)
    }
}

struct PrimaryButton: View {
    let title: String
    var systemImage: String?
    var busy = false
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack(spacing: 8) {
                if busy {
                    ProgressView().tint(Theme.onFill)
                } else if let systemImage {
                    Image(systemName: systemImage)
                }
                Text(title).fontWeight(.semibold)
            }
            .frame(maxWidth: .infinity, minHeight: 50)
            .foregroundStyle(Theme.onFill)
            .background(Theme.fill, in: RoundedRectangle(cornerRadius: Theme.radius, style: .continuous))
            .contentShape(RoundedRectangle(cornerRadius: Theme.radius, style: .continuous))
        }
        .buttonStyle(.plain)
        .disabled(busy)
    }
}

struct SecondaryButton: View {
    let title: String
    var systemImage: String?
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack(spacing: 8) {
                if let systemImage { Image(systemName: systemImage) }
                Text(title).fontWeight(.semibold)
            }
            .frame(maxWidth: .infinity, minHeight: 50)
            .foregroundStyle(.primary)
            .background(Theme.quiet, in: RoundedRectangle(cornerRadius: Theme.radius, style: .continuous))
        }
        .buttonStyle(.plain)
    }
}

struct SheetBar: View {
    let onCancel: () -> Void

    var body: some View {
        HStack {
            Button(L("common.cancel"), action: onCancel)
                .foregroundStyle(Theme.accent)
                .accessibilityIdentifier("cancel")
            Spacer()
            HStack(spacing: 6) {
                PrestoMark(size: 18)
                Text(L("app.name")).font(.headline)
            }
            Spacer()
            Text(L("common.cancel")).hidden()
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 12)
    }
}
