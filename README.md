# Presto

비밀번호를 안 쳐도 짠 하고 들어가는 무료 오픈소스 비밀번호 관리자.

계획과 진행 상태: [docs/PLAN.md](docs/PLAN.md)

## 지금 있는 것
- `core/`: 금고 형식·암호·병합·가져오기 (Rust)
- `cli/`: `presto` 명령

```sh
cargo run -p presto-cli -- init          # 금고 만들기 (비밀번호 두 번, 복구 키 파일 저장)
cargo run -p presto-cli -- add login GitHub --url github.com --set username=me --generate
cargo run -p presto-cli -- list
cargo run -p presto-cli -- import ~/Downloads/chrome-passwords.csv
cargo run -p presto-cli -- check
```

에이전트는 `presto list --json` / `show --json`으로 이름·사이트·라벨만 보고, 비밀 값은 받지 못해요.

## 테스트
```sh
cargo test --workspace
```
