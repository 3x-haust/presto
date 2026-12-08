# 배포

```sh
scripts/release.sh               # 맥 앱(dmg)·CLI·브라우저 확장·사이트 → dist/<버전>/
scripts/release.sh --universal   # 애플 실리콘 + 인텔
scripts/release.sh --mobile      # iOS 아카이브와 안드로이드 번들까지
scripts/tidy.sh                  # 빌드 캐시 정리 (--all: 다시 만들 수 있는 것 전부)
```

결과물마다 `SHA256SUMS`가 같이 나와요. 같은 커밋에서 다시 빌드하면 압축 파일 내용과 시간이 같아요(`SOURCE_DATE_EPOCH` = 커밋 시각, 경로는 `--remap-path-prefix`로 지움, `--locked`).

## 버전 올리기
`Cargo.toml`(workspace), `desktop/src-tauri/tauri.conf.json`, `desktop/package.json`, `extension/package.json`의 버전이 같아야 빌드돼요.

## 서명·공증 (환경 변수로만)
| 변수 | 쓰임 |
|---|---|
| `APPLE_SIGNING_IDENTITY` | `Developer ID Application: 이름 (팀ID)`. 맥 앱·CLI 서명. 팀 ID는 브리지가 상대 서명을 확인할 때도 씀 |
| `APPLE_API_ISSUER` `APPLE_API_KEY` `APPLE_API_KEY_PATH` | App Store Connect API 키로 공증 |
| `PRESTO_CHROME_STORE_ID` | 크롬 웹 스토어가 준 확장 ID. 개발 ID와 함께 허용됨 |
| `IOS_TEAM_ID` | iOS 팀. 있으면 App Store Connect용 .ipa, 없으면 시뮬레이터 빌드로 확인만 |
| `ANDROID_KEYSTORE` `ANDROID_KEYSTORE_PASSWORD` `ANDROID_KEY_ALIAS` | 안드로이드 업로드 키(.aab·.apk 서명). 없으면 서명 없이 나옴 |

서명 변수가 없으면 서명 없이 시험용으로 빌드돼요(맥에서 처음 열 때 경고가 나와요).

## 스토어
- 크롬 웹 스토어: `presto-extension-*-chrome.zip` (개발용 `key`는 빠져 있음). 스토어 ID를 받으면 `PRESTO_CHROME_STORE_ID`를 넣고 맥 앱을 다시 빌드
- 파이어폭스: `presto-extension-*-firefox.zip` (ID `presto@presto.dev`)
- 사이트: `presto-site-*.zip`을 정적 호스팅에 올림
- App Store: `Presto-*-ios.ipa` (자동 입력 확장 포함, 앱 그룹 `group.dev.presto`·키체인 그룹 `dev.presto.shared`를 개발자 계정에 먼저 등록)
- Play: `Presto-*-android.aab`

## 용량
- 의존성은 증분 상태·디버그 정보 없이 빌드(`Cargo.toml` 프로필), 출시 빌드는 심볼 제거
- `release.sh`는 끝나면 `tidy.sh`로 증분 캐시를 지움(`--keep`이면 남김)
- 모바일 빌드는 기기용 arm64만(안드로이드 에뮬레이터 시험 때만 x86_64)
