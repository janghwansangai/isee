# HANDOFF — iSee
> 기준: 2027-01-01 · v0.1.20 공개 직후 (커밋은 git log 맨 위) · 상태: 작업 중
> 다음 AI에게: 이 파일만 읽고 '다음 할 일' 1번부터 시작. 파일은 '수정 지도'에 있는 것부터 필요할 때만 연다.

## 한 줄 요약
교사(다있쌤 로디)가 학생 사진을 빠르게 보고·고르고·정리·인쇄하는 무료 윈도우·맥 사진 뷰어 (Rust + Tauri 2 + Svelte 5). 사용자와는 항상 한국어로.

## 빠른 시작
- 시험: `cargo test --workspace` · `npm --prefix app run check` · `cargo clippy -p isee-app` (경고 32개는 예전부터 있음, 새로 늘리지 말 것)
- 개발 실행: `npm --prefix app run tauri dev` (확인 필요: 지금까지는 아래 시험용 앱 방식으로 확인)
- 배포: README "새 버전 내보내기" (공개 뒤 확인: latest.json 버전·내려받기 200·dmg 서명 certificate root `H"96db2e10faef00c49a901789a273f6cc27fb977d"`, 그다음 docs/PLAN.md 상태 줄과 site/index.html 기본 버전을 올려 커밋·사이트 배포) — Cargo.toml `[workspace.package] version` + `app/src-tauri/tauri.conf.json` version 올림 → 커밋 → `git tag vX.Y.Z` → main·태그 push → GitHub Actions가 릴리스 초안(주인만 봄) 생성 → `scripts/publish.sh vX.Y.Z`로 공개 저장소 `janghwansangai/isee-releases`에 올림
- 소개 사이트: `site/` → 저장소 루트에서 `npx -y wrangler@4.155.0 deploy` → https://isee-app.janhan97.workers.dev

