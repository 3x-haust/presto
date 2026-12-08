import XCTest

final class AutofillUITests: XCTestCase {
    var env: [String: String] { ProcessInfo.processInfo.environment }

    override func setUpWithError() throws {
        continueAfterFailure = false
        guard env["PRESTO_TEST_VAULT"] != nil else { throw XCTSkip("run mobile/ios/scripts/test.sh") }
    }

    func launch(_ screen: String, extra: [String] = []) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = [
            "-presto-demo", screen,
            "-presto-vault", env["PRESTO_TEST_VAULT"]!,
            "-presto-secret", env["PRESTO_TEST_SECRET"]!,
            "-presto-password", env["PRESTO_TEST_PASSWORD"]!,
            "-AppleLanguages", "(en)",
        ] + extra
        app.launch()
        return app
    }

    func testUnlockWithPasswordThenFill() {
        let app = launch("unlock")
        let field = app.secureTextFields["password"]
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        field.tap()
        field.typeText("wrong password here")
        app.buttons["unlock"].tap()
        XCTAssertTrue(app.staticTexts["Incorrect vault password."].waitForExistence(timeout: 15))
        field.tap()
        field.typeText(env["PRESTO_TEST_PASSWORD"]!)
        app.buttons["unlock"].tap()
        let naver = app.buttons["item-Naver"]
        XCTAssertTrue(naver.waitForExistence(timeout: 15))
        naver.tap()
        XCTAssertTrue(app.staticTexts["result"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["result"].label.hasPrefix("filled kim.presto"))
    }

    func testOtherSiteNeedsConfirmation() {
        let app = launch("picker", extra: ["-presto-service", "login.example.org"])
        let search = app.textFields["search"]
        XCTAssertTrue(search.waitForExistence(timeout: 15))
        search.tap()
        search.typeText("hanbit")
        let hanbit = app.buttons["item-Hanbit"]
        XCTAssertTrue(hanbit.waitForExistence(timeout: 15))
        hanbit.tap()
        let confirm = app.buttons["Use and remember"]
        XCTAssertTrue(confirm.waitForExistence(timeout: 5))
        confirm.tap()
        XCTAssertTrue(app.staticTexts["result"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["result"].label.hasPrefix("filled 010-1234-5678"))
    }

    func testSavePasskey() {
        let app = launch("passkey-create")
        let save = app.buttons["save-passkey"]
        XCTAssertTrue(save.waitForExistence(timeout: 15))
        save.tap()
        XCTAssertTrue(app.staticTexts["result"].waitForExistence(timeout: 5))
        XCTAssertEqual(app.staticTexts["result"].label, "passkey saved to GitHub")
    }

    func testSignInWithPasskey() {
        let app = launch("passkey-sign-in")
        let row = app.buttons.containing(NSPredicate(format: "label CONTAINS 'Passkey'")).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 15))
        row.tap()
        XCTAssertTrue(app.staticTexts["result"].waitForExistence(timeout: 5))
        XCTAssertEqual(app.staticTexts["result"].label, "signed in to github.com as octo")
    }

    func testOneTimeCode() {
        let app = launch("codes", extra: ["-presto-service", "github.com"])
        let gh = app.buttons["item-GitHub"]
        XCTAssertTrue(gh.waitForExistence(timeout: 15))
        gh.tap()
        XCTAssertTrue(app.staticTexts["result"].waitForExistence(timeout: 5))
        XCTAssertEqual(app.staticTexts["result"].label, "code 6 digits")
    }
}
