<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { store } from "./lib/store.svelte";
  import {
    api,
    baseName,
    fmtSize,
    isMac,
    mark,
    parentOf,
    startMarks,
    type CloudDone,
    type CloudProgress,
    type OutFormat,
    type PasteProgress,
    type Settings,
    type Stats,
    type Turn,
  } from "./lib/api";
  import Toolbar from "./components/Toolbar.svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import Grid from "./components/Grid.svelte";
  import InfoPanel from "./components/InfoPanel.svelte";
  import Viewer from "./components/Viewer.svelte";
  import Dialogs from "./components/Dialogs.svelte";
  import Compare from "./components/Compare.svelte";
  import SimilarView from "./components/SimilarView.svelte";
  import ScopePanel from "./components/ScopePanel.svelte";
  import OrganizeView from "./components/OrganizeView.svelte";
  import PrintView from "./components/PrintView.svelte";
  import EditorView from "./components/EditorView.svelte";
  import VideoPlayer from "./components/VideoPlayer.svelte";
  import PeopleView from "./components/PeopleView.svelte";
  import BgPanel from "./components/BgPanel.svelte";
  import AboutDialog from "./components/AboutDialog.svelte";
  import HelpDialog from "./components/HelpDialog.svelte";
  import ActionBar from "./components/ActionBar.svelte";
  import ConvertPanel from "./components/ConvertPanel.svelte";
  import Safe from "./components/Safe.svelte";
  import { checkForUpdate, scheduleUpdateCheck } from "./lib/update";
  import { setFrameKeep } from "./lib/frames";

  let cols = $state(1);
  /** 설정을 다 읽었는지 (그 전에는 화면 색을 바꾸지 않는다: main.ts가 지난번 색을 먼저 칠해 둠) */
  let settingsReady = $state(false);
  $effect(() => {
    if (!settingsReady) return;
    const t = store.settings.theme === "light" ? "light" : "dark";
    document.documentElement.dataset.theme = t;
    try {
      localStorage.setItem("isee.theme", t);
    } catch {
      // 저장소를 못 쓰면 다음 실행 때 잠깐 어두운 화면으로 시작할 뿐
    }
  });
  /** 사진을 고르면 아래에 작업 막대 (사진 목록 화면에서만) */
  let showActions = $derived(store.selected.size > 0 && store.viewer < 0);
  let culling = $derived(store.settings.culling ? store.cullCounts() : null);

  /** 왼쪽 위치 목록 폭: 경계를 끄는 동안은 화면에서만 바꾸고, 놓을 때 설정에 저장한다 (두 번 누르면 기본 폭). */
  const SIDE_DEFAULT = 230;
  let sideDrag = $state<number | null>(null);
  const clampSide = (w: number) => Math.round(Math.min(Math.max(w, 160), Math.max(160, Math.min(560, window.innerWidth * 0.4))));
  let sideW = $derived(sideDrag ?? store.settings.side_width ?? SIDE_DEFAULT);
  function startSideResize(e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    const x0 = e.clientX;
    const w0 = el.parentElement?.getBoundingClientRect().width ?? sideW;
    const move = (ev: PointerEvent) => (sideDrag = clampSide(w0 + ev.clientX - x0));
    const up = () => {
      el.removeEventListener("pointermove", move);
      el.removeEventListener("pointerup", up);
      el.removeEventListener("pointercancel", up);
      const w = sideDrag;
      if (w === null || w === store.settings.side_width) sideDrag = null;
      else store.setSettings({ side_width: w }).finally(() => (sideDrag = null));
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", up);
    el.addEventListener("pointercancel", up);
  }

  let viewer = $state<ReturnType<typeof Viewer>>();
  let compareView = $state<ReturnType<typeof Compare>>();
  let similarView = $state<ReturnType<typeof SimilarView>>();
  let organizeView = $state<ReturnType<typeof OrganizeView>>();
  let editorView = $state<ReturnType<typeof EditorView>>();
  let peopleView = $state<ReturnType<typeof PeopleView>>();
  let stats = $state<Stats | null>(null);
  let bgOpen = $state(false);
  /** iSee 정보 창 (만든 사람·면책 조항) */
  let aboutOpen = $state<"about" | "disclaimer" | null>(null);
  /** 사용 설명서 */
  let helpOpen = $state(false);
  /** 백그라운드에서 뭔가 하고 있는지 (상태 표시줄 문구) */
  let bgLabel = $derived.by(() => {
    const b = stats?.bg;
    if (!b) return "";
    const parts: string[] = [];
    if (b.thumbs) parts.push(`썸네일 ${b.thumbs.toLocaleString()}장`);
    if (b.similar[1] && b.similar[0] < b.similar[1]) parts.push(`비슷한 사진 ${b.similar[1] - b.similar[0]}장`);
    if (b.faces[1] && b.faces[0] < b.faces[1]) parts.push(`얼굴 ${b.faces[1] - b.faces[0]}장`);
    if (b.cloud.done < b.cloud.total) parts.push(`클라우드 내려받기 ${(b.cloud.total - b.cloud.done).toLocaleString()}장`);
    if (b.paused) return parts.length ? `⏸ 멈춤 · ${parts.join(" · ")} 남음` : "⏸ 멈춤";
    return parts.length ? `작업 중 · ${parts.join(" · ")} 남음` : "";
  });

  let imageCount = $derived(store.imageIndices.length);
  let dirCount = $derived(store.entries.filter((e) => e.kind === "dir").length);
  let otherCount = $derived(store.entries.length - imageCount - dirCount);
  let selSize = $derived.by(() => {
    let s = 0;
    for (const i of store.selected) s += store.entries[i]?.size ?? 0;
    return s;
  });

  function openEntry(i: number) {
    const e = store.entries[i];
    if (!e) return;
    if (e.kind === "dir") store.open(e.path);
    else if (e.kind === "image") {
      store.selectOnly(i);
      store.viewer = i;
    } else if (e.kind === "video" && /\.(mp4|m4v|mov|webm)$/i.test(e.name)) {
      // 웹뷰가 재생할 수 있는 형식은 앱 안에서, 나머지는 기본 앱으로
      store.selectOnly(i);
      store.video = e;
    } else invoke("open_default", { path: e.path });
  }

  /** 파일이면 그 폴더를 열고 뷰어로, 폴더면 그 폴더를 연다. */
  async function openPath(p: string) {
    if (await invoke<boolean>("is_dir", { path: p })) return store.open(p);
    const parent = parentOf(p);
    if (!parent) return;
    await store.open(parent, { selectPath: p });
    const i = store.entries.findIndex((e) => e.path === p);
    if (i >= 0 && store.entries[i].kind === "image") store.viewer = i;
  }

  async function pickAndOpen() {
    const p = await openDialog({ directory: true, title: "폴더 열기" });
    if (typeof p === "string") store.open(p);
  }

  async function pickDest(copy: boolean) {
    const p = await openDialog({ directory: true, title: copy ? "복사할 폴더" : "옮길 폴더" });
    if (typeof p === "string") store.transferTargets(p, copy);
  }

  function startRename() {
    const paths = store.targets();
    if (paths.length !== 1) return;
    store.dialog = { type: "rename", path: paths[0], name: baseName(paths[0]) };
  }

  function inTextField() {
    const t = document.activeElement as HTMLElement | null;
    return !!t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.isContentEditable);
  }

  function changeThumbs(delta: number) {
    const v = Math.min(320, Math.max(88, store.settings.thumb_size + delta));
    store.setSettings({ thumb_size: v });
  }

  function goPlace(icon: string) {
    const p = store.places.find((x) => x.icon === icon);
    if (p) store.open(p.path);
  }

  // 비교·비슷한 사진 화면이 덮고 있을 때 메뉴로 받아도 되는 것 (보이지 않는 그리드 선택을 지우거나 옮기지 않게)
  const OVERLAY_MENU_OK = new Set(["undo", "shell_install", "shell_uninstall", "check_update", "bg_panel", "analyze_ahead", "about", "disclaimer", "manual"]);

  /** 오류 신고에 붙일 지금 화면 이름 (파일 이름·경로 같은 개인 정보는 넣지 않는다) */
  function screenName(): string {
    if (helpOpen) return "사용 설명서";
    if (aboutOpen) return "iSee 정보";
    if (store.print) return "인쇄";
    if (store.editor) return "편집";
    if (store.video) return "동영상";
    if (store.compare) return "비교";
    if (store.viewer >= 0) return "크게 보기";
    if (store.similar) return "비슷한 사진";
    if (store.organize) return "날짜·장소 정리";
    if (store.people) return "인물";
    return store.settings.view_mode === "list" ? "사진 목록(목록 보기)" : "사진 목록";
  }

  type EditId = "copy" | "cut" | "paste" | "paste_move";
  const EDIT_IDS = new Set<string>(["copy", "cut", "paste", "paste_move"]);

  /** 복사·잘라내기·붙여넣기 (메뉴·단축키·우클릭). 글자 칸이면 보통 글자 편집, 아니면 고른 파일을 탐색기처럼. */
  function onEdit(id: EditId) {
    if (inTextField() || helpOpen || aboutOpen || store.dialog) {
      // 맥은 메뉴가 ⌘C·⌘V를 먼저 받으므로 웹뷰에 원래 동작을 돌려준다 (윈도우는 키가 그대로 글자 칸에 간다)
      if (isMac) api.nativeEdit(id === "paste_move" ? "paste" : id);
      return;
    }
    // 편집기·동영상·인쇄·비교 같은 화면이 덮고 있으면 뒤의 사진 목록을 건드리지 않는다
    if (store.editor || store.video || store.print) return;
    if (store.compare || store.similar || store.organize || (store.people && store.viewer < 0)) return;
    if (id === "copy" || id === "cut") store.copyFiles(id === "cut");
    else store.pasteFiles(id === "paste_move");
  }

  function onMenu(id: string) {
    // 오류 신고는 어느 화면에서든 연다 (편집기·동영상 포함)
    if (id === "bug_report") {
      api.openBugReport(screenName()).catch((e) => store.showToast(`${e}`, { error: true }));
      return;
    }
    // 휴지통 열기도 어느 화면에서든 (목록을 바꾸지 않는다)
    if (id === "open_trash") {
      api.showTrash().catch((e) => store.showToast(`${e}`, { error: true }));
      return;
    }
    if (EDIT_IDS.has(id)) return onEdit(id as EditId);
    // 편집기에서는 실행 취소가 편집 단계를 되돌린다
    if (store.editor) {
      if (id === "undo") editorView?.undo();
      return;
    }
    if (store.video) return;
    // 인쇄 화면이 덮고 있으면 뒤의 사진 목록을 바꾸는 메뉴는 받지 않는다
    if (store.print && !OVERLAY_MENU_OK.has(id)) return;
    if ((store.compare || store.similar || store.organize || (store.people && store.viewer < 0)) && !OVERLAY_MENU_OK.has(id)) return;
    if (id.startsWith("ctx:")) return onCtx(id);
    if (id.startsWith("tree:")) return onTree(id.slice(5));
    switch (id) {
      case "open_folder":
        return pickAndOpen();
      case "new_folder":
        store.dialog = { type: "newFolder" };
        return;
      case "reveal_here":
        if (store.path) api.reveal(store.path);
        return;
      case "reveal": {
        const t = store.targets()[0] ?? store.path;
        if (t) api.reveal(t);
        return;
      }
      case "rename":
        return startRename();
      case "trash":
        return store.trashTargets();
      case "undo":
        if (inTextField()) document.execCommand("undo");
        else store.undo();
        return;
      case "select_all":
        if (inTextField()) (document.activeElement as HTMLInputElement).select();
        else if (store.viewer < 0) store.selectAll();
        return;
      case "thumbs_bigger":
        return changeThumbs(16);
      case "thumbs_smaller":
        return changeThumbs(-16);
      case "go_back":
        return store.back();
      case "go_forward":
        return store.forward();
      case "go_up":
        return store.up();
      case "go_home":
        return goPlace("home");
      case "go_pictures":
        return goPlace("pictures");
      case "go_downloads":
        return goPlace("downloads");
      case "quick_folders":
        store.dialog = { type: "quickFolders" };
        return;
      case "compare":
        return store.openCompare();
      case "trash_rejected":
        return store.trashRejected();
      case "similar":
        return store.openSimilar();
      case "organize":
        return store.openOrganize();
      case "edit":
        return store.openEditor();
      case "people":
        return store.openPeople();
      case "print":
        return store.openPrint();
      case "bg_panel":
        bgOpen = true;
        return;
      case "analyze_ahead":
        return store.analyzeAhead();
      case "add_folders":
        return store.pickAddFolders();
      case "check_update":
        return checkForUpdate(true);
      case "about":
      case "disclaimer":
        aboutOpen = id;
        return;
      case "manual":
        helpOpen = true;
        return;
      case "shell_install":
      case "shell_uninstall":
        return toggleShell(id === "shell_install");
    }
  }

  /** Finder 빠른 동작(맥) · 탐색기 우클릭 메뉴(윈도우) 넣기/빼기 */
  async function toggleShell(install: boolean) {
    const where = isMac ? "Finder 우클릭 › 빠른 동작" : "탐색기 우클릭 메뉴";
    try {
      const r = await api.shellIntegration(install);
      store.showToast(
        install
          ? `${where}에 iSee 변환 ${r.count}개를 넣었습니다`
          : r.count
            ? `${where}에서 iSee 변환을 뺐습니다`
            : "넣어 둔 iSee 변환이 없습니다",
      );
    } catch (e) {
      store.showToast(`실패: ${e}`, { error: true });
    }
  }

  // 맥에서는 이 단축키들을 메뉴가 처리하므로 화면에서 또 처리하지 않는다
  const MAC_MENU_KEYS = new Set(["z", "a", "o", "n", "p", "[", "]", "ArrowUp", "=", "-"]);
  // ⌘C·⌘X·⌘V도 메뉴가 받는다 (한글 입력 중엔 e.key가 자모라 키 위치로 본다)
  const MAC_MENU_CODES = new Set(["KeyC", "KeyX", "KeyV"]);

  function onKey(e: KeyboardEvent) {
    if (helpOpen) {
      // 찾기 칸에 글을 쓰는 동안에는 Esc만 받는다
      if (e.key === "Escape") {
        e.preventDefault();
        helpOpen = false;
      }
      return;
    }
    // 크기·형식 창: Esc로 닫고, 나머지 키는 받지 않는다
    if (store.convertOpen) {
      if (e.key === "Escape") {
        e.preventDefault();
        store.convertOpen = false;
      }
      return;
    }
    // 도구 막대 묶음 메뉴: Esc로 닫는다
    if (store.toolMenu && e.key === "Escape") {
      e.preventDefault();
      store.toolMenu = null;
      return;
    }
    // 사용 설명서 (맥은 메뉴 단축키로도 온다)
    if (e.key === "F1" && !isMac) {
      e.preventDefault();
      helpOpen = true;
      return;
    }
    // 인쇄 화면: Esc로 닫는다 (나머지 키는 화면 안의 설정이 받는다)
    if (store.print) {
      if (e.key === "Escape" && !store.progress) {
        e.preventDefault();
        store.print = null;
      }
      return;
    }
    if (aboutOpen) {
      if (e.key === "Escape" || e.key === "Enter") {
        e.preventDefault();
        aboutOpen = null;
      }
      return;
    }
    if (store.dialog || inTextField()) return;
    const mod = e.metaKey || e.ctrlKey;
    if (store.video) {
      if (e.key === "Escape" || e.key === "Enter") {
        e.preventDefault();
        store.video = null;
      }
      return;
    }
    if (store.editor) {
      // 편집기: ⌘Z는 메뉴로 오므로 여기서는 다시 실행(⇧⌘Z)·도구 키 등
      if (isMac && e.metaKey && e.code === "KeyZ" && !e.shiftKey) return;
      if (editorView?.onKey(e)) e.preventDefault();
      return;
    }
    if (isMac && e.metaKey && (MAC_MENU_KEYS.has(e.key) || MAC_MENU_CODES.has(e.code))) return;
    // 비교 화면이 열려 있으면 그쪽 키가 먼저 (숫자키 = 남길 사진, Delete = 나머지 삭제)
    if (store.compare && !(mod && e.key.toLowerCase() === "z")) {
      if (compareView?.onKey(e)) e.preventDefault();
      return;
    }
    if (store.similar && !(mod && e.key.toLowerCase() === "z")) {
      if (similarView?.onKey(e)) e.preventDefault();
      return;
    }
    // 인물 화면 위에 뷰어를 띄웠으면 뷰어가 키를 받는다
    if (store.people && store.viewer < 0 && !(mod && e.key.toLowerCase() === "z")) {
      if (peopleView?.onKey(e)) e.preventDefault();
      return;
    }
    if (store.organize && !(mod && e.key.toLowerCase() === "z")) {
      if (organizeView?.onKey(e)) e.preventDefault();
      return;
    }
    if (!isMac && e.ctrlKey) {
      // Ctrl+C 복사 · Ctrl+X 잘라내기 · Ctrl+V 붙여넣기 (탐색기처럼. 한글 입력 중에도 되게 키 위치로)
      const edit = ({ KeyC: "copy", KeyX: "cut", KeyV: "paste" } as Record<string, EditId>)[e.code];
      if (edit && !e.shiftKey && !e.altKey) {
        e.preventDefault();
        onEdit(edit);
        return;
      }
      const map: Record<string, () => void> = {
        z: () => store.undo(),
        a: () => store.viewer < 0 && store.selectAll(),
        o: () => pickAndOpen(),
        p: () => store.openPrint(),
        "=": () => changeThumbs(16),
        "-": () => changeThumbs(-16),
      };
      const fn = map[e.key.toLowerCase()];
      if (fn && !(store.viewer >= 0 && (e.key === "=" || e.key === "-"))) {
        e.preventDefault();
        fn();
        return;
      }
    }
    // ⌘1 썸네일 · ⌘2 목록 (Finder와 같음). 메뉴 단축키로 걸면 뷰어의 ⌘1(실제 크기)을 가로채므로 여기서 처리한다.
    if (mod && store.viewer < 0 && (e.code === "Digit1" || e.code === "Digit2")) {
      e.preventDefault();
      store.setSettings({ view_mode: e.code === "Digit1" ? "grid" : "list" });
      return;
    }
    if (!isMac && e.altKey) {
      const map: Record<string, () => void> = {
        ArrowLeft: () => store.back(),
        ArrowRight: () => store.forward(),
        ArrowUp: () => store.up(),
      };
      if (map[e.key]) {
        e.preventDefault();
        map[e.key]();
        return;
      }
    }

    // 빠른 삭제: Delete, Backspace (Cmd+Backspace 포함). 휴지통으로 가므로 되돌릴 수 있다.
    if (e.key === "Delete" || e.key === "Backspace") {
      e.preventDefault();
      store.trashTargets();
      return;
    }
    // R: 시계 방향, Shift+R: 반시계 방향 회전 (제자리, 되돌리기 가능)
    if (e.code === "KeyR" && !mod && !e.altKey) {
      e.preventDefault();
      store.runConvert({ turn: e.shiftKey ? "ccw90" : "cw90", save: { mode: "overwrite" } }, "회전");
      return;
    }
    // P 남기기 · X 버리기 · U 표시 지우기 (한글 입력 상태에서도 되도록 물리 키 위치로)
    const flagKey = { KeyP: 1, KeyX: -1, KeyU: 0 }[e.code];
    if (flagKey !== undefined && !mod && !e.altKey) {
      e.preventDefault();
      markAndAdvance(flagKey, undefined);
      return;
    }
    // 빠른 고르기 모드에서는 숫자 0~5가 별점
    const star = e.code.match(/^(?:Digit|Numpad)([0-5])$/);
    if (store.settings.culling && star && !mod && !e.altKey) {
      e.preventDefault();
      markAndAdvance(undefined, Number(star[1]));
      return;
    }
    // C: 고른 사진 비교
    // E: 보고 있는(또는 고른) 사진 편집
    if (e.code === "KeyE" && !mod && !e.altKey) {
      e.preventDefault();
      store.openEditor();
      return;
    }
    if (e.code === "KeyC" && !mod && !e.altKey && store.viewer < 0) {
      e.preventDefault();
      store.openCompare();
      return;
    }
    // 숫자키 1~9: 빠른 이동, Shift는 복사 (키보드 배열과 무관하게 e.code 사용)
    const digit = e.code.match(/^(?:Digit|Numpad)([1-9])$/);
    if (digit && !mod && !e.altKey && !store.settings.culling) {
      e.preventDefault();
      store.quickMove(Number(digit[1]), e.shiftKey);
      return;
    }

    if (store.viewer >= 0) {
      if (viewer?.onKey(e)) e.preventDefault();
      return;
    }

    const n = store.entries.length;
    if (!n) return;
    const f = store.focus < 0 ? 0 : store.focus;
    let nf = f;
    switch (e.key) {
      case "ArrowRight":
        nf = f + 1;
        break;
      case "ArrowLeft":
        nf = f - 1;
        break;
      case "ArrowDown":
        nf = f + cols;
        break;
      case "ArrowUp":
        if (mod) {
          e.preventDefault();
          store.up();
          return;
        }
        nf = f - cols;
        break;
      case "PageDown":
        nf = f + cols * 4;
        break;
      case "PageUp":
        nf = f - cols * 4;
        break;
      case "Home":
        nf = 0;
        break;
      case "End":
        nf = n - 1;
        break;
      case "Enter":
      case " ":
        e.preventDefault();
        openEntry(f);
        return;
      case "F2":
        e.preventDefault();
        startRename();
        return;
      case "Escape":
        store.selected.clear();
        return;
      default:
        return;
    }
    e.preventDefault();
    nf = Math.min(Math.max(nf, 0), n - 1);
    if (e.shiftKey) store.selectRange(nf);
    else store.selectOnly(nf);
    store.scrollTo = nf;
  }

  /** 표시하고, 빠른 고르기 모드면 다음 사진으로 넘어간다 */
  async function markAndAdvance(flag: number | undefined, rating: number | undefined) {
    const paths = store.imageTargets();
    if (!paths.length) return;
    await store.setMarks(paths, flag, rating);
    // U(남김·버림 지우기)와 0(별점 지우기)은 고쳐 매기는 것이라 그 사진에 머문다
    if (!store.settings.culling || paths.length > 1 || flag === 0 || rating === 0) return;
    if (store.viewer >= 0) viewer?.go(1);
    else {
      const imgs = store.imageIndices;
      const next = imgs.find((i) => i > store.focus);
      if (next !== undefined) {
        store.selectOnly(next);
        store.scrollTo = next;
      }
    }
  }

  /** 썸네일을 끌어 왼쪽 폴더·경로·폴더 칸에 놓으면 이동 (Option/Alt를 누르면 복사) */
  function onDragStart(e: PointerEvent) {
    const paths = store.selectedPaths();
    if (!paths.length) return;
    const count = paths.length;
    store.dragging = { count, x: e.clientX, y: e.clientY, copy: e.altKey };
    const move = (ev: PointerEvent) => {
      store.dragging = { count, x: ev.clientX, y: ev.clientY, copy: ev.altKey };
      const el = document.elementFromPoint(ev.clientX, ev.clientY)?.closest("[data-drop-path]");
      const p = el?.getAttribute("data-drop-path") ?? null;
      store.dropOver = p && p !== store.path && !paths.includes(p) ? p : null;
    };
    const up = (ev: PointerEvent) => {
      window.removeEventListener("pointermove", move);
      const dest = store.dropOver;
      store.dragging = null;
      store.dropOver = null;
      if (dest) store.transferTargets(dest, ev.altKey);
    };
    move(e);
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up, { once: true });
  }

  /** 우클릭: 엔진이 OS 메뉴를 띄운다 (고른 항목은 "menu" 이벤트로 돌아옴).
   *  버튼을 누를 때 바로 띄우면 웹뷰가 버튼을 뗀 신호를 받지 못해 다음 클릭 한 번이 무시된다.
   *  그래서 버튼을 뗀 다음에 띄운다 (뗀 신호가 오지 않으면 잠시 뒤에). */
  let ctxPending: (() => void) | null = null;
  let ctxTimer = 0;
  /** 버튼을 뗀 뒤 show로 메뉴를 띄운다 (왼쪽 폴더 목록도 store.requestMenu로 쓴다) */
  function requestMenu(show: () => void) {
    ctxPending = show;
    clearTimeout(ctxTimer);
    ctxTimer = window.setTimeout(openContextMenu, 1000);
  }
  store.requestMenu = requestMenu;
  function onContext() {
    requestMenu(showContextMenu);
  }
  /** 사진 목록의 빈 곳 우클릭: 새 폴더 · 붙여넣기 (Finder·탐색기처럼 고르기는 풀린다) */
  function onBlankContext() {
    if (!store.path) return;
    store.selected.clear();
    requestMenu(() => api.folderMenu(false, false));
  }
  function openContextMenu() {
    const show = ctxPending;
    if (!show) return;
    ctxPending = null;
    clearTimeout(ctxTimer);
    show();
  }
  /** 작업 막대의 "더 보기": 이미 단추를 뗀 뒤이므로 바로 우클릭 메뉴를 띄운다 */
  function showContextMenu() {
    const paths = store.targets();
    if (!paths.length) return;
    api.contextMenu(store.imageTargets().length, paths.length);
  }

  /** 왼쪽 폴더 목록 우클릭 메뉴 */
  function onTree(kind: string) {
    const p = store.treeTarget;
    if (!p) return;
    switch (kind) {
      case "new_folder":
        store.dialog = { type: "newFolder", parent: p };
        return;
      case "rename":
        store.dialog = { type: "rename", path: p, name: baseName(p) };
        return;
      case "reveal":
        api.reveal(p);
        return;
      case "trash":
        store.trashFolder(p);
        return;
    }
  }

  async function onCtx(id: string) {
    const [, kind, a, b] = id.split(":");
    const save = store.saveSpec();
    switch (kind) {
      case "open":
        return openEntry(store.viewer >= 0 ? store.viewer : store.focus);
      case "compare":
        return store.openCompare();
      case "organize":
        return store.openOrganize();
      case "edit":
        return store.openEditor();
      case "flag":
        return store.setMarks(store.imageTargets(), Number(a));
      case "rate":
        return store.setMarks(store.imageTargets(), undefined, Number(a));
      case "turn":
        // 회전은 항상 제자리에서 (JPEG·HEIC는 화질 손실 없이), 되돌리기 가능
        return store.runConvert({ turn: a as Turn, save: { mode: "overwrite" } }, "회전");
      case "resize":
        if (a === "custom") return askValue("resize");
        return store.runConvert(
          { resize: a === "pct" ? { kind: "percent", value: +b } : { kind: "long_side", value: +b } },
          "크기 변경",
        );
      case "format":
        return store.runConvert({ format: a as OutFormat }, `${a === "jpeg" ? "JPG" : a.toUpperCase()}로 변환`);
      case "size":
        if (a === "custom") return askValue("size");
        return store.runConvert({ max_bytes: +a }, "용량 줄이기");
      case "quality":
        if (a === "custom") return askValue("quality");
        return store.runConvert({ quality: +a }, `화질 ${a}`);
      case "share":
        // 공유용은 원본을 덮어쓰지 않는다
        return store.runConvert(
          {
            resize: { kind: "long_side", value: 2048 },
            format: "jpeg",
            quality: 85,
            strip_gps: true,
            suffix: "공유",
            save: save.mode === "folder" ? save : { mode: "new_file" },
          },
          "공유용 저장",
        );
      case "watermark":
        store.dialog = { type: "watermark", paths: store.imageTargets() };
        return;
      case "print":
        return store.openPrint();
      case "batch_rename":
        store.dialog = { type: "batchRename", paths: store.targets() };
        return;
      case "save":
        if (a === "folder") {
          const p = await openDialog({ directory: true, title: "변환한 사진을 저장할 폴더" });
          if (typeof p === "string") store.setSettings({ convert_save: "folder", convert_folder: p });
        }
        return;
      case "quick": {
        const q = store.settings.quick_folders[+a - 1];
        if (q) store.transferTargets(q, false);
        return;
      }
      case "move_to":
        return pickDest(false);
      case "copy_to":
        return pickDest(true);
      case "rename":
        return startRename();
      case "reveal":
        return api.reveal(store.targets()[0]);
      case "copy_path":
        return navigator.clipboard.writeText(store.targets().join("\n"));
      case "clip_copy":
        return store.copyFiles(false);
      case "clip_cut":
        return store.copyFiles(true);
      case "clip_paste":
        return store.pasteFiles(false);
      case "trash":
        return store.trashTargets();
    }
  }

  function askValue(kind: "resize" | "size" | "quality") {
    store.dialog = { type: "convertValue", kind, paths: store.imageTargets() };
  }

  function onSettingsChanged(next: Settings) {
    store.applySettings(next);
  }

  onMount(() => {
    (async () => {
      mark("화면 구성");
      const [s, places, pending] = await Promise.all([
        api.getSettings(),
        api.places(),
        api.takePendingOpen(),
      ]);
      store.settings = s;
      settingsReady = true;
      // 컴퓨터 성능에 맞춘 미리 불러오기 (화면을 그리는 것을 기다리지 않게 따로)
      api
        .perfPlan()
        .then((p) => {
          setFrameKeep(p.frame_keep);
          if (p.prefetch.length) store.prefetch = p.prefetch;
        })
        .catch(() => undefined);
      store.places = places;
      mark("설정");
      if (pending) await openPath(pending);
      else {
        const start =
          s.last_folder ??
          places.find((p) => p.icon === "pictures")?.path ??
          places[0]?.path;
        if (start) await store.open(start);
        if (store.error && places[0]) await store.open(places[0].path);
      }
      mark("폴더 열림");
      requestAnimationFrame(() =>
        requestAnimationFrame(async () => {
          mark("그리기");
          store.launchMs = await api.frontendReady(startMarks);
          scheduleUpdateCheck();
        }),
      );
    })();

    // 백그라운드 작업 상태는 0.7초마다. 창이 가려져 있으면(최소화 등) 묻지 않는다 (노트북 배터리)
    const timer = setInterval(async () => {
      if (document.hidden) return;
      stats = await api.stats();
    }, 700);
    const unlisten = [
      listen<{ path: string; at: number }>("open-path", async (e) => {
        store.openRequestAt = e.payload.at;
        await api.takePendingOpen();
        openPath(e.payload.path);
      }),
      listen<string>("menu", (e) => onMenu(e.payload)),
      // "분석 미리 해 두기"가 끝나면 알린다 (비슷한 사진 화면을 연 상태면 그 화면이 보여 주므로 생략)
      listen<CloudProgress>("cloud-progress", (e) => (store.cloud = e.payload)),
      listen<CloudDone>("cloud-done", (e) => store.cloudDone(e.payload)),
      listen<[number, number]>("faces-progress", (e) => {
        if (e.payload[1] > 0 && e.payload[0] >= e.payload[1]) store.cloudAnalyzed(true);
      }),
      listen<[number, number]>("analysis-progress", (e) => {
        const [done, total] = e.payload;
        if (total > 0 && done >= total) store.cloudAnalyzed(false);
        if (store.aheadSimilar && total > 0 && done >= total) {
          store.aheadSimilar = false;
          const cloud = stats?.bg.similar_cloud ?? 0;
          const note = cloud ? `${(total - cloud).toLocaleString()}장, 클라우드에만 있는 ${cloud.toLocaleString()}장 제외` : `${total.toLocaleString()}장`;
          if (!store.similar) store.showToast(`비슷한 사진 분석이 끝났습니다 (${note}). "비슷한 사진"을 누르면 바로 보입니다.`);
        }
      }),
      listen<PasteProgress>("paste-progress", (e) => store.onPasteProgress(e.payload)),
      listen<[number, number]>("convert-progress", (e) => {
        if (store.progress) store.progress = { ...store.progress, done: e.payload[0], total: e.payload[1] };
      }),
      listen<Settings>("settings-changed", (e) => onSettingsChanged(e.payload)),
      getCurrentWebview().onDragDropEvent((e) => {
        if (e.payload.type === "drop" && e.payload.paths[0]) openPath(e.payload.paths[0]);
      }),
    ];
    return () => {
      clearInterval(timer);
      unlisten.forEach((p) => p.then((f) => f()));
    };
  });
