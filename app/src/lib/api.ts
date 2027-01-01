import { invoke } from "@tauri-apps/api/core";

export type Kind = "dir" | "image" | "video" | "pdf" | "doc" | "other";

export interface Entry {
  name: string;
  path: string;
  kind: Kind;
  size: number;
  mtime: number;
  /** 클라우드에만 있고 아직 내려받지 않은 파일 */
  cloud?: boolean;
  /** 하위 폴더·여러 폴더를 함께 볼 때 이 파일이 있는 폴더 (보여 주는 이름) */
  folder?: string;
}

/** 지금 보는 범위: 폴더 하나, 하위 폴더까지, 다른 폴더를 더해 함께 */
export interface Scope {
  path: string;
  extra: string[];
  recursive: boolean;
}

/** flag: 1 남김, -1 버림, 0 없음 · rating: 0~5 */
export interface Mark {
  flag: number;
  rating: number;
}

export interface Listing {
  path: string;
  parent: string | null;
  entries: Entry[];
  marks: Record<string, Mark>;
  image_total: number;
  /** 읽은 폴더 수 (폴더 하나면 1) */
  dirs: number;
  /** 파일이 너무 많아 한도까지만 모았다 */
  truncated: boolean;
  ms: number;
}

export interface Place {
  name: string;
  path: string;
  icon: string;
}

export interface DirNode {
  name: string;
  path: string;
  has_children: boolean;
}

export interface Info {
  path: string;
  name: string;
  size: number;
  mtime: number;
  format: string;
  width: number | null;
  height: number | null;
  taken: string | null;
  camera: string | null;
  lens: string | null;
  iso: number | null;
  exposure: string | null;
  fnumber: string | null;
  focal: string | null;
  gps: [number, number] | null;
  cloud?: boolean;
}

export interface Settings {
  kinds: { image: boolean; video: boolean; pdf: boolean; doc: boolean; other: boolean };
  sort_by: "name" | "date" | "size" | "type" | "rating";
  sort_desc: boolean;
  show_hidden: boolean;
  show_info: boolean;
  show_hud: boolean;
  keep_running: boolean;
  view_mode: "grid" | "list";
  /** 하위 폴더 사진도 함께 보기 (사진이 많아질 수 있어 기본은 꺼짐) */
  include_subfolders: boolean;
  thumb_size: number;
  /** 왼쪽 위치 목록 폭 (px) */
  side_width: number;
  quick_folders: (string | null)[];
  last_folder: string | null;
  convert_save: "new" | "overwrite" | "folder";
  convert_folder: string | null;
  culling: boolean;
  cull_filter: "all" | "picked" | "unflagged" | "rejected" | "rated";
  similar: SimilarOptions;
  organize: OrganizeOptions;
  organize_copy: boolean;
  /** 인물: 같은 사람으로 묶는 엄격함 */
  face_accuracy: "low" | "normal" | "high";
  /** 인물: 옆모습 묶기 (all 모두 · half 많이 돌린 얼굴 빼기 · front 정면만) */
  face_profile: "all" | "half" | "front";
  /** 화면 색 */
  theme: "dark" | "light";
  /** 휴지통으로 보내기 전에 한 번 묻기 (기본 켜짐) */
  confirm_trash: boolean;
}

// ───── 인물 (8단계) ─────
export interface FaceRow {
  id: number;
  path: string;
  rect: [number, number, number, number];
  px: number;
  person: number | null;
  not_person: number | null;
}
export interface PersonGroup {
  person: number | null;
  name: string | null;
  faces: FaceRow[];
  cover: number;
  photos: number;
  auto: number;
}
export interface PeopleReport {
  groups: PersonGroup[];
  /** 미분류: 묶지 못한 얼굴 (같은 사람을 못 찾음, 옆모습이라 뺌) */
  unsorted: FaceRow[];
  /** 제외한 인물 (주변 사람). 숨은 사람마다 한 묶음 */
  excluded: PersonGroup[];
  singles: number;
  /** 미분류 가운데 옆모습이라 뺀 얼굴 */
  turned: number;
  /** 옆모습을 빼도록 했지만 방향을 모르는 얼굴 (0.1.6 전에 분석) */
  no_turn: number;
  small: number;
  analyzed: number;
  total: number;
  /** 얼굴이 아주 많아 빠른 방식으로 묶었다 */
  fast: boolean;
  ms: number;
}