## 현재 상태
- ✅ 완료: v0.1.13 공개(2026-11-20: 도구 막대로 창 옮기기 권한, 윈도우 드라이브 탐색기 이름, 위치 목록 폭 끌어 조절). 그 전: v0.1.12(2026-11-14: 얼굴 인식률 개선 — 눈·코·입 위치 다시 잡기·원본 크기 지문·같은 사진 두 얼굴 묶기 금지, 측정은 BENCH 9-2와 `isee-bench face-lab`). 그 전: v0.1.11(2026-11-02: 보안 점검 반영 — zip 9.2.2, 액션 커밋 고정, site/_headers, 인쇄 한도, 새 폴더 이름 검사). 그 전: 사진 인쇄(0.1.10), 업데이트 확인 안내(0.1.9), 클라우드 사진 내려받아 분석·다운로드 제거(0.1.8), 오류 신고(0.1.7). 사이트 기본 버전 0.1.17.
- ✅ v0.1.15 공개 (2026-12-24, 맥 시험용 앱에서 확인): 새 화면(시안 A: 도구 막대 묶음·작업 막대·크기·형식 창·밝은 화면, `docs/UI-REDESIGN.md`), 컴퓨터 성능 맞춤(`isee_core::sys`), 의존성 취약점 0, DB 손상 복구·설정 안전 저장·화면 오류 울타리(`Safe.svelte`), 기록은 BENCH 10장.
- ✅ v0.1.14 공개 (2026-11-20, 맥 시험용 앱에서 확인): ① PR #1 합침 — 파일 복사·잘라내기·붙여넣기 ⌘C·⌘X·⌘V(윈도우 Ctrl), Finder↔iSee 클립보드(윈도우 CF_HDROP은 CI 빌드만). ② 인물: 이름 없는 인물 "제외"(숨은 사람 people.hidden, 목록 맨 아래 "제외한 인물"에서 되돌림, ⌘·Shift-클릭 여러 명), 인물별 폴더로 복사할 인물 고르기 + 같은 이름 폴더면 덮어쓰기/이름 바꾸기(organize::apply_with, 덮어쓴 원래 파일은 휴지통→되돌리기로 복원, 같은 사진은 건너뜀). ③ 얼굴 분석 기록 유지: 예전 판 열쇠도 인정(photo_keys), photos에 size·mtime, 복사·옮긴 사진은 이름·크기·수정 시각으로 찾아 결과 이어받기(reuse), 앱에서 옮기면 열쇠도 새 경로로(rename), 켤 때 fill_file_info. ④ 고르기: 폴더 격자 빈 곳에서 끌어 상자 선택, 인물 얼굴 격자 Shift-클릭·끌기 선택. ⑤ 정보 칸 GPS 0/0(NaN→null) 때문에 화면 전체가 빈 화면이 되던 버그 고침(info.rs, InfoPanel).
- ✅ v0.1.16 공개 (2026-12-29): **월별 정리** (맥 시험용 앱에서 확인 — 미리보기·이동·복사·⌘Z 되돌리기·우클릭·도구 막대·설명서). 정리 묶음 "월별 정리"(⌘⇧M)·메뉴 정리·우클릭 "월별로 정리…" → `OrganizeView` month 모드(규칙 "{년}-{월}" 고정, 장소·이벤트 칸 숨김). 날짜·장소별 정리 설정은 그대로: `organize_plan(remember=false)`, 이동/복사는 `month_copy`로 따로 기억. 시험 `organize::tests::month_folders`. ⌘⇧M 키 직접 누르기·윈도우는 확인 전.
- ✅ v0.1.17 공개 (2026-12-29, 맥 시험용 앱에서 확인): ① **월별 정리 메뉴를 걷어 냄** — 날짜·장소별 정리 › 기준 날짜 › 규칙 "년-월 (월별)"과 같은 일이라 합침(⌘⇧M·우클릭·도구 막대 항목·month 모드·`month_copy`·`organize_plan` remember 인자 삭제, 시험 month_folders는 남김). ② **빠른 고르기 중 비교**: P를 누르면 다음 사진으로 넘어가 고른 사진이 늘 1장이라 비교가 꺼져 있었음 → `store.compareTargets()`가 2장 미만 골랐으면 남김(P) 사진으로 비교(도구 막대·작업 막대 "남김 비교"·C 키). ③ **구글 드라이브 휴지통**: 맥이 File Provider 드라이브에서 Finder 등 몇몇 앱에만 trashItem을 허락하고 iSee엔 513(접근 권한 없음)으로 거절 → `fsops::trash_impl`이 그 드라이브 맨 위 `.Trash`(맥이 알려 주는 휴지통 위치, ~/Library/CloudStorage/ 안일 때만)로 직접 옮김. 드라이브 웹 휴지통으로 가고 ⌘Z 되돌리기도 됨(실제 확인). 시험용 앱은 `open`으로 띄워야 재현됨(터미널에서 바로 실행하면 Claude의 권한을 물려받아 됨). ④ `decode::imageio::Cf::new`의 `then_some(Self(r))`가 null에도 CFRelease(NULL)로 꺼지던 것 → `then(||…)` (맥 27에서 덜 받은 JPEG로 broken_files_do_not_crash 시험이 꺼졌음). 윈도우 구글 드라이브(G: 가상 드라이브) 삭제는 확인 전. ⑤ **폴더 만들기·지우기** (사진 목록 화면): 왼쪽 폴더 목록 우클릭 → 이 폴더 안에 새 폴더… · 이름 바꾸기… · Finder에서 보기 · 휴지통으로 이동(확인 창, ⌘Z 되돌리기), 사진 목록 빈 곳 우클릭 → 새 폴더…(⌘⇧N) · 이 폴더에 붙여넣기 · Finder에서 보기. Rust `menu::folder_menu` + 명령 `folder_menu`(id `tree:*`는 App `onTree`, 대상은 `store.treeTarget`). 폴더가 바뀌면 `store.treeTick++` → 펼친 TreeNode가 하위 폴더를 다시 읽음(`treeReveal`이면 펼침). 보고 있던 폴더를 지우면 상위로, 이름을 바꾸면 바뀐 경로로 다시 엶. **중요한 폴더 보호** `fsops::protected_dir`(홈·데스크탑·문서·다운로드·사진 등 홈 바로 아래 기본 폴더, 드라이브·/Volumes 맨 위, CloudStorage 계정·'내 드라이브' 층, 윈도우 G:\My Drive 등) → lib.rs `protected()`로 휴지통·이름 바꾸기·옮기기·잘라 붙여넣기 거절, 메뉴에서도 흐리게. 시험용 앱에서 만들기·이름 바꾸기·휴지통·되돌리기·데스크탑 흐림 모두 확인. 윈도우는 확인 전. ⑥ **휴지통 보기**: 휴지통으로 보낸 뒤 알림에 '휴지통 보기' 단추 + 파일 › '휴지통 열기 (지운 파일 보기)'(메뉴 id `open_trash` — `show_`로 시작하면 menu::on_event가 체크 항목으로 여겨 화면에 안 보냄). 명령 `show_trash`: 맥은 마지막으로 보낸 파일(`last_trashed`, config 폴더 `last_trashed.json`에 남겨 다시 켜도 씀)을 NSWorkspace `activateFileViewerSelectingURLs`로 골라 보여 줌 → Finder가 '통합 휴지통'을 열어 구글 드라이브에서 지운 것도 함께 보임. 그 파일이 없으면 `selectFile:inFileViewerRootedAtPath:`로 ~/.Trash 폴더(이 맥 파일만 보임 — Dock 휴지통도 같아서 사용자가 드라이브에서 지운 파일을 못 찾았던 것). `open ~/.Trash`는 iSee에서 조용히 아무것도 안 함(쓰지 말 것). 윈도우는 `explorer shell:RecycleBinFolder`(파일 골라 보이기 없음, 확인 전).
- ✅ v0.1.20 공개 (2027-01-01, 맥 시험용 앱에서 확인): **다운로드 제거가 macOS에 거절되면 Finder로 안내** — `cloud::evict`가 257·513을 `EvictError.denied`로 가리고 `Evicted.denied/folders/provider`를 돌려줌 → `store.evictInFinder`가 까닭을 알리고 명령 `reveal_paths`로 폴더를 골라 둔 채 Finder를 연다. CloudBar는 창이 다시 앞에 오면 받은 사진 수를 다시 셈. 설치된 iSee에서의 실제 동작(사용자 PC)은 확인 전, 윈도우는 해당 없음(CAN_EVICT false).
- ✅ v0.1.19 공개 (2026-12-31, 맥 시험용 앱에서 확인): **고르기 메뉴 "남김·버림 지우기 (U)"**(Toolbar pickItems, `ctx:flag:0`), U·0으로 지우면 빠른 고르기에서도 그 사진에 머묾(App `markAndAdvance`). **묶음 메뉴 제목 줄**은 아이콘 상자 없이(ToolMenu `.head`/`.hic`). **폴더 지울 때 안 보이는 파일 경고**: `store.confirmTrash(paths, { folders })` → 명령 `peek_folders`(isee-core `listing::peek_folders`, 하위 폴더 포함, 숨김·시스템 파일 제외, 1.5초·20만 개 한도) → 확인 창에 "폴더 안: …"과, 보기에서 꺼 둔 종류 파일이 있으면 빨간 경고(이름 3개 + 외 N건). 그때는 `confirm_trash`가 꺼져 있어도 묻고(`ask:false`, 체크 상자 대신 "이번만 묻습니다") 취소 단추에 포커스. 윈도우는 확인 전.
- ✅ v0.1.18 공개 (2026-12-30, 맥 시험용 앱에서 확인): **휴지통으로 보내기 전에 묻기** — 설정 `confirm_trash`(기본 켜짐). 모든 휴지통 보내기(Delete·메뉴·우클릭·작업 막대·폴더 목록·버린 사진 모두·비교 "나머지 휴지통"·비슷한 사진 정리)가 `store.confirmTrash()`를 거쳐 앱 안 확인 창(Dialogs `confirmTrash`, Enter 보내기·Esc/바깥 누름 취소)을 띄움. 창의 "다음부터 묻지 않고 바로 휴지통으로"를 켜고 보내면 꺼짐, 파일 메뉴 체크 항목 "휴지통으로 보내기 전에 묻기"(id `confirm_trash`)로 다시 켬. 끄면 폴더도 묻지 않음(예전엔 폴더만 늘 물었음). 윈도우는 확인 전.
- ❌ 막힘: 사용자 윈도우 PC에서 "업데이트 확인"이 한참 뒤 실패(맥은 0.13초). 학교망 GitHub 차단·프록시 의심, 실패 창의 "자세한 내용" 문구를 아직 못 받음.

