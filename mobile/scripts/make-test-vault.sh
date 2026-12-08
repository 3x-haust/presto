#!/usr/bin/env bash
set -euo pipefail
unset RUSTUP_TOOLCHAIN CLAUDECODE PRESTO_AGENT

dir="${1:?usage: make-test-vault.sh <empty folder>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$dir"
export PRESTO_HOME="$dir" PRESTO_INSECURE_TEST_STORE=1 PRESTO_TEST_PASSWORD="${PRESTO_TEST_PASSWORD:-presto-test-pass}"
cargo build -q -p presto-cli --manifest-path "$root/Cargo.toml"
presto="$root/target/debug/presto"

secret="$("$presto" init --kit "$dir/kit.txt" | sed -n 's/^Secret key.*: \(P1-.*\)$/\1/p')"
add() { "$presto" add "$@" >/dev/null 2>&1; }
add login Naver --url https://nid.naver.com --set username=kim.presto --set password=naver-pass-1
PRESTO_TEST_LINE="otpauth://totp/GitHub:octo?secret=JBSWY3DPEHPK3PXP&issuer=GitHub" \
  add login GitHub --url https://github.com --set username=octo --set password=gh-pass-1 --totp-ask --favorite true
add login Coupang --url https://www.coupang.com --set username=kim@example.com --set password=cp-pass-1
add login Kakao --url https://accounts.kakao.com --set username=kim.kakao --set password=kakao-pass-1
add login Hanbit --url https://hanbit.co.kr --set username=010-1234-5678 --set password=hanbit-pass-1
add login Netflix --url https://www.netflix.com --set username=family@example.com --set password=nf-pass-1
add login "Example Bank" --url androidapp://com.example.bank --set username=kim-bank --set password=bank-pass-1
add login "Presto Test App" --url androidapp://dev.presto.testapp --set username=tester --set password=app-pass-1
add card "Presto Visa" --set "card number=4111111111111111" --set expiry=12/29

echo "PRESTO_TEST_VAULT=$dir/vault.presto"
echo "PRESTO_TEST_SECRET=$secret"
echo "PRESTO_TEST_PASSWORD=$PRESTO_TEST_PASSWORD"
