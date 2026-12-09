import SwiftUI

struct AutofillRoot: View {
    @ObservedObject var model: AutofillModel

    var body: some View {
        VStack(spacing: 0) {
            SheetBar(onCancel: model.cancel)
            Group {
                switch model.phase {
                case .locked: UnlockView(model: model)
                case .offerBiometric: BiometricOfferView(model: model)
                case .picking: PickerView(model: model)
                case .passkeyCreate: PasskeySaveView(model: model)
                case .configured: ConfiguredView(model: model)
                case .failed(let text): FailedView(text: text)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .background(Theme.background.ignoresSafeArea())
        .tint(Theme.accent)
    }
}

struct UnlockView: View {
    @ObservedObject var model: AutofillModel
    @State private var password = ""
    @FocusState private var focused: Bool

    var body: some View {
        ScrollView {
            VStack(spacing: 18) {
                PrestoMark(size: 48).padding(.top, 32)
                VStack(spacing: 4) {
                    Text(L("unlock.title")).font(.title3.weight(.semibold))
                    Text(model.unlockSubtitle)
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                        .multilineTextAlignment(.center)
                }
                if model.biometricReady {
                    PrimaryButton(title: L("unlock.with", Biometry.name), systemImage: Biometry.symbol, busy: model.busy) {
                        model.unlockWithBiometrics()
                    }
                    .accessibilityIdentifier("unlock-biometric")
                }
                VStack(spacing: 12) {
                    SecureField(L("unlock.password"), text: $password)
                        .textContentType(.password)
                        .focused($focused)
                        .submitLabel(.go)
                        .onSubmit { model.unlock(password: password) }
                        .padding(.horizontal, 14)
                        .frame(minHeight: 48)
                        .background(Theme.card, in: RoundedRectangle(cornerRadius: Theme.radius, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: Theme.radius, style: .continuous)
                            .strokeBorder(focused ? Theme.focus : Color(UIColor.separator), lineWidth: focused ? 2 : 0.5))
                        .accessibilityIdentifier("password")
                    let button = { model.unlock(password: password) }
                    if model.biometricReady {
                        SecondaryButton(title: L("unlock.button"), action: button)
                            .accessibilityIdentifier("unlock")
                    } else {
                        PrimaryButton(title: model.busy ? L("unlock.working") : L("unlock.button"),
                                      busy: model.busy, action: button)
                            .accessibilityIdentifier("unlock")
                    }
                }
                if let error = model.error {
                    Label(error, systemImage: "exclamationmark.circle")
                        .font(.footnote)
                        .foregroundStyle(Theme.danger)
                        .multilineTextAlignment(.center)
                        .accessibilityIdentifier("error")
                }
            }
            .padding(.horizontal, 24)
            .padding(.bottom, 24)
        }
        .scrollDismissesKeyboard(.interactively)
        .onChange(of: model.error) { _, e in if e != nil { password = "" } }
        .onDisappear { password = "" }
    }
}

struct BiometricOfferView: View {
    @ObservedObject var model: AutofillModel

    var body: some View {
        VStack(spacing: 20) {
            Spacer()
            Image(systemName: Biometry.symbol)
                .font(.system(size: 44, weight: .ultraLight))
                .foregroundStyle(.secondary)
            VStack(spacing: 6) {
                Text(L("bio.offerTitle", Biometry.name)).font(.title3.weight(.semibold))
                Text(L("bio.offerBody", Biometry.name, model.store?.passwordCheckDays ?? PrestoConfig.defaultPasswordCheckDays))
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
            }
            Spacer()
            VStack(spacing: 10) {
                PrimaryButton(title: L("bio.enable")) { model.answerBiometric(enable: true) }
                    .accessibilityIdentifier("bio-enable")
                Button(L("common.notNow")) { model.answerBiometric(enable: false) }
                    .frame(minHeight: 44)
                    .accessibilityIdentifier("bio-later")
            }
        }
        .padding(24)
    }
}

struct PickerView: View {
    @ObservedObject var model: AutofillModel

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 6) {
                Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
                TextField(L("picker.search"), text: $model.query)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .accessibilityIdentifier("search")
            }
            .padding(.horizontal, 10)
            .frame(minHeight: 36)
            .background(Theme.quiet, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
            .padding(.horizontal, 16)
            .padding(.bottom, 8)

            List {
                if !model.passkeys.isEmpty {
                    Section {
                        ForEach(model.passkeys, id: \.credentialId) { p in
                            Button { model.pickPasskey(p) } label: {
                                ItemRow(title: p.title, subtitle: p.userName, badge: L("picker.badgePasskey"), symbol: "person.badge.key")
                            }
                        }
                    } header: {
                        SectionTitle(text: L("passkey.signInTitle", model.siteName))
                    }
                }
                Section {
                    if model.matching.isEmpty {
                        EmptyMatch(model: model)
                    }
                    ForEach(model.matching, id: \.id) { item in
                        Button { model.pick(item) } label: { row(item) }
                            .accessibilityIdentifier("item-\(item.title)")
                    }
                } header: {
                    SectionTitle(text: L("picker.thisSite", model.siteName))
                }
                if !model.others.isEmpty {
                    Section {
                        ForEach(model.others, id: \.id) { item in
                            Button { model.pick(item) } label: { row(item) }
                                .accessibilityIdentifier("item-\(item.title)")
                        }
                    } header: {
                        SectionTitle(text: model.wantsCodes ? L("picker.codesAll") : L("picker.all"))
                    }
                }
                if let error = model.error {
                    Text(error).font(.footnote).foregroundStyle(Theme.danger)
                }
            }
            .listStyle(.insetGrouped)
            .contentMargins(.horizontal, 16, for: .scrollContent)
            .scrollContentBackground(.hidden)
        }
        .confirmationDialog(
            model.linkCandidate.map { L("picker.linkTitle", $0.title, model.siteName) } ?? "",
            isPresented: Binding(get: { model.linkCandidate != nil }, set: { if !$0 { model.linkCandidate = nil } }),
            titleVisibility: .visible
        ) {
            Button(L("picker.linkConfirm")) { model.confirmLink() }
            Button(L("common.cancel"), role: .cancel) { model.linkCandidate = nil }
        } message: {
            Text(L("picker.linkBody", model.siteName))
        }
    }

    @ViewBuilder
    private func row(_ item: ItemSummary) -> some View {
        if model.wantsCodes, let code = model.code(for: item) {
            TimelineView(.periodic(from: .now, by: 1)) { _ in
                let live = model.code(for: item) ?? code
                ItemRow(title: item.title, subtitle: item.username ?? item.sites.first ?? "",
                        code: live)
            }
        } else {
            ItemRow(title: item.title, subtitle: item.username ?? item.sites.first ?? "",
                    badge: item.hasTotp ? L("picker.badge2fa") : (item.passkeys > 0 ? L("picker.badgePasskey") : nil))
        }
    }
}

struct SectionTitle: View {
    let text: String
    var body: some View {
        Text(text)
            .font(.footnote.weight(.semibold))
            .foregroundStyle(.secondary)
            .textCase(nil)
    }
}

struct EmptyMatch: View {
    @ObservedObject var model: AutofillModel

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if !model.query.isEmpty {
                Text(L("picker.noResults", model.query)).font(.subheadline.weight(.semibold))
            } else if model.others.isEmpty {
                Text(L("picker.vaultEmpty")).font(.subheadline)
            } else {
                Text(L("picker.emptyTitle", model.siteName)).font(.subheadline.weight(.semibold))
                Text(L("picker.emptyBody")).font(.footnote).foregroundStyle(.secondary)
            }
        }
        .padding(.vertical, 6)
    }
}