/** 이 컴퓨터의 성능에 맞춘 작업 크기 (엔진 sys::Plan) */
export interface PerfPlan {
  tier: "low" | "mid" | "high";
  cores: number;
  ram_gb: number;
  frame_keep: number;
  prefetch: number[];
}

/** 클라우드 사진 내려받기 진행 */
export interface CloudProgress {
  done: number;
  total: number;
  /** 그중 내려받지 못한 수 */
  failed: number;
  bytes_done: number;
  bytes_total: number;
  /** 남은 시간 어림 (초). 몇 장 받아 본 뒤부터 */
  eta_secs: number | null;
  paused: boolean;
}

/** 클라우드에만 있어 분석하지 못한 사진과 iSee가 내려받아 둔 사진 */
export interface CloudEstimate {
  /** 내려받아 분석할 사진 수와 크기 */
  count: number;
  bytes: number;
  /** 이 컴퓨터의 남은 공간 (모르면 null) */
  free: number | null;
  /** 클라우드 이름 (예: "구글 드라이브") */
  provider: string | null;
  /** iSee가 내려받아 지금도 이 컴퓨터에 있는 사진 (수, 바이트) */
  downloaded: [number, number];
  /** iSee가 다운로드를 제거할 수 있는 컴퓨터인가 (맥) */
  can_evict: boolean;
  progress: CloudProgress;
}

/** 내려받기가 끝나 분석을 이어서 시작함 */
export interface CloudDone {
  progress: CloudProgress;
  faces: boolean;
  analysis: [number, number];
}

/** 분석 시간 어림 (시작 전에 묻기용) */
export interface AnalysisEstimate {
  total: number;
  similar_todo: number;
  cloud: number;
  similar_ms: number;
  faces_todo: number;
  faces_ms: number;
  /** 클라우드 드라이브 안의 폴더면 그 이름 (예: "구글 드라이브") */
  cloud_drive: string | null;
}

export interface AppInfo {
  version: string;
  homepage: string;
  /** 오류 기록 파일 (있을 때만) */
  error_log: string | null;
}

// ───── 날짜·장소별 정리 (5단계) ─────
export type PlaceLevel = "country" | "province" | "city" | "town";
export interface OrganizeOptions {
  /** {년} {월} {일} {장소} {기간}, "/"로 하위 폴더 */
  pattern: string;
  level: PlaceLevel;
  /** 위치 없는 사진은 30분 안 앞뒤 사진의 위치로 추정 */
  guess_place: boolean;
  /** {기간}(이벤트)을 나누는 촬영 간격 (시간) */
  event_hours: number;
}
export interface OrganizeItem {
  path: string;
  size: number;
  mtime: number;
  companions: string[];
  date_source: "exif" | "video" | "filename" | "modified";
  time: number;
  place: string | null;
  place_guessed: boolean;
}
export interface OrganizePlan {
  folders: { rel: string; items: OrganizeItem[]; bytes: number }[];
  total: number;
  by_mtime: number;
  by_name: number;
  with_gps: number;
  guessed: number;
  no_place: number;
  companions: number;
  ms: number;
}
export interface OrganizeReport {
  files: number;
  folders: number;
  unchanged: number;
  failed: { path: string; error: string }[];
  ms: number;
}

