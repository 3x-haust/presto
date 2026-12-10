# Presto

비밀번호를 안 쳐도 짠 하고 들어가는 무료 오픈소스 비밀번호 관리자.

계획과 진행 상태: [docs/PLAN.md](docs/PLAN.md) · 배포: [docs/RELEASE.md](docs/RELEASE.md)

## 폴더
| 폴더 | 내용 |
|---|---|
| `core/` | 금고 형식·암호·병합·가져오기 (Rust) |
| `local/` | 기기 설정·키체인·세션·동기화·기기 연결 (앱과 CLI가 같이 씀) |
| `bridge/` | 앱 ↔ 브라우저 확장·CLI 연결 |
| `cli/` | `presto` 명령 |
| `desktop/` | 앱 (Tauri 2 + Svelte). 맥·iOS·안드로이드가 같은 화면을 씀 |
| `extension/` | 브라우저 확장 (Chrome·Firefox, MV3) |
| `ffi/` | 폰 자동 입력이 쓰는 Rust 라이브러리 (uniffi) |
| `mobile/device/` | 폰 앱의 키체인·생체 인증·클립보드·자동 입력 연결 (Tauri 플러그인) |
| `mobile/ios/`, `mobile/android/` | 시스템 자동 입력 확장 |
| `site/` | 소개 웹 (axolotl.zip/presto, [axolotl](https://github.com/3x-haust/axolotl) 사이트가 가져가서 띄움) |

## 개발
```sh
cd desktop && npm run tauri dev              # 맥 앱
cd desktop && npm run dev                    # 브라우저에서 화면만 (가짜 데이터)
cargo run -p presto-cli -- list              # CLI
```

폰 앱:
```sh
ffi/build-ios.sh && cd desktop && npx tauri ios build --debug --target aarch64-sim
ffi/build-android.sh && cd desktop && npx tauri android build --debug --target aarch64 --apk
```

폰은 컴퓨터 앱의 설정 › 동기화 › 기기 추가에 나오는 QR로 같은 금고를 받고, 같은 와이파이에서 맞춰요.

## 테스트
```sh
cargo test --workspace
cd desktop && npm run check
cd extension && npm test
```

금고 암호화·동기화·가져오기·복구 퍼징은 기본 테스트에서 각각 시드 64개를 검사해요. 더 오래 돌릴 때는 시작 시드와 개수를 지정해요. 실패한 사례는 해당 시드와 개수 1로 다시 실행할 수 있어요.

```sh
PRESTO_FUZZ_SEED=64 PRESTO_FUZZ_CASES=1024 cargo test -p presto-core --test fuzz_properties
```

여러 묶음을 이어 돌릴 때는 종료 시각(시간대 포함)을 정해요. 실행 파일은 시작할 때 한 번 빌드해요. 실패하면 해당 시드 범위를 출력하고 멈춰요.

```sh
python3 scripts/fuzz-core.py --until "$DEADLINE" --seed 1024 --batch-size 512
```

## 정리
```sh
scripts/tidy.sh          # 증분 캐시만 지움
scripts/tidy.sh --all    # 다시 만들 수 있는 빌드 결과 전부
```

## 바꾸는 방법

바꿀 때마다 기능 이름으로 브랜치(`feat/…`, `fix/…`)를 만들고, PR을 열어 `main`에 squash로 합쳐요. 커밋 메시지와 PR 제목은 [Conventional Commits](https://www.conventionalcommits.org)를 따라요(`feat(site): …`, `fix(desktop): …`, `chore: …`).