struct ItemRow: View {
    let title: String
    let subtitle: String
    var badge: String?
    var symbol: String?
    var code: OneTimeCode?

    var body: some View {
        HStack(spacing: 12) {
            Monogram(title: title, symbol: symbol)
            VStack(alignment: .leading, spacing: 1) {
                Text(title).font(.body).foregroundStyle(Color.primary).lineLimit(1)
                if !subtitle.isEmpty {
                    Text(subtitle).font(.footnote).foregroundStyle(Color.secondary).lineLimit(1)
                }
            }
            Spacer(minLength: 8)
            if let code {
                HStack(spacing: 8) {
                    Text(spaced(code.code))
                        .font(.system(.body, design: .monospaced).weight(.semibold))
                        .foregroundStyle(Color.primary)
                    CodeRing(seconds: Double(code.secondsLeft), period: Double(code.period))
                }
                .accessibilityElement(children: .combine)
                .accessibilityLabel(L("picker.secondsLeft", Int(code.secondsLeft)))
            } else if let badge {
                Text(badge)
                    .font(.caption2.weight(.medium))
                    .padding(.horizontal, 6).padding(.vertical, 2)
                    .foregroundStyle(Color.secondary)
                    .background(Theme.quiet, in: Capsule())
            }
        }
        .padding(.vertical, 1)
        .contentShape(Rectangle())
    }