## 다음 할 일 (우선순위순)
1. 윈도우 업데이트 실패 원인: 사용자에게 0.1.9+ 실패 창 문구와 브라우저로 GitHub 내려받기가 되는지 받기. GitHub 차단이면 윈도우 setup.exe(12.6MB < Workers 25MiB)·latest.json을 Cloudflare 사이트에도 올리고 두 번째 updater endpoint로 추가 (맥 tar.gz 35MB는 한도 초과)
2. 윈도우 실기 확인 안 된 것: 인쇄(Edge 인쇄 창), 업데이트, 휴지통 되돌리기, 탐색기 우클릭 메뉴, 드라이브 이름(탐색기식 "로컬 디스크 (C:)" — `listing::drive_display_name`), 0.1.15 새 화면(묶음 메뉴·작업 막대·밝은 화면)과 메모리 읽기(`sys::ram_bytes` 윈도우판 → 단계 low/mid/high)
3. 사용자에게 제안해 둔 것: 공개 저장소의 GitHub secret scanning·push protection·Dependabot 켜기 (사용자 허락 필요)

## 수정 지도 (이걸 바꾸려면 → 여기)
- 앱 명령·상태·이벤트 → `app/src-tauri/src/lib.rs` (거의 모든 Tauri 명령), 메뉴 → `menu.rs`, 파일 복사·붙여넣기용 운영체제 클립보드 → `clip.rs` (붙여넣기 자체는 `fsops::paste`), 사진 주소 isee:// → `protocol.rs`, 인쇄 창 → `print.rs`
- 무거운 작업(목록·디코딩·분석·얼굴·클라우드) → `crates/isee-core/src/*.rs` (`cloud.rs`, `people.rs`, `analysis.rs`, `fsops.rs` …)
- 도구 막대 묶음(고르기·정리·만들기·보기) → `Toolbar.svelte`+`ToolMenu.svelte`, 고르면 뜨는 작업 막대 → `ActionBar.svelte`, 크기·형식 창 → `ConvertPanel.svelte`, 화면 색(밝은/어두운, 묶음 색) → `app.css` 변수 (사진 화면은 `.force-dark`)
- 화면 상태·공통 동작 → `app/src/lib/store.svelte.ts`, 명령 호출 타입 → `app/src/lib/api.ts`, 키·메뉴 연결 → `app/src/App.svelte`
- 인쇄 배치·그리기 → `app/src/lib/print.ts` + `components/PrintView.svelte`
- 업데이트 확인 → `app/src/lib/update.ts`, 사용 설명서 → `components/HelpDialog.svelte`
- 배포 → `.github/workflows/release.yml`, `scripts/publish.sh` · 사이트 → `site/index.html`, `site/_headers`, `wrangler.jsonc`
- 컴퓨터 성능별 작업 크기·DB 손상 복구·안전한 파일 쓰기 → `crates/isee-core/src/sys.rs`
- 결정·측정 기록 → `docs/PLAN.md`(상태 머리말을 버전마다 갱신), `docs/BENCH.md`