// ───── 비슷한 사진 (4단계) ─────
export type SimilarRule = "sharp" | "exposure" | "noise" | "resolution" | "newest";
export interface SimilarOptions {
  /** 묶는 정도 1(거의 같은 것만) ~ 5(대충 비슷해도) */
  level: number;
  /** 묶음마다 추천할 장수 */
  keep: number;
  /** 앞에 있을수록 중요한 기준 */
  rules: SimilarRule[];
}
export interface Photo {
  path: string;
  size: number;
  mtime: number;
  width: number;
  height: number;
}
export interface SimilarMember extends Photo {
  score: number;
  keep: boolean;
  reasons: string[];
}
export interface SimilarReport {
  groups: { members: SimilarMember[]; taken: number }[];
  duplicates: Photo[][];
  blurry: Photo[];
  dark: Photo[];
  bright: Photo[];
  analyzed: number;
  total: number;
  /** 클라우드에만 있어(내려받지 않음) 분석하지 못한 사진 수 */
  cloud: number;
  ms: number;
}

export type Turn = "cw90" | "ccw90" | "r180" | "flip_h" | "flip_v";
export type OutFormat = "jpeg" | "png" | "webp" | "heic" | "avif" | "tiff" | "bmp";
export type SaveSpec = { mode: "new_file" } | { mode: "overwrite" } | { mode: "folder"; path: string };

export interface Watermark {
  png: number[];
  anchor: number;
  width_ratio: number;
  margin_ratio: number;
  opacity: number;
}

export interface ConvertSpec {
  turn?: Turn | null;
  resize?: { kind: "percent" | "long_side"; value: number } | null;
  format?: OutFormat | null;
  quality?: number | null;
  max_bytes?: number | null;
  strip_gps?: boolean;
  watermark?: Watermark | null;
  save?: SaveSpec;
  suffix?: string | null;
}

export interface ConvertDone {
  source: string;
  output: string;
  bytes: number;
  width: number;
  height: number;
  lossless: boolean;
  backup: string | null;
  replaced_source: boolean;
  quality: number | null;
}

export interface ConvertReport {
  done: ConvertDone[];
  failed: { path: string; error: string }[];
  ms: number;
}

export interface RenamePlanned {
  from: string;
  name: string;
}

export interface RenameRule {
  pattern: string;
  start: number;
  digits: number;
}

export interface OpResult {
  ok: string[];
  failed: { path: string; error: string }[];
}

/** 폴더를 휴지통으로 보내기 전에 안에 든 것 (하위 폴더 포함). hidden: 지금 보기에서 꺼 둔 종류라 화면에 안 나오는 파일 */
export interface FolderPeek {
  images: number;
  files: number;
  dirs: number;
  hidden: number;
  hidden_names: string[];
  truncated: boolean;
}

/** 붙여넣기 결과 */
export interface PasteResult extends OpResult {
  /** 옮겼다 (아니면 복사) */
  moved: boolean;
  /** 같은 폴더로 옮기려던 것 (그대로 둠) */
  skipped: number;
  cancelled: boolean;
  /** 붙여넣을 파일이 없었음 */
  empty: boolean;
  /** Finder·탐색기에서 복사한 파일 */
  from_os: boolean;
}

export interface PasteProgress {
  done: number;
  total: number;
  bytes: number;
  total_bytes: number;
}

export interface Stats {
  generated: number;
  avg_ms: number;
  mem_hits: number;
  disk_hits: number;
  pending: number;
  bg: BgStatus;
}

export interface BgStatus {
  paused: boolean;
  prefill: boolean;
  thumbs: number;
  similar: [number, number];
  /** 비슷한 사진 분석에서 클라우드에만 있어 넘긴 수 */
  similar_cloud: number;
  /** 분석하는(했던) 범위 이름 */
  similar_label: string;
  faces_label: string;
  faces: [number, number];
  /** 클라우드 사진 내려받기와 그 범위 이름 */
  cloud: CloudProgress;
  cloud_label: string;
}

/** 시작 단계별 시각 (웹페이지 시작 기준 ms) */
export const startMarks: [string, number][] = [];
export function mark(name: string) {
  startMarks.push([name, performance.now()]);
}

export const isMac = navigator.userAgent.includes("Mac");
export const isWindows = navigator.userAgent.includes("Windows");

/** 윈도우(WebView2)는 http://isee.localhost/, 맥·리눅스는 isee://localhost/ 형식을 쓴다. */
const BASE = isWindows ? "http://isee.localhost/" : "isee://localhost/";