    private func spaced(_ c: String) -> String {
        guard c.count == 6 else { return c }
        return String(c.prefix(3)) + " " + String(c.suffix(3))
    }
}

struct PasskeySaveView: View {
    @ObservedObject var model: AutofillModel

    var body: some View {
        guard case .passkeyCreate(let rp, let user, _, _, _, _) = model.request else { return AnyView(EmptyView()) }
        return AnyView(ScrollView {
            VStack(spacing: 20) {
                Monogram(title: rp, symbol: "person.badge.key", size: 52)
                    .padding(.top, 20)
                VStack(spacing: 4) {
                    Text(L("passkey.saveTitle", rp)).font(.title3.weight(.semibold)).multilineTextAlignment(.center)
                    Text(L("passkey.saveBody", Biometry.name))
                        .font(.subheadline).foregroundStyle(.secondary).multilineTextAlignment(.center)
                }
                VStack(spacing: 0) {
                    LabeledRow(label: L("passkey.user"), value: user)
                    Divider().padding(.leading, 16)
                    Menu {
                        ForEach(model.saveTargets, id: \.id) { t in
                            Button(t.title + (t.username.map { " · \($0)" } ?? "")) { model.saveTarget = t.id }
                        }
                        Button(L("passkey.newLogin")) { model.saveTarget = nil }
                    } label: {
                        HStack {
                            Text(L("passkey.saveTo")).foregroundStyle(.primary)
                            Spacer()
                            Text(model.saveTargets.first(where: { $0.id == model.saveTarget })?.title ?? L("passkey.newLogin"))
                                .foregroundStyle(.secondary)
                            Image(systemName: "chevron.up.chevron.down").font(.caption).foregroundStyle(.secondary)
                        }
                        .padding(.horizontal, 16)
                        .frame(minHeight: 44)
                    }
                    .accessibilityIdentifier("save-to")
                }
                .background(Theme.card, in: RoundedRectangle(cornerRadius: Theme.radius, style: .continuous))
                if let error = model.error {
                    Text(error).font(.footnote).foregroundStyle(Theme.danger).multilineTextAlignment(.center)
                }
                PrimaryButton(title: L("passkey.save")) { model.savePasskey() }
                    .accessibilityIdentifier("save-passkey")
            }
            .padding(24)
        })
    }
}

struct LabeledRow: View {
    let label: String
    let value: String
    var body: some View {
        HStack {
            Text(label)
            Spacer()
            Text(value).foregroundStyle(.secondary).lineLimit(1)
        }
        .padding(.horizontal, 16)
        .frame(minHeight: 44)
    }
}

struct ConfiguredView: View {
    @ObservedObject var model: AutofillModel

    var body: some View {
        VStack(spacing: 18) {
            Spacer()
            PrestoMark(size: 56)
            Text(L("config.title")).font(.title3.weight(.semibold))
            Text(L("config.body")).font(.subheadline).foregroundStyle(.secondary).multilineTextAlignment(.center)
            Spacer()
            PrimaryButton(title: L("common.done")) { model.finishConfiguration() }
                .accessibilityIdentifier("done")
        }
        .padding(24)
    }
}

struct FailedView: View {
    let text: String
    var body: some View {
        VStack(spacing: 14) {
            Spacer()
            Image(systemName: "exclamationmark.triangle").font(.system(size: 36, weight: .light)).foregroundStyle(.secondary)
            Text(text).multilineTextAlignment(.center).foregroundStyle(.secondary)
                .accessibilityIdentifier("failed")
            Spacer()
        }
        .padding(24)
    }
}
