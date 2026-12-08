# CNS Remote 클라이언트 (RustDesk fork)

이 저장소는 [rustdesk/rustdesk](https://github.com/rustdesk/rustdesk)를 Fork해 만든 **CNSolution 사내 전용 원격 제어 클라이언트**입니다.
전체 계획은 `cnsolution89/CNSolution-Remote-Control` 저장소의 `docs/PLAN.md`를 참고하세요.

라이선스: AGPL-3.0 (원본과 동일). `LICENCE` 파일과 앱 안의 라이선스 고지는 지우지 않습니다.

## CNS 변경 사항

| 파일 | 내용 |
|---|---|
| `src/cns_config.rs` | 빌드할 때 받은 값으로 앱 이름, 서버 주소, 서버 키를 고정합니다. 사용자가 UI에서 바꿀 수 없고, 원본 업데이트 확인은 끕니다 |
| `src/common.rs` | `load_custom_client()` 맨 앞에서 `cns_config::apply()`를 호출합니다 |
| `src/lib.rs` | `cns_config` 모듈을 등록합니다 |
| `build.rs` | CNS 환경변수가 바뀌면 다시 빌드되도록 설정합니다 |
| `.github/workflows/cns-windows-build.yml` | Windows x64 빌드 워크플로입니다. 포터블 exe와 msi를 만듭니다 |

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
2. **Secret 등록**: Settings → Secrets and variables → Actions → **New repository secret**
   - `CNS_RENDEZVOUS_SERVER`: 예) `remote.회사도메인` 또는 서버 IP
   - `CNS_RS_PUB_KEY`: 서버의 `id_ed25519.pub` 내용
   - (선택) `CNS_RELAY_SERVER`
3. **실행**: Actions → **CNS Remote Windows build** → **Run workflow**
   - 수동 실행(`workflow_dispatch`) 워크플로는 **기본 브랜치(master)에 파일이 있어야** 목록에 나타납니다.
4. 빌드가 끝나면(약 40~60분) 실행 결과 화면 하단 **Artifacts**에서 `cns-remote-windows-x64`를 내려받습니다.
   - `CNSRemote-<버전>-x64.exe`: 설치 없이 실행하는 포터블 버전 (설치 메뉴도 들어 있음)
   - `CNSRemote-<버전>-x64.msi`: 설치 파일

> 코드 서명을 하지 않은 빌드라서, 처음 실행할 때 Windows SmartScreen 경고가 나올 수 있습니다. "추가 정보 → 실행"을 누르면 됩니다. 서명은 Phase 5에서 진행합니다.

## 원본(upstream) 업데이트 받기

GitHub 저장소 화면 → **Sync fork**를 누르거나, 원본의 안정 릴리스 태그를 기준으로 merge합니다. 충돌이 나면 위 표에 있는 파일만 확인하면 됩니다.