export function thumbUrl(e: Pick<Entry, "path" | "size" | "mtime">, index: number): string {
  return `${BASE}thumb?p=${encodeURIComponent(e.path)}&s=${e.size}&m=${e.mtime}&i=${index}`;
}

/** 폴더 목록 밖에서 다루는 사진 (비슷한 사진 화면 등)을 목록 항목 모양으로 */
export function photoEntry(p: Photo): Entry {
  return { name: baseName(p.path), path: p.path, kind: "image", size: p.size, mtime: p.mtime };
}

/** 인물 화면 얼굴 썸네일 */
export function faceUrl(id: number): string {
  return `${BASE}face?id=${id}`;
}

/** 파일 그대로 (범위 요청 지원: 동영상 재생용) */
export function fileUrl(path: string): string {
  return `${BASE}file?p=${encodeURIComponent(path)}`;
}

/** 화면 상자(w×h 실제 픽셀)에 맞는 크기로 디코딩한 사진. 0×0이면 원본 해상도. */
export function viewUrl(path: string, w: number, h: number): string {
  return `${BASE}view?p=${encodeURIComponent(path)}&w=${w}&h=${h}`;
}

export const api = {
  places: () => invoke<Place[]>("places"),
  subdirs: (path: string) => invoke<DirNode[]>("subdirs", { path }),
  openFolder: (sc: Scope) => invoke<Listing>("open_folder", { path: sc.path, extra: sc.extra, recursive: sc.recursive }),
  setViewport: (start: number, end: number) => invoke("set_viewport", { start, end }),
  setViewerActive: (active: boolean) => invoke("set_viewer_active", { active }),
  fileInfo: (path: string) => invoke<Info>("file_info", { path }),
  trash: (paths: string[]) => invoke<OpResult>("trash", { paths }),
  peekFolders: (paths: string[]) => invoke<FolderPeek>("peek_folders", { paths }),
  transfer: (paths: string[], dest: string, copy: boolean) =>
    invoke<OpResult>("transfer", { paths, dest, copy }),
  /** ⌘C·⌘X: 클립보드에 담기 (운영체제 클립보드에도 담았으면 true) */
  clipFiles: (paths: string[], cut: boolean) => invoke<boolean>("clip_files", { paths, cut }),
  /** ⌘V: dest 폴더에 붙여넣기 (mov: 복사해 둔 것도 옮김, 맥 ⌥⌘V) */
  pasteFiles: (dest: string, mov: boolean) => invoke<PasteResult>("paste_files", { dest, mov }),
  pasteCancel: () => invoke("paste_cancel"),
  /** 글자 칸의 복사·잘라내기·붙여넣기를 웹뷰에 돌려준다 (맥) */
  nativeEdit: (action: "copy" | "cut" | "paste") => invoke("native_edit", { action }),
  rename: (path: string, name: string) => invoke<string>("rename", { path, name }),
  createFolder: (parent: string, name: string) =>
    invoke<string>("create_folder", { parent, name }),
  undo: () => invoke<{ message: string } | null>("undo"),
  reveal: (path: string) => invoke("reveal", { path }),
  /** 휴지통 열기 (맥: 방금 보낸 파일을 골라 둔 채로) */
  showTrash: () => invoke("show_trash"),
  getSettings: () => invoke<Settings>("get_settings"),
  updateSettings: (patch: Partial<Settings>) => invoke<Settings>("update_settings", { patch }),
  takePendingOpen: () => invoke<string | null>("take_pending_open"),
  frontendReady: (marks: [string, number][]) =>
    invoke<number>("frontend_ready", { pageOrigin: performance.timeOrigin, marks }),
  stats: () => invoke<Stats>("stats"),
  perfLog: (label: string, ms: number) => invoke("perf_log", { label, ms }),
  contextMenu: (images: number, total: number) => invoke("context_menu", { images, total }),
  /** 폴더 우클릭 메뉴: tree = 왼쪽 폴더 목록 (fixed면 이름 바꾸기·지우기 막음), 아니면 사진 목록 빈 곳 */
  folderMenu: (tree: boolean, fixed: boolean, path?: string) => invoke("folder_menu", { tree, fixed, path: path ?? null }),
  setMarks: (paths: string[], flag?: number, rating?: number) =>
    invoke<Record<string, Mark>>("set_marks", { paths, flag: flag ?? null, rating: rating ?? null }),
  convert: (paths: string[], spec: ConvertSpec) => invoke<ConvertReport>("convert", { paths, spec }),
  renamePlan: (paths: string[], rule: RenameRule) =>
    invoke<RenamePlanned[]>("rename_plan", { paths, rule }),
  renameApply: (items: RenamePlanned[]) => invoke<number>("rename_apply", { items }),
  analyzeFolder: (sc: Scope) =>
    invoke<[number, number]>("analyze_folder", { path: sc.path, extra: sc.extra, recursive: sc.recursive }),
  analysisEstimate: (sc: Scope) =>
    invoke<AnalysisEstimate>("analysis_estimate", { path: sc.path, extra: sc.extra, recursive: sc.recursive }),
  stopAnalysis: () => invoke("stop_analysis"),
  cloudEstimate: (sc: Scope, faces: boolean) =>
    invoke<CloudEstimate>("cloud_estimate", { path: sc.path, extra: sc.extra, recursive: sc.recursive, faces }),
  cloudFetch: (sc: Scope, faces: boolean) =>
    invoke<CloudProgress>("cloud_fetch", { path: sc.path, extra: sc.extra, recursive: sc.recursive, faces }),
  cloudStop: () => invoke("cloud_stop"),
  /** denied: macOS가 iSee에 허락하지 않아 못 한 수 (구글 드라이브 등), folders: 그 사진이 든 폴더 */
  cloudEvict: () =>
    invoke<{ count: number; bytes: number; failed: number; error: string | null; denied: number; folders: string[]; provider: string | null }>("cloud_evict"),
  /** Finder(탐색기)에서 여러 항목을 골라 둔 채로 연다 */
  revealPaths: (paths: string[]) => invoke("reveal_paths", { paths }),
  similarReport: (sc: Scope, options: SimilarOptions) =>
    invoke<SimilarReport>("similar_report", { path: sc.path, options, extra: sc.extra, recursive: sc.recursive }),
  organizeScan: (paths: string[], folder: string, recursive: boolean) =>
    invoke<{ photos: number; videos: number; ms: number }>("organize_scan", { paths, folder, recursive }),
  organizePlan: (options: OrganizeOptions) => invoke<OrganizePlan>("organize_plan", { options }),
  organizeApply: (
    root: string,
    options: OrganizeOptions,
    renames: Record<string, string>,
    skip: string[],
    copy: boolean,
  ) => invoke<OrganizeReport>("organize_apply", { root, options, renames, skip, copy }),
  bgControl: (action: string) => invoke<BgStatus>("bg_control", { action }),
  facesStatus: () => invoke<{ installed: boolean; download: number; analyzing: [number, number] }>("faces_status"),
  facesInstall: () => invoke("faces_install"),
  facesAnalyze: (sc: Scope) =>
    invoke<[number, number]>("faces_analyze", { folder: sc.path, recursive: sc.recursive, extra: sc.extra }),
  facesStop: () => invoke("faces_stop"),
  facesCropsCancel: () => invoke("faces_crops_cancel"),
  facesRedoTurn: (sc: Scope) => invoke<number>("faces_redo_turn", { folder: sc.path, recursive: sc.recursive, extra: sc.extra }),
  openHomepage: () => invoke("open_homepage"),
  openDownloadPage: () => invoke("open_download_page"),
  /** 문서에 넣어 둔 인쇄할 쪽으로 운영체제 인쇄 창을 연다 (한 쪽 크기, mm) */
  printPages: (widthMm: number, heightMm: number) => invoke("print_pages", { widthMm, heightMm }),
  /** 오류 신고 페이지 (place: 지금 화면 이름) */
  openBugReport: (place: string) => invoke("open_bug_report", { place }),
  appInfo: () => invoke<AppInfo>("app_info"),
  /** 이 컴퓨터에 맞춘 작업 크기 */
  perfPlan: () => invoke<PerfPlan>("perf_plan"),
  /** 이 컴퓨터에서 저장할 수 있는 형식 */
  convertFormats: () => invoke<OutFormat[]>("convert_formats"),
  facesReport: (sc: Scope) =>
    invoke<PeopleReport>("faces_report", { folder: sc.path, recursive: sc.recursive, extra: sc.extra }),
  facesName: (faces: number[], person: number | null, name: string | null) =>
    invoke<number>("faces_name", { faces, person, name }),
  facesReject: (faces: number[], person: number) => invoke("faces_reject", { faces, person }),
  facesApart: (faces: number[], others: number[]) => invoke("faces_apart", { faces, others }),
  facesDeletePerson: (person: number) => invoke("faces_delete_person", { person }),
  facesClear: () => invoke("faces_clear"),
  /** 같은 이름 폴더가 있을 때(복사): "overwrite" 그 폴더에 넣고 같은 이름 파일은 바꿈, "rename" 새 이름 폴더 */
  facesOrganize: (sc: Scope, root: string, mode: "copy" | "main", peopleIds: number[], existing?: "overwrite" | "rename") =>
    invoke<OrganizeReport>("faces_organize", {
      folder: sc.path,
      recursive: sc.recursive,
      root,
      mode,
      peopleIds,
      existing: existing ?? null,
      extra: sc.extra,
    }),
  /** 제외: 묶음마다(주변 사람 한 명씩) 인물 목록에서 뺀다 */
  facesExclude: (groups: number[][]) => invoke("faces_exclude", { groups }),
  /** 제외 취소: [얼굴, 그 얼굴이 있던 제외 묶음의 사람 번호] */
  facesUnexclude: (faces: [number, number][]) => invoke("faces_unexclude", { faces }),
  /** 이 이름들 가운데 root 안에 이미 폴더가 있는 것 */
  facesExistingFolders: (root: string, names: string[]) => invoke<string[]>("faces_existing_folders", { root, names }),
  shellIntegration: (install?: boolean) =>
    invoke<{ installed: boolean; count: number }>("shell_integration", { install: install ?? null }),
};