## 주의사항 (코드만 봐서는 모르는 것)
- 얼굴 모델을 바꾸려면: InsightFace 모델이 가장 정확했지만(87%) 비상업 연구용 라이선스라 쓰지 않음. AuraFace(Apache-2.0)는 이득 없음 (BENCH 9-2).
- 이 맥(macOS 27)에서 `decode::imageio::tests::broken_files_do_not_crash`가 SIGTRAP으로 꺼짐 (0.1.12 변경과 무관, 원인 미확인).
- 사진 보기 속도를 늦추는 기능은 사용자 허락을 먼저 받는다.
- 배경 조작으로 시험용 앱을 찍으면 처음엔 빈 화면(창이 가려져 WKWebView가 안 그림) — 빈 곳을 한 번 클릭하면 그려진다. 배경 클릭은 ⌘·Shift 같은 보조 키를 못 누른다.
- 앱 화면 확인: 사용자의 iSee가 켜져 있으면 같은 식별자 앱은 바로 꺼진다(single-instance). `cd app && npx tauri build --debug --no-bundle --config '{"identifier":"com.isee.viewer.cloudtest","productName":"iSeeTest"}'` → target/debug/isee-app을 임시 iSeeTest.app(Info.plist에 같은 식별자, `codesign -s -`)에 넣고 `HOME=<가짜 홈>`으로 실행 → computer-use(배경 조작)로 확인. 드롭다운은 배경에서 못 바꿈.
- 맥 WKWebView 인쇄는 반드시 `runOperationModalForWindow`(비동기). 동기 `runOperation`은 쪽이 끝없이 생겨 PDF가 1분에 1.3GB가 됐다. 개발 빌드는 `ISEE_PRINT_PDF=<경로>`면 인쇄 창 없이 PDF 저장 — 크기 감시와 함께 쓸 것.
- 복사·붙여넣기 키: 맥은 편집 메뉴 항목(⌘C·⌘X·⌘V)이 받고, 글자 칸이면 화면이 `native_edit`로 웹뷰에 copy:/paste:를 돌려준다. 윈도우는 기본 메뉴 항목이 Ctrl+C 키를 보내 화면(JS)이 받는다. macOS는 앱이 몰래 클립보드 내용을 읽으면 허용 창을 띄울 수 있어, 우클릭 메뉴는 종류만 보고(`has_files`) 내용은 붙여넣을 때만 읽는다.
- computer-use 배경 조작은 클립보드에 닿는 메뉴·키(⌘C·⌘V)를 막는다 → 그 확인만 전체 화면 제어로, 메뉴 막대를 직접 눌러서 했다 (한글 입력 중 도구의 cmd+c는 cmd+a로 가 버림). 다른 디스크로의 복사·진행 표시는 `hdiutil create -type SPARSEBUNDLE` 이미지를 붙여서 확인.
- 맥 File Provider 클라우드(구글 드라이브 등)는 앱마다 "그 클라우드가 관리하는 파일" 권한(TCC `kTCCServiceFileProviderDomain`)이 따로 있다. 없으면 `evictUbiquitousItemAtURL`이 NSCocoaErrorDomain 257로 바로 거절되고(실제 iSee 0.1.19에서 186장 모두 실패), 허락 창이 떠 있는 동안 읽기는 멈춰 기다린다. 그래서 다운로드 제거는 거절되면 `Evicted.denied/folders`로 Finder에서 폴더를 골라 둔 채 열어 "다운로드 제거"를 안내한다(`store.evictInFinder`, 명령 `reveal_paths`). 터미널(Claude)에서 부르면 Claude의 권한으로 되므로 거절을 재현하려면 따로 띄운 .app으로 시험할 것. 시험용 앱(cloudtest)은 허락돼 실제로 지워졌다.
- 클라우드 전용 파일은 읽으면 내려받기가 시작된다. 새 기능은 `listing::is_online_only`를 먼저 확인. 시험은 사용자 개인 구글 드라이브의 작은 폴더로 하고 끝나면 다운로드 제거.
- 맥 한글 경로는 NFC로 통일(`listing::nfc`). 서명 인증서가 바뀌면 사용자의 폴더 접근 허용이 풀린다 — 같은 인증서 유지.
- 액션은 커밋 SHA로 고정됨: 올릴 때 SHA를 직접 바꿀 것. 저장소는 2026-10-30부터 공개(무료 빌드 시간 때문). 서명 키는 GitHub 비밀값과 `~/.tauri`에만.
- `protocol.rs`의 CORS `*`는 일부러 유지(이 앱 웹뷰에서만 열림, 좁히면 윈도우 이미지 로딩을 시험 없이 깨뜨릴 위험).
- `wrangler pages project create`를 저장소 루트에서 실행하면 앱 소스가 공개 배포된 적 있음 — 항상 `wrangler.jsonc`(assets `./site`, preview_urls false)로만 배포.

