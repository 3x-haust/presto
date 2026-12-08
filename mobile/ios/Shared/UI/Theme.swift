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

    static let fill = Color(rgb(0xB8E548))
    static let fillPressed = Color(rgb(0x9BCB2F))
    static let onFill = Color(rgb(0x1E3A12))
    static let accent = dynamic(rgb(0x3F6B12), rgb(0xC9EE6E))
    static let accentSoft = dynamic(rgb(0xF6FBEA), rgb(0xB8E548, 0.14))
    static let background = Color(UIColor.systemGroupedBackground)
    static let card = Color(UIColor.secondarySystemGroupedBackground)
    static let tile = dynamic(rgb(0x9A9A94), rgb(0x55554F))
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

struct Keyhole: Shape {
    func path(in r: CGRect) -> Path {
        let u = min(r.width, r.height) / 824
        let ox = r.midX - 412 * u, oy = r.midY - 412 * u
        func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: ox + (x - 100) * u, y: oy + (y - 100) * u) }
        var path = Path()
        path.addEllipse(in: CGRect(x: p(404, 0).x, y: p(0, 322).y, width: 216 * u, height: 216 * u))
        path.move(to: p(470, 480))
        path.addLine(to: p(554, 480))
        path.addLine(to: p(590, 718))
        path.addLine(to: p(434, 718))
        path.closeSubpath()
        return path
    }
}

struct PrestoMark: View {
    var size: CGFloat = 44

    var body: some View {
        RoundedRectangle(cornerRadius: size * 0.225, style: .continuous)
            .fill(Theme.fill)
            .overlay(
                RoundedRectangle(cornerRadius: size * 0.225, style: .continuous)
                    .strokeBorder(Theme.onFill.opacity(0.14), lineWidth: max(0.5, size / 103)))
            .overlay(Keyhole().fill(Theme.onFill)
                .overlay(Keyhole().stroke(Theme.onFill, style: StrokeStyle(lineWidth: size * 28 / 824, lineJoin: .round))))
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
            .overlay(Group {
                if let symbol {
                    Image(systemName: symbol).font(.system(size: size * 0.42, weight: .regular))
                } else {
                    Text(letter).font(.system(size: size * 0.47, weight: .medium))
                }
            }.foregroundStyle(.white))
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
                .stroke(Theme.fill, style: StrokeStyle(lineWidth: 2.5, lineCap: .round))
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
