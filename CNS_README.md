# CNS Remote 클라이언트 (RustDesk fork)

이 저장소는 [rustdesk/rustdesk](https://github.com/rustdesk/rustdesk)를 Fork해 만든 **CNSolution 사내 전용 원격 제어 클라이언트**입니다.
전체 계획은 `cnsolution89/CNSolution-Remote-Control` 저장소의 `docs/PLAN.md`를 참고하세요.

라이선스: AGPL-3.0 (원본과 동일). `LICENCE` 파일과 앱 안의 라이선스 고지는 지우지 않습니다.

## CNS 변경 사항

| 파일 | 내용 |
|---|---|
| `src/cns_config.rs` | 빌드할 때 받은 값으로 앱 이름, 서버 주소, 서버 키를 고정합니다. 사용자가 UI에서 바꿀 수 없고, 원본 업데이트 확인은 끕니다 |
| `src/cns_config.rs` (기기 ID, v1.1.0) | RustDesk와 겹치지 않는 **CNS 전용 ID**(9자리, 600000000~999999999)를 항상 씁니다. 원본은 MAC 주소로 ID를 만들어 같은 PC의 RustDesk와 ID가 같았습니다. 새 설치는 처음부터 전용 ID, v1.0.0에서 업데이트한 PC는 ID가 한 번 바뀝니다. RustDesk를 먼저 설치했든 나중에 설치했든 겹치지 않습니다 |
| `src/cns_config.rs` (기능 정리, v1.2.0) | 원격 제어·파일 전송·PC 제어만 남깁니다. 원격 프린터·카메라·터미널·TCP 터널링을 끄고(`enable-*` = N) 메뉴를 숨깁니다. 계정·주소록·액세스 가능한 장치(유료 서버 전용)도 끕니다 |
| `flutter/lib/desktop/...` (화면, v1.2.0) | 홈 화면: "이 PC" 카드와 "다른 PC에 접속" 카드, 카드형 "내 PC" 목록([원격 제어] [파일]). 남색 제목 줄, 톱니바퀴 설정 버튼, 원격 화면 도구막대(남색 바, 외곽선 아이콘). 새 문구는 `src/lang/ko.rs`, `en.rs`의 `cns_*` 키입니다 |
| `src/common.rs` | `load_custom_client()` 맨 앞에서 `cns_config::apply()`를 호출합니다 |
| `src/lib.rs` | `cns_config` 모듈을 등록합니다 |
| `build.rs` | CNS 환경변수가 바뀌면 다시 빌드되도록 설정합니다 |
| `.github/workflows/cns-windows-build.yml` | Windows x64 빌드 워크플로입니다. 포터블 exe와 msi를 만듭니다 |

### Phase 3 브랜딩 (UI)

| 파일 | 내용 |
|---|---|
| `src/cns_config.rs` | 화면 옵션 추가: "Powered by RustDesk" 숨김, 서버 설정 화면 숨김 (서버는 빌드 때 고정되므로) |
| `res/icon.ico`, `flutter/windows/runner/resources/app_icon.ico` | exe, 설치 파일, 창 아이콘 → CNS 아이콘 |
| `res/tray-icon.ico` | 트레이 아이콘 → CNS 아이콘 |
| `res/*.png` | 각 크기별 PNG 아이콘 → CNS 아이콘 |
| `flutter/assets/icon.png`, `icon.svg` | 화면 안 앱 아이콘 (탭, 연결 관리 창) |
| `flutter/assets/logo_light.png`, `logo_dark.png` | 홈 화면 상단 가로 로고 (라이트/다크 테마). 이 파일이 있으면 원본 코드가 자동으로 표시합니다 |
| `flutter/lib/common.dart` | 테마 색상: 파란색 → CNS 네이비 계열 (`cnsNavy #002078`, 강조색 `#1C46B8`) |
| `flutter/lib/desktop/pages/desktop_setting_page.dart` | About 화면: RustDesk 웹사이트, 개인정보 링크, 고지 블록 제거. 아래쪽에 작은 한 줄 고지만 표시 (원저작권, AGPL-3.0, 소스 주소). **현장 PC 등에 배포하므로 이 한 줄은 지우지 않습니다** |
| `flutter/lib/desktop/pages/connection_page.dart` | 공용 서버 사용 시 하단에 뜨는 "서버를 설치하세요" 안내(rustdesk.com/pricing 링크) 숨김 |
| `flutter/lib/common.dart` (다크 테마) | 다크 테마의 선택색을 앰버 `#FFC000`(RGB 255,192,0)으로 변경 (`MyTheme.darkSelection`, `MyTheme.selection(context)`). 라디오, 체크박스, 스위치, 설정 메뉴의 선택 항목, 선택된 탭 아이콘에 적용 |
| `flutter/lib/desktop/widgets/tabbar_widget.dart` | 제목 표시줄: 로고 대신 "CNSolution Remote Control" 글자 표시(`showTitle`), 제목 영역 너비 지정(`titleAreaWidth`) |
| `flutter/lib/desktop/pages/desktop_tab_page.dart` | 메인 창 제목 표시줄 설정. 제목 영역을 201px(홈 화면 왼쪽 영역 200 + 구분선 1)로 맞춰 첫 탭이 구분선에서 시작 |
| `flutter/lib/desktop/pages/server_page.dart`, `desktop_home_page.dart` | 연결 관리 창 헤더, 홈 화면 카드의 색상을 CNS 네이비 계열로 변경 |

아이콘과 로고 원본은 `CNSolution-Remote-Control` 저장소의 `branding/`에서 만듭니다. `.gitignore`가 `*png`를 무시하므로, 새 PNG는 `git add -f`로 추가해야 합니다.

원본 업데이트를 받아올 때 충돌을 줄이려고, 원본 코드 수정은 위의 몇 줄로만 제한합니다.

### 빌드 환경변수

| 변수 | 의미 | 기본값 |
|---|---|---|
| `CNS_APP_NAME` | 앱 이름. exe 파일명, Windows 서비스명, 설치 폴더에 쓰입니다. **공백 없이** 써야 합니다 | `CNSRemote` |
| `CNS_RENDEZVOUS_SERVER` | ID 서버 주소. 도메인을 권장합니다 | 없음 (원본 동작) |
| `CNS_RELAY_SERVER` | 릴레이 서버 주소. 비우면 ID 서버와 같은 주소를 씁니다 | 없음 |
| `CNS_RS_PUB_KEY` | 서버 공개키. 서버의 `data/id_ed25519.pub` 내용입니다 | 없음 |

## GitHub Actions로 빌드하기

1. **Actions 켜기**: 저장소 → **Actions** 탭 → "I understand my workflows, go ahead and enable them"을 누릅니다.
   - 원본에 있던 다른 워크플로(nightly, ci 등)도 함께 켜집니다. 이 워크플로들은 서명 키 같은 RustDesk 전용 secret이 없어서 실패할 수 있습니다. 쓰지 않을 워크플로는 Actions 탭에서 각각 **Disable workflow**로 꺼두는 것을 권장합니다.
2. **서버 선택**
   - **RustDesk 공용 서버 사용 (현재 방식, 무료, 설정 없음)**: Secret을 등록하지 않습니다.
   - **자체 서버 사용**: Settings → Secrets and variables → Actions → **New repository secret**에서 등록합니다.
     - `CNS_RENDEZVOUS_SERVER`: 예) DDNS 주소, Tailscale IP, 서버 IP
     - `CNS_RS_PUB_KEY`: 서버의 `id_ed25519.pub` 내용
     - (선택) `CNS_RELAY_SERVER`
     - 두 값은 **둘 다 넣거나 둘 다 비워야** 합니다. 하나만 넣으면 빌드가 실패합니다.