## 읽지 않아도 되는 것
- `target/`(38GB), `app/node_modules/`, `app/dist/`, `crates/isee-core/data/places.bin`(2.3MB 지명 데이터), `Cargo.lock`, `app/package-lock.json`

## 비밀값 위치 (값은 쓰지 않음)
- 업데이트 서명 키 — GitHub 비밀값 `TAURI_SIGNING_PRIVATE_KEY`·`_PASSWORD`, 로컬 `~/.tauri/isee-updater.key`
- 맥 서명 인증서 — GitHub 비밀값 `MACOS_CERT_P12`·`MACOS_CERT_PASSWORD`, 로컬 `~/.tauri/isee-macos-codesign.*`
- Cloudflare — 사용자 계정 wrangler OAuth 로그인(이 컴퓨터), 코드에 키 없음

## 대시보드 기록 (자동 · 직접 고치지 말 것)
<!-- vibe:auto:start -->
- 마지막 작업: 맥(Mac) · 지메일 Claude · 11-20 18:11 · "이미지 파일 뷰어 및 관리기"
- ⚠️ 12-10 12:18 target 정리됨 → 실행 전 `cargo build (또는 mvn package)`
- ⚠️ 12-10 12:18 app/node_modules 정리됨 → 실행 전 `npm install`
- 명령어: 현황 `vibe status --brief` · 배포 `vibe deploy` · 빌드 `vibe build` · 메모 `vibe note "…"`
<!-- vibe:auto:end -->