</script>

<svelte:window onkeydown={onKey} onpointerup={() => ctxPending && openContextMenu()} />

<div class="app" class:info={store.settings.show_info} class:resizing={sideDrag !== null} style:--side-w="{sideW}px">
  <div class="toolbar"><Safe name="도구 막대"><Toolbar onAction={onMenu} /></Safe></div>
  <div class="side">
    <Safe name="위치 목록"><Sidebar /></Safe>
    <div
      class="side-resize"
      role="separator"
      aria-orientation="vertical"
      aria-label="위치 목록 폭"
      title="끌어서 폭 조절 · 두 번 누르면 기본 폭"
      onpointerdown={startSideResize}
      ondblclick={() => store.setSettings({ side_width: SIDE_DEFAULT })}
    ></div>
  </div>
  <main class="main">
    <Safe name="사진 목록">
      <Grid bind:cols onOpen={openEntry} onContext={() => onContext()} onBlank={onBlankContext} {onDragStart} extraBottom={showActions ? 84 : 0} />
    </Safe>
    {#if showActions}
      <Safe name="작업 막대"><ActionBar onAction={onMenu} onMore={showContextMenu} /></Safe>
    {/if}
  </main>
  {#if store.settings.show_info}
    <div class="info"><Safe name="정보 칸"><InfoPanel /></Safe></div>
  {/if}
  <footer class="status">
    <span>사진 {imageCount.toLocaleString()}장{store.dirCount > 1 ? ` · 폴더 ${store.dirCount.toLocaleString()}개` : ""}</span>
    {#if dirCount}<span>폴더 {dirCount}개</span>{/if}
    {#if otherCount}<span>기타 {otherCount}개</span>{/if}
    {#if store.selected.size > 1}<span>{store.selected.size}개 선택 · {fmtSize(selSize)}</span>{/if}
    {#if culling}
      <span class="cull" title="P 남김 · X 버림 · U 남김·버림 지우기 · 1~5 별점 · 0 별점 지우기">빠른 고르기 · <b class="pick">남김 {culling.picked}</b> · <b class="reject">버림 {culling.rejected}</b> · 미정 {culling.unflagged}</span>
    {/if}
    <span class="spacer"></span>
    <button class="bg-chip" class:busy={!!bgLabel} onclick={() => (bgOpen = !bgOpen)} title="백그라운드 작업 보기·켜기·끄기">
      {bgLabel || "백그라운드 작업"}{stats?.bg && !stats.bg.prefill ? " · 미리 만들기 꺼짐" : ""}
    </button>
    {#if store.settings.show_hud}
      <span class="hud">
        목록 {store.listMs.toFixed(1)}ms · 실행→첫 화면 {store.launchMs.toFixed(0)}ms
        {#if stats} · 썸네일 생성 평균 {stats.avg_ms.toFixed(1)}ms ({stats.generated}장) · 캐시 {stats.mem_hits + stats.disk_hits}{/if}
      </span>
    {/if}
  </footer>
</div>

{#if store.viewer >= 0}
  <div
    oncontextmenu={(e) => {
      e.preventDefault();
      onContext();
    }}
    role="presentation"
  >
    <Safe name="크게 보기" overlay onclose={() => (store.viewer = -1)}>
      <Viewer bind:this={viewer} onAction={onMenu} onMark={markAndAdvance} />
    </Safe>
  </div>
{/if}

{#if store.similar}
  <Safe name="비슷한 사진" overlay onclose={() => (store.similar = false)}><SimilarView bind:this={similarView} /></Safe>
{/if}

{#if store.organize}
  <Safe name="날짜·장소 정리" overlay onclose={() => (store.organize = null)}><OrganizeView bind:this={organizeView} /></Safe>
{/if}

{#if store.print}
  <Safe name="인쇄" overlay onclose={() => (store.print = null)}>
    <PrintView entries={store.print} onclose={() => (store.print = null)} />
  </Safe>
{/if}

{#if store.people}
  <div class="people-layer" class:under={store.viewer >= 0}>
    <Safe name="인물" overlay onclose={() => (store.people = null)}><PeopleView bind:this={peopleView} /></Safe>
  </div>
{/if}

{#if store.compare}
  <Safe name="비교" overlay onclose={() => (store.compare = null)}><Compare bind:this={compareView} /></Safe>
{/if}

{#if store.editor}
  <Safe name="편집" overlay onclose={() => (store.editor = null)}><EditorView bind:this={editorView} /></Safe>
{/if}

{#if store.video}
  <Safe name="동영상" overlay onclose={() => (store.video = null)}><VideoPlayer /></Safe>
{/if}

{#if store.convertOpen}
  <Safe name="크기·형식 창" overlay onclose={() => (store.convertOpen = false)}><ConvertPanel onAction={onMenu} /></Safe>
{/if}

{#if store.scopeOpen}
  <ScopePanel onclose={() => (store.scopeOpen = false)} />
{/if}

{#if bgOpen}
  <BgPanel bg={stats?.bg ?? null} onclose={() => (bgOpen = false)} />
{/if}

{#if aboutOpen}
  <AboutDialog focus={aboutOpen} onclose={() => (aboutOpen = null)} />
{/if}

{#if helpOpen}
  <HelpDialog onclose={() => (helpOpen = false)} />
{/if}

<Dialogs />

{#if store.dragging}
  <div class="ghost" style="left:{store.dragging.x + 14}px;top:{store.dragging.y + 10}px">
    {store.dragging.count}개 {store.dragging.copy ? "복사" : "이동"}
    {#if store.dropOver}→ {baseName(store.dropOver)}{/if}
  </div>
{/if}

{#if store.progress}
  {@const p = store.progress}
  <div class="toast progress" class:lifted={showActions} role="status">
    {#if p.bytes}
      {p.label} 중 · {p.done.toLocaleString()} / {p.total.toLocaleString()}개 · {fmtSize(p.bytes[0])} / {fmtSize(p.bytes[1])}
      <span class="bar"><span style="width:{(p.bytes[0] / Math.max(1, p.bytes[1])) * 100}%"></span></span>
    {:else}
      {p.label} 중 · {p.done} / {p.total}
      <span class="bar"><span style="width:{(p.done / Math.max(1, p.total)) * 100}%"></span></span>
    {/if}
    {#if p.cancel}<button onclick={() => api.pasteCancel()}>멈춤</button>{/if}
  </div>
{:else if store.toast}
  {#key store.toast.id}
    <div class="toast" class:error={store.toast.error} class:lifted={showActions} role="status">
      {store.toast.message}
      {#if store.toast.trash}
        <button onclick={() => api.showTrash().catch((e) => store.showToast(`${e}`, { error: true }))} title="지운 파일을 휴지통에서 골라 보여 줍니다">휴지통 보기</button>
      {/if}
      {#if store.toast.undo}
        <button onclick={() => store.undo()}>되돌리기 <kbd>{isMac ? "⌘Z" : "Ctrl+Z"}</kbd></button>
      {/if}
    </div>
  {/key}
{/if}

<style>
  .app {
    display: grid;
    /* 창을 줄이면 위치 목록도 창 폭의 40%까지만 */
    grid-template-columns: min(var(--side-w, 230px), 40vw) 1fr;
    grid-template-rows: 52px 1fr 28px;
    grid-template-areas:
      "toolbar toolbar"
      "side main"
      "status status";
    height: 100vh;
  }
  .app.info {
    grid-template-columns: min(var(--side-w, 230px), 40vw) 1fr 280px;
    grid-template-areas:
      "toolbar toolbar toolbar"
      "side main info"
      "status status status";
  }
  .toolbar {
    grid-area: toolbar;
  }
  .side {
    grid-area: side;
    min-height: 0;
    min-width: 0;
    position: relative;
  }
  /* 위치 목록 오른쪽 경계: 끌어서 폭 조절 */
  .side-resize {
    position: absolute;
    top: 0;
    bottom: 0;
    right: -3px;
    width: 7px;
    cursor: col-resize;
    touch-action: none;
    z-index: 5;
  }
  .side-resize::after {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: 2px;
    width: 3px;
    background: transparent;
    transition: background 0.15s 0.1s;
  }
  .side-resize:hover::after,
  .app.resizing .side-resize::after {
    background: var(--accent);
  }
  .app.resizing {
    cursor: col-resize;
    user-select: none;
  }
  .main {
    grid-area: main;
    min-height: 0;
    min-width: 0;
    position: relative;
  }
  .info {
    grid-area: info;
    min-height: 0;
  }
  .status {
    grid-area: status;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 12px;
    font-size: 12px;
    color: var(--text-faint);
    background: var(--panel);
    border-top: 1px solid var(--border);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
  }
  .spacer {
    flex: 1;
  }
  .bg-chip {
    padding: 0 6px;
    border-radius: 4px;
    color: var(--text-faint);
  }
  .bg-chip:hover {
    background: var(--hover);
    color: var(--text);
  }
  .busy {
    color: var(--text-dim);
  }
  .hud {
    color: var(--ok-text);
  }
  .cull {
    color: var(--text-dim);
  }
  .cull .pick {
    color: var(--ok-text);
  }
  .cull .reject {
    color: var(--no-text);
  }
  .ghost {
    position: fixed;
    z-index: 200;
    pointer-events: none;
    padding: 4px 10px;
    border-radius: 12px;
    background: var(--accent);
    color: white;
    font-size: 12px;
    font-weight: 600;
    box-shadow: 0 4px 14px var(--shadow);
  }
  .toast {
    position: fixed;
    z-index: 150;
    left: 50%;
    bottom: 40px;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 9px 14px;
    border-radius: 8px;
    background: var(--panel-2);
    border: 1px solid var(--border);
    box-shadow: 0 8px 30px var(--shadow);
    max-width: min(640px, calc(100vw - 32px));
    animation: rise 0.12s ease-out;
  }
  /* 작업 막대가 떠 있으면 그 위로 */
  .toast.lifted {
    bottom: 120px;
  }
  .toast.progress {
    gap: 12px;
    font-variant-numeric: tabular-nums;
  }
  .bar {
    width: 140px;
    height: 4px;
    border-radius: 2px;
    background: var(--border);
    overflow: hidden;
  }
  .bar span {
    display: block;
    height: 100%;
    background: var(--accent);
    transition: width 0.1s;
  }
  .toast.error {
    border-color: var(--danger-border);
  }
  .toast button {
    color: var(--accent);
    font-weight: 600;
    white-space: nowrap;
  }
  kbd {
    font-family: inherit;
    font-size: 11px;
    color: var(--text-faint);
    margin-left: 4px;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translate(-50%, 6px);
    }
  }
  /* 인물 화면에서 사진을 크게 볼 때는 뷰어 아래로 숨긴다 (닫으면 다시 인물 화면) */
  .people-layer.under {
    display: none;
  }
</style>