export function baseName(p: string): string {
  const parts = p.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? p;
}

export function parentOf(p: string): string | null {
  const i = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
  if (i <= 0) return p.startsWith("/") && p.length > 1 ? "/" : null;
  const parent = p.slice(0, i);
  return /^[A-Za-z]:$/.test(parent) ? parent + "\\" : parent;
}

/** p가 dir 안(하위 포함)에 있는지 */
export function isInside(dir: string, p: string): boolean {
  const sep = dir.includes("\\") ? "\\" : "/";
  return p.startsWith(dir.endsWith(sep) ? dir : dir + sep);
}

export function fmtSize(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(0)} KB`;
  if (n < 1024 * 1024 * 1024) return `${(n / 1024 / 1024).toFixed(1)} MB`;
  return `${(n / 1024 / 1024 / 1024).toFixed(2)} GB`;
}

/** 범위를 사람이 읽는 이름으로: "1026세계박람회 (하위 폴더 포함) 외 2곳" */
export function scopeLabel(sc: Scope): string {
  let s = baseName(sc.path) || sc.path;
  if (sc.recursive) s += " (하위 폴더 포함)";
  if (sc.extra.length) s += ` 외 ${sc.extra.length}곳`;
  return s;
}

/** 걸릴 시간: "약 40초", "약 12분", "약 1시간 30분" */
export function fmtDuration(ms: number): string {
  const sec = Math.max(1, Math.round(ms / 1000));
  if (sec < 60) return `약 ${sec}초`;
  const min = Math.round(sec / 60);
  if (min < 60) return `약 ${min}분`;
  return `약 ${Math.floor(min / 60)}시간${min % 60 ? ` ${min % 60}분` : ""}`;
}

export function fmtDate(ms: number): string {
  const d = new Date(ms);
  const p = (v: number) => String(v).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}