3. **실행**: Actions → **CNS Remote Windows build** → **Run workflow**
   - 수동 실행(`workflow_dispatch`) 워크플로는 **기본 브랜치(master)에 파일이 있어야** 목록에 나타납니다.
4. 빌드가 끝나면(캐시 없이 약 40~60분) 실행 결과 화면 하단 **Artifacts**에서 `cns-remote-windows-x64`를 내려받습니다.
   - `CNSRemote-<버전>-x64.exe`: 설치 없이 실행하는 포터블 버전 (설치 메뉴도 들어 있음)
   - `CNSRemote-<버전>-x64.msi`: 설치 파일

캐시: 같은 브랜치에서 두 번째 빌드부터 약 절반으로 줄어듭니다. 캐시는 브랜치별로 저장되고, 7일 동안 쓰지 않으면 지워집니다.

## 릴리즈 (정식 배포본)

Artifacts는 90일 뒤 삭제됩니다. 현장 PC에 배포할 버전은 **Release**로 만들어 영구 보관합니다.

1. 수정 사항을 PR로 **master에 merge**합니다.
2. Actions → **CNS Remote Windows build** → **Run workflow**
   - Branch: **master**
   - `release_tag`: 예) `v1.0.0` (형식은 `v숫자.숫자.숫자`)
3. 빌드가 끝나면 저장소 오른쪽의 **Releases**에 `CNS Remote v1.0.0`이 생깁니다.
   - exe, msi가 첨부되고, GitHub가 같은 시점의 소스코드 압축 파일을 자동으로 붙입니다 (AGPL 소스 제공).
4. 다음 버전은 숫자를 올립니다. 작은 수정은 `v1.0.1`, 기능 추가는 `v1.1.0`입니다. 같은 태그는 다시 쓸 수 없습니다.

- `release_tag`를 비우면 지금처럼 테스트 빌드(Artifacts만)입니다.
- master가 아닌 브랜치에서 `release_tag`를 넣으면 빌드가 바로 실패합니다 (실수 방지).
- 파일 이름의 `1.5.4`는 기반이 된 RustDesk 버전입니다. CNS 버전은 Release 태그(`v1.0.0`)로 구분합니다.

> 코드 서명을 하지 않은 빌드라서, 처음 실행할 때 Windows SmartScreen 경고가 나올 수 있습니다. "추가 정보 → 실행"을 누르면 됩니다. 서명은 Phase 5에서 진행합니다.

## 원본(upstream) 업데이트 받기

GitHub 저장소 화면 → **Sync fork**를 누르거나, 원본의 안정 릴리스 태그를 기준으로 merge합니다. 충돌이 나면 위 표에 있는 파일만 확인하면 됩니다.
