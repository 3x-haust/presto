import SwiftUI

struct PrestoSymbolShape: Shape {
    static let size = CGSize(width: 695, height: 799)

    func path(in r: CGRect) -> Path {
        let k = min(r.width / Self.size.width, r.height / Self.size.height)
        let ox = r.midX - Self.size.width * k / 2, oy = r.midY - Self.size.height * k / 2
        func q(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: ox + x * k, y: oy + y * k) }
        var p = Path()
        p.move(to: q(251.66, 23.34))
        p.addCurve(to: q(355.92, 8.92), control1: q(280.03, -3.32), control2: q(320.46, -5.7))
        p.addCurve(to: q(406.54, 41.9), control1: q(374.87, 16.74), control2: q(391.43, 27.93))
        p.addCurve(to: q(458.92, 300.22), control1: q(477.38, 107.37), control2: q(496.74, 211.99))
        p.addCurve(to: q(436.82, 342.1), control1: q(452.58, 315), control2: q(445.1, 328.54))
        p.addLine(to: q(456.31, 353.39))
        p.addCurve(to: q(508.14, 412.94), control1: q(478.78, 368.07), control2: q(496.41, 388.58))
        p.addCurve(to: q(627.94, 423.34), control1: q(548.79, 408.5), control2: q(589.25, 411.76))
        p.addCurve(to: q(669.79, 441.65), control1: q(642.96, 427.84), control2: q(656.7, 433.48))
        p.addCurve(to: q(686.76, 503.98), control1: q(691.86, 455.93), control2: q(703.95, 482.65))
        p.addCurve(to: q(661.79, 523.73), control1: q(679.92, 512.46), control2: q(671.31, 518.33))
        p.addCurve(to: q(540.49, 555.27), control1: q(625.74, 543.02), control2: q(581.86, 551.62))
        p.addLine(to: q(585.46, 654.91))
        p.addLine(to: q(598.82, 688.45))
        p.addCurve(to: q(579.28, 727.71), control1: q(605.03, 704.03), control2: q(591.84, 718.13))
        p.addCurve(to: q(539.3, 751.5), control1: q(566.79, 737.23), control2: q(553.64, 744.79))
        p.addCurve(to: q(322.28, 797.82), control1: q(476.03, 781.1), control2: q(392.06, 795.34))
        p.addCurve(to: q(173.67, 778.2), control1: q(274.67, 799.51), control2: q(217.96, 794.97))
        p.addCurve(to: q(143.55, 762.07), control1: q(162.7, 774.05), control2: q(152.72, 769.22))
        p.addCurve(to: q(132.31, 723.99), control1: q(130.55, 751.93), control2: q(127.14, 739.79))
        p.addLine(to: q(161.43, 635.24))
        p.addCurve(to: q(187.48, 599.71), control1: q(166.21, 620.67), control2: q(175.62, 608.93))
        p.addCurve(to: q(216.87, 580.68), control1: q(196.87, 592.39), control2: q(206.32, 586.05))
        p.addLine(to: q(249, 564.31))
        p.addCurve(to: q(352.71, 524.45), control1: q(282.56, 548.65), control2: q(317.19, 535.57))
        p.addCurve(to: q(598.29, 481.66), control1: q(432.49, 499.47), control2: q(514.84, 485.37))
        p.addCurve(to: q(645.52, 479.68), control1: q(613.53, 480.98), control2: q(630.51, 479))
        p.addLine(to: q(647.28, 479.68))
        p.addCurve(to: q(626.06, 471.96), control1: q(640.37, 475.4), control2: q(633.75, 473.51))
        p.addCurve(to: q(415.35, 477.38), control1: q(562.03, 459.01), control2: q(479.46, 463.39))
        p.addCurve(to: q(269.55, 516.05), control1: q(366.09, 488.13), control2: q(317.61, 500.66))
        p.addCurve(to: q(174.22, 553.34), control1: q(236.82, 526.54), control2: q(205.14, 538.71))
        p.addCurve(to: q(86.16, 624.31), control1: q(143.45, 567.9), control2: q(97.94, 592.14))
        p.addCurve(to: q(91.37, 656.01), control1: q(82.12, 635.36), control2: q(84.16, 646.79))
        p.addCurve(to: q(108.64, 670.2), control1: q(95.96, 661.88), control2: q(101.76, 665.75))
        p.addCurve(to: q(23.3, 666.88), control1: q(82.41, 681.5), control2: q(47.28, 682.44))
        p.addCurve(to: q(0.36, 617.82), control1: q(6.72, 656.13), control2: q(-1.91, 637.56))
        p.addCurve(to: q(38.39, 555.3), control1: q(3.22, 592.84), control2: q(20.33, 572.06))
        p.addCurve(to: q(80.73, 523.6), control1: q(51.68, 543.43), control2: q(65.5, 533.16))
        p.addCurve(to: q(176.97, 476.46), control1: q(111.15, 504.51), control2: q(143.28, 489.16))
        p.addCurve(to: q(249.63, 359.22), control1: q(183.41, 427.52), control2: q(208.23, 386.76))
        p.addCurve(to: q(168.49, 297.56), control1: q(229.29, 331.19), control2: q(201.45, 309.16))
        p.addCurve(to: q(136.01, 291.48), control1: q(157.74, 293.78), control2: q(147.1, 291.24))
        p.addCurve(to: q(126.53, 300.58), control1: q(130.47, 291.6), control2: q(126.58, 295.18))
        p.addCurve(to: q(128.28, 314.18), control1: q(126.48, 305.14), control2: q(127.03, 309.79))
        p.addLine(to: q(136.43, 342.63))
        p.addCurve(to: q(139.63, 367.88), control1: q(138.81, 350.94), control2: q(140.26, 359.34))
        p.addCurve(to: q(114.57, 392.53), control1: q(138.61, 381.62), control2: q(128.29, 391.97))
        p.addCurve(to: q(71.32, 368.13), control1: q(96.72, 393.25), control2: q(83.01, 381.18))
        p.addCurve(to: q(29.87, 309.36), control1: q(55.18, 350.14), control2: q(41.36, 330.69))
        p.addCurve(to: q(9.5, 226.71), control1: q(16.41, 284.35), control2: q(6.03, 255.08))
        p.addCurve(to: q(50.96, 165.61), control1: q(12.69, 200.57), control2: q(28.09, 178.44))
        p.addCurve(to: q(157.81, 164.58), control1: q(83.67, 147.28), control2: q(123.47, 150.96))
        p.addCurve(to: q(279, 268.97), control1: q(208.22, 184.59), control2: q(250.01, 223.57))
        p.addCurve(to: q(306.67, 332.92), control1: q(291.55, 288.93), control2: q(300.75, 309.9))
        p.addCurve(to: q(374.34, 325.49), control1: q(328.96, 326.69), control2: q(351.27, 323.84))
        p.addCurve(to: q(361, 245.61), control1: q(379.62, 297.82), control2: q(374.84, 270.01))
        p.addCurve(to: q(335.78, 212.18), control1: q(354.08, 233.13), control2: q(345.47, 222.67))
        p.addCurve(to: q(295.27, 175.07), control1: q(322.74, 199.01), control2: q(309.33, 187.16))
        p.addCurve(to: q(238.78, 112.19), control1: q(274.04, 156.78), control2: q(251.66, 137.27))
        p.addCurve(to: q(228.8, 74.8), control1: q(232.74, 100.43), control2: q(228.87, 88.15))
        p.addCurve(to: q(251.66, 23.34), control1: q(228.71, 55.03), control2: q(237.32, 36.83))
        p.closeSubpath()
        p.move(to: q(290.2, 399.04))
        p.addCurve(to: q(273.81, 409.28), control1: q(283.26, 399.33), control2: q(277.45, 403.42))
        p.addCurve(to: q(289.88, 463.91), control1: q(259.77, 431.94), control2: q(271.77, 462.94))
        p.addCurve(to: q(306.14, 455.95), control1: q(296.07, 464.24), control2: q(301.8, 461.53))
        p.addCurve(to: q(305.96, 407.1), control1: q(317.1, 441.84), control2: q(316.79, 420.92))
        p.addCurve(to: q(290.2, 399.04), control1: q(301.96, 401.99), control2: q(296.44, 398.77))
        p.closeSubpath()
        p.move(to: q(406.03, 386.78))
        p.addCurve(to: q(381.48, 386.63), control1: q(398.85, 380.14), control2: q(388.77, 380.05))
        p.addCurve(to: q(379.52, 439.71), control1: q(367.28, 399.41), control2: q(366.85, 425.14))
        p.addCurve(to: q(393.55, 446.82), control1: q(383.27, 444.03), control2: q(388.35, 446.68))
        p.addCurve(to: q(408.1, 440.03), control1: q(399.11, 446.97), control2: q(403.98, 444.58))
        p.addCurve(to: q(406.03, 386.78), control1: q(421.43, 425.33), control2: q(419.89, 399.62))
        p.closeSubpath()
        return p
    }
}

struct PrestoSymbol: View {
    var mono: Color?

    var body: some View {
        if let mono {
            PrestoSymbolShape().fill(mono)
        } else {
            PrestoSymbolShape().fill(LinearGradient(
                stops: [.init(color: Color(Theme.rgb(0x11998E)), location: 0.00), .init(color: Color(Theme.rgb(0x38EF7D)), location: 0.50), .init(color: Color(Theme.rgb(0xB8F1CC)), location: 1.00)],
                startPoint: UnitPoint(x: 0.5, y: -0.02), endPoint: UnitPoint(x: 0.5, y: 1.02)))
        }
    }
}
