use crate::formats::{Kind, kind_of};
use serde::Serialize;
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// 맥에서는 같은 한글 이름도 두 가지 바이트로 올 수 있다: 완성형(NFC, "한")과 풀어 쓴 꼴(NFD, "ㅎㅏㄴ").
/// 폴더를 읽으면 디스크에 저장된 꼴(구글 드라이브·Finder는 대개 NFD)이, 명령줄·설정·직접 입력한 경로는
/// NFC가 온다. 그대로 두면 같은 사진이 두 경로로 저장돼 분석·얼굴·표시가 두 벌이 된다.
/// 그래서 앱 안의 경로는 모두 NFC로 맞춘다. 맥 디스크(APFS)는 꼴을 가리지 않고 같은 파일을 찾는다.
/// 윈도우(NTFS)는 꼴이 다르면 다른 파일이라 그대로 둔다. 영문만 있으면 복사하지 않고 바로 돌려준다.
pub fn nfc(s: &str) -> Cow<'_, str> {
    #[cfg(target_os = "macos")]
    if !s.is_ascii() {
        return icu_normalizer::ComposingNormalizerBorrowed::new_nfc().normalize(s);
    }
    Cow::Borrowed(s)
}

/// nfc와 같되, 바꿀 것이 없으면 받은 문자열을 그대로 돌려준다 (복사 없음)
pub fn nfc_string(s: String) -> String {
    changed(nfc(&s)).unwrap_or(s)
}

/// 꼴을 맞추기 전(0.1.5까지)에 저장했을 수 있는 다른 꼴: 전부 풀어 쓴(NFD) 경로.
/// 폴더를 읽어서 얻은 경로가 대개 이 꼴이었다. NFC와 다를 때만 돌려준다 (맥만).
pub fn nfd_variant(s: &str) -> Option<String> {
    #[cfg(target_os = "macos")]
    if !s.is_ascii()
        && let Cow::Owned(d) = icu_normalizer::DecomposingNormalizerBorrowed::new_nfd().normalize(s)
    {
        return Some(d);
    }
    let _ = s;
    None
}

#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub kind: Kind,
    pub size: u64,
    /// 수정 시각 (Unix ms)
    pub mtime: i64,
    /// 클라우드에만 있고 아직 내려받지 않은 파일 (내용을 읽으면 다운로드가 시작된다)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cloud: bool,
    /// 여러 폴더를 함께 볼 때 이 파일이 있는 폴더 (보여 주는 이름. 예: "1026세계박람회/오전")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}

/// 온라인 전용 파일인가 (맥: File Provider의 dataless 표시, 윈도우: 클라우드 자리 표시 파일 속성)
pub fn online_only(meta: &std::fs::Metadata) -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::os::macos::fs::MetadataExt;
        const SF_DATALESS: u32 = 0x4000_0000;
        meta.st_flags() & SF_DATALESS != 0
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const OFFLINE: u32 = 0x1000;
        const RECALL_ON_OPEN: u32 = 0x4_0000;
        const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
        meta.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = meta;
        false
    }
}

/// 경로가 온라인 전용 파일인가 (정보만 읽으므로 다운로드되지 않는다)
pub fn is_online_only(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| online_only(&m))
}

/// 클라우드 드라이브(구글 드라이브·OneDrive·iCloud·Dropbox) 안의 경로면 그 이름 (안내용).
/// 이런 폴더는 사진을 읽을 때마다 내려받을 수 있어, 많이 분석하면 오래 걸리고 불안정하다.
/// 윈도우의 구글 드라이브는 가상 드라이브(G:)라 파일 속성으로는 알 수 없어서 경로로 본다.
pub fn cloud_drive(path: &Path) -> Option<&'static str> {
    let s = path.to_string_lossy().replace('\\', "/");
    let names: Vec<String> = path.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect();
    let has = |n: &str| names.iter().any(|c| c == n);
    if s.contains("/Library/CloudStorage/GoogleDrive")
        || ["my drive", "내 드라이브", "shared drives", "공유 드라이브", "google drive"].iter().any(|n| has(n))
    {
        return Some("구글 드라이브");
    }
    if s.contains("/Library/CloudStorage/OneDrive") || names.iter().any(|c| c.starts_with("onedrive")) {
        return Some("OneDrive");
    }
    if s.contains("/Library/Mobile Documents/") || has("iclouddrive") || has("icloud drive") {
        return Some("iCloud Drive");
    }
    if s.contains("/Library/CloudStorage/Dropbox") || has("dropbox") {
        return Some("Dropbox");
    }
    if s.contains("/Library/CloudStorage/") {
        return Some("클라우드 드라이브");
    }
    None
}

pub(crate) fn mtime_ms(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.') || name == "Icon\r" || name.eq_ignore_ascii_case("desktop.ini")
        || name.eq_ignore_ascii_case("thumbs.db")
}

/// 바꾼 꼴이 있을 때만 Some (nfc 결과에서 복사가 일어났는지)
fn changed(c: Cow<'_, str>) -> Option<String> {
    match c {
        Cow::Owned(s) => Some(s),
        Cow::Borrowed(_) => None,
    }
}

/// 폴더 하나를 읽으며 항목의 이름·경로를 NFC로 맞춘다 (nfc 참고).
/// 파일 정보는 디스크에 저장된 꼴(원래 경로)로 읽는다. 꼴이 다른 경로로 찾으면 커널의 이름 캐시를 못 써서
/// 항목마다 몇 µs씩 느려지기 때문이다 (5천 개에 +8ms). 앱에 넘기는 이름·경로만 바꾼다.
struct NfcDir<'a> {
    dir: &'a Path,
    /// 폴더 경로의 꼴을 바꿨으면 바꾼 경로 (한 번만 맞춘다)
    dir_nfc: Option<PathBuf>,
    /// 바꾼 경로로도 열리는 디스크인가. 꼴을 가리는 드문 디스크(일부 네트워크 디스크)면 원래 꼴을 쓴다.
    /// 폴더마다 처음 바꾼 항목에서 한 번만 확인한다.
    ok: Option<bool>,
}

impl<'a> NfcDir<'a> {
    fn new(dir: &'a Path) -> Self {
        Self { dir, dir_nfc: changed(nfc(&dir.to_string_lossy())).map(PathBuf::from), ok: None }
    }

    /// 항목의 (보여 줄 이름, 앱에 넘길 경로). raw는 디스크에 저장된 꼴의 경로. 이름은 대개 영문이라 그냥 지나간다.
    fn entry(&mut self, name: String, raw: PathBuf) -> (String, PathBuf) {
        let name_nfc = changed(nfc(&name));
        if self.dir_nfc.is_none() && name_nfc.is_none() {
            return (name, raw);
        }
        let p = self.dir_nfc.as_deref().unwrap_or(self.dir).join(name_nfc.as_deref().unwrap_or(&name));
        let ok = *self.ok.get_or_insert_with(|| std::fs::symlink_metadata(&p).is_ok());
        (name_nfc.unwrap_or(name), if ok { p } else { raw })
    }
}

/// 폴더 하나의 내용. 하위 폴더 먼저, 그다음 파일을 자연 정렬(1, 2, 10 순서)로 돌려준다.
/// 이름과 경로는 NFC로 맞춰서 준다 (nfc 참고).
pub fn list_dir(dir: &Path, show_hidden: bool) -> std::io::Result<Vec<Entry>> {
    let mut out = Vec::new();
    let mut names = NfcDir::new(dir);
    for de in std::fs::read_dir(dir)? {
        let Ok(de) = de else { continue };
        let name = de.file_name().to_string_lossy().into_owned();
        if !show_hidden && is_hidden(&name) {
            continue;
        }
        let path = de.path();
        // 심볼릭 링크는 따라가서 실제 대상의 정보를 쓴다.
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        let (name, path) = names.entry(name, path);
        let kind = if meta.is_dir() {
            if is_bundle(&path) {
                Kind::Other
            } else {
                Kind::Dir
            }
        } else {
            kind_of(&path)
        };
        out.push(Entry {
            name,
            path: path.to_string_lossy().into_owned(),
            kind,
            size: if meta.is_dir() { 0 } else { meta.len() },
            mtime: mtime_ms(&meta),
            cloud: !meta.is_dir() && online_only(&meta),
            folder: None,
        });
    }
    out.sort_by(|a, b| {
        (a.kind != Kind::Dir)
            .cmp(&(b.kind != Kind::Dir))
            .then_with(|| natord::compare_ignore_case(&a.name, &b.name))
    });
    Ok(out)
}

/// 여러 폴더(그리고 하위 폴더)의 파일을 한 목록으로 모을 때의 한도.
/// 너무 큰 폴더(예: 홈 폴더 전체)를 고르면 끝없이 읽거나 메모리가 모자라지 않게 멈춘다.
#[derive(Clone, Copy, Debug)]
pub struct TreeLimits {
    /// 모을 파일 수
    pub max_files: usize,
    /// 읽어 볼 항목 수 (폴더·사진 아닌 파일 포함)
    pub max_scanned: usize,
    /// 하위 폴더 깊이
    pub max_depth: usize,
}

impl Default for TreeLimits {
    fn default() -> Self {
        Self { max_files: 50_000, max_scanned: 400_000, max_depth: 16 }
    }
}

/// 모은 결과
#[derive(Debug, Default)]
pub struct Tree {
    /// 파일만 (폴더는 넣지 않는다). folder에 보여 줄 폴더 이름이 들어 있다.
    pub files: Vec<Entry>,
    /// 읽은 폴더 수
    pub dirs: usize,
    /// 한도에 걸려 일부만 모았다
    pub truncated: bool,
}

/// roots의 파일을 모은다. recursive면 하위 폴더까지 (패키지·숨김 폴더는 들어가지 않음).
/// 폴더 이름은 roots가 하나면 그 안의 상대 경로, 여럿이면 각 root 이름부터 붙인다.
pub fn list_tree(roots: &[PathBuf], recursive: bool, show_hidden: bool, lim: TreeLimits) -> Tree {
    let mut out = Tree::default();
    let mut scanned = 0usize;
    let many = roots.len() > 1;
    for root in roots {
        let base = if many { root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() } else { String::new() };
        // (폴더, 보여 줄 이름, 깊이)
        let mut stack = vec![(root.clone(), base, 0usize)];
        while let Some((dir, label, depth)) = stack.pop() {
            let Ok(entries) = list_dir(&dir, show_hidden) else { continue };
            out.dirs += 1;
            scanned += entries.len();
            let mut subdirs = Vec::new();
            for mut e in entries {
                if e.kind == Kind::Dir {
                    if recursive && depth < lim.max_depth {
                        let name = e.name.clone();
                        let sub = if label.is_empty() { name } else { format!("{label}/{name}") };
                        subdirs.push((PathBuf::from(&e.path), sub, depth + 1));
                    }
                    continue;
                }
                if out.files.len() >= lim.max_files {
                    out.truncated = true;
                    return out;
                }
                e.folder = (!label.is_empty()).then(|| label.clone());
                out.files.push(e);
            }
            if scanned >= lim.max_scanned {
                out.truncated = true;
                return out;
            }
            // 이름 순서대로 들어가도록 거꾸로 쌓는다
            stack.extend(subdirs.into_iter().rev());
        }
    }
    out
}

/// 맥의 .app, .photoslibrary 같은 패키지는 폴더처럼 들어가지 않는다.
fn is_bundle(path: &Path) -> bool {
    cfg!(target_os = "macos")
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| {
                matches!(
                    e.to_ascii_lowercase().as_str(),
                    "app" | "photoslibrary" | "bundle" | "framework" | "pkg" | "lrdata" | "lrlibrary"
                )
            })
}

/// 폴더를 휴지통으로 보내기 전에 안에 든 것 (peek_folders)
#[derive(Clone, Debug, Default, Serialize)]
pub struct FolderPeek {
    /// 하위 폴더까지 모두 센 사진 수, 사진이 아닌 파일 수, 하위 폴더 수
    pub images: usize,
    pub files: usize,
    pub dirs: usize,
    /// 지금 보기에서 꺼 둔 종류(예: 이미지만 볼 때 한글 문서)라 화면에 안 나오는 파일 수
    pub hidden: usize,
    /// 그 이름 앞에서부터 몇 개. 하위 폴더 안이면 "자료/명단.xlsx"처럼 지울 폴더부터의 경로
    pub hidden_names: Vec<String>,
    /// 너무 많아 다 세지 못하고 멈췄으면 true (수는 그때까지 센 것)
    pub truncated: bool,
}

/// 폴더(하위 폴더 포함) 안에 든 것을 센다. `shown`이 false인 종류의 파일은 이름을 `max_names`개까지 모은다.
/// .DS_Store·Thumbs.db 같은 숨김·시스템 파일은 세지 않고, 앱 꾸러미(.app 등)와 바로 가기는 파일 하나로 센다.
/// 가까운 것부터 보도록 위 폴더부터 차례로 읽고, `max_entries`개를 넘거나 `deadline`이 지나면 멈춘다.
pub fn peek_folders(
    roots: &[PathBuf],
    shown: impl Fn(Kind) -> bool,
    max_names: usize,
    max_entries: usize,
    deadline: std::time::Instant,
) -> FolderPeek {
    let mut out = FolderPeek::default();
    let sep = std::path::MAIN_SEPARATOR.to_string();
    let mut queue = std::collections::VecDeque::new();
    for r in roots {
        // 폴더를 여러 개 지우면 이름 앞에 어느 폴더인지 붙인다
        let prefix = if roots.len() > 1 {
            r.file_name().map(|n| format!("{}{sep}", nfc(&n.to_string_lossy()))).unwrap_or_default()
        } else {
            String::new()
        };
        queue.push_back((r.clone(), prefix));
    }
    let mut seen = 0usize;
    while let Some((dir, prefix)) = queue.pop_front() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut items: Vec<(String, PathBuf, bool)> = rd
            .filter_map(|de| de.ok())
            .filter_map(|de| {
                let name = de.file_name().to_string_lossy().into_owned();
                if is_hidden(&name) {
                    return None;
                }
                let path = de.path();
                // 바로 가기(심볼릭 링크)는 따라가지 않는다: 휴지통으로 가는 것은 링크뿐이다
                let is_dir = de.file_type().is_ok_and(|t| t.is_dir()) && !is_bundle(&path);
                Some((nfc(&name).into_owned(), path, is_dir))
            })
            .collect();
        items.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| natord::compare_ignore_case(&a.0, &b.0)));
        for (name, path, is_dir) in items {
            seen += 1;
            if seen > max_entries || (seen.is_multiple_of(256) && std::time::Instant::now() > deadline) {
                out.truncated = true;
                return out;
            }
            if is_dir {
                out.dirs += 1;
                queue.push_back((path, format!("{prefix}{name}{sep}")));
                continue;
            }
            let kind = if path.is_dir() { Kind::Other } else { kind_of(&path) };
            if kind == Kind::Image {
                out.images += 1;
            } else {
                out.files += 1;
            }
            if !shown(kind) {
                out.hidden += 1;
                if out.hidden_names.len() < max_names {
                    out.hidden_names.push(format!("{prefix}{name}"));
                }
            }
        }
        if std::time::Instant::now() > deadline && !queue.is_empty() {
            out.truncated = true;
            return out;
        }
    }
    out
}

#[derive(Clone, Debug, Serialize)]
pub struct DirNode {
    pub name: String,
    pub path: String,
    pub has_children: bool,
}

/// 폴더 트리용: 하위 폴더만. 하위의 하위가 있는지는 펼침 화살표 표시용으로 대충 확인한다.
/// 이름과 경로는 list_dir처럼 NFC로 맞춘다.
pub fn list_subdirs(dir: &Path, show_hidden: bool) -> std::io::Result<Vec<DirNode>> {
    let mut names = NfcDir::new(dir);
    let mut out: Vec<DirNode> = std::fs::read_dir(dir)?
        .filter_map(|de| de.ok())
        .filter_map(|de| {
            let name = de.file_name().to_string_lossy().into_owned();
            if !show_hidden && is_hidden(&name) {
                return None;
            }
            let path = de.path();
            let is_dir = std::fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false);
            if !is_dir || is_bundle(&path) {
                return None;
            }
            let has_children = has_subdir(&path, show_hidden);
            let (name, path) = names.entry(name, path);
            Some(DirNode {
                name,
                path: path.to_string_lossy().into_owned(),
                has_children,
            })
        })
        .collect();
    out.sort_by(|a, b| natord::compare_ignore_case(&a.name, &b.name));
    Ok(out)
}

fn has_subdir(path: &Path, show_hidden: bool) -> bool {
    let Ok(rd) = std::fs::read_dir(path) else {
        return false;
    };
    // 파일이 아주 많은 폴더에서 오래 걸리지 않도록 앞부분만 본다.
    rd.take(400).filter_map(|e| e.ok()).any(|de| {
        let name = de.file_name();
        let name = name.to_string_lossy();
        (show_hidden || !is_hidden(&name))
            && de.file_type().map(|t| t.is_dir()).unwrap_or(false)
    })
}

#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub name: String,
    pub path: String,
    /// "home" | "desktop" | "pictures" | "downloads" | "documents" | "volume" | "cloud"
    pub icon: &'static str,
}

/// 왼쪽 사이드바의 기본 위치: 자주 쓰는 폴더, 드라이브, 클라우드 동기화 폴더.
pub fn places() -> Vec<Place> {
    let mut out = Vec::new();
    let home = home_dir();
    if let Some(home) = &home {
        out.push(Place {
            name: "홈".into(),
            path: home.to_string_lossy().into_owned(),
            icon: "home",
        });
        for (sub, name, icon) in [
            ("Desktop", "데스크탑", "desktop"),
            ("Pictures", "사진", "pictures"),
            ("Downloads", "다운로드", "downloads"),
            ("Documents", "문서", "documents"),
        ] {
            let p = home.join(sub);
            if p.is_dir() {
                out.push(Place {
                    name: name.into(),
                    path: p.to_string_lossy().into_owned(),
                    icon,
                });
            }
        }
    }
    out.extend(volumes());
    out.extend(cloud_folders(home.as_deref()));
    // 볼륨·클라우드 폴더 이름도 한글일 수 있다 (예: "SynologyDrive-동기화")
    for p in &mut out {
        p.name = nfc_string(std::mem::take(&mut p.name));
        p.path = nfc_string(std::mem::take(&mut p.path));
    }
    out
}

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

#[cfg(target_os = "macos")]
fn volumes() -> Vec<Place> {
    let Ok(rd) = std::fs::read_dir("/Volumes") else {
        return vec![];
    };
    let mut v: Vec<Place> = rd
        .filter_map(|e| e.ok())
        .filter(|e| {
            // 숨김 볼륨(.timemachine 등)과, "/Volumes/Macintosh HD -> /" 링크인 시동 디스크는 뺀다.
            !e.file_name().to_string_lossy().starts_with('.')
                && std::fs::read_link(e.path()).map(|t| t != Path::new("/")).unwrap_or(true)
        })
        .map(|e| Place {
            name: e.file_name().to_string_lossy().into_owned(),
            path: e.path().to_string_lossy().into_owned(),
            icon: "volume",
        })
        .collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v
}

#[cfg(windows)]
fn volumes() -> Vec<Place> {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
    // 탐색기 이름(SHGetFileInfo)은 COM이 켜진 스레드에서 물어야 한다. 이미 켜져 있으면(S_FALSE) 짝만 맞춘다.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let v = (b'A'..=b'Z')
        .map(|c| format!("{}:\\", c as char))
        .filter(|p| Path::new(p).exists())
        .map(|p| Place {
            name: drive_display_name(&p).unwrap_or_else(|| p.trim_end_matches('\\').to_string()),
            path: p,
            icon: "volume",
        })
        .collect();
    if com.is_ok() {
        unsafe { CoUninitialize() };
    }
    v
}

/// 탐색기에 보이는 드라이브 이름 (예: "로컬 디스크 (C:)", "USB 드라이브 (E:)", "자료 (D:)").
/// 윈도우 언어·볼륨 이름·네트워크 공유 이름을 탐색기와 똑같이 따른다.
#[cfg(windows)]
fn drive_display_name(root: &str) -> Option<String> {
    use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
    use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_DISPLAYNAME, SHGetFileInfoW};
    use windows::core::PCWSTR;
    let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
    let mut info = SHFILEINFOW::default();
    let ok = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info as *mut _),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_DISPLAYNAME,
        )
    } != 0;
    if !ok {
        return None;
    }
    let len = info.szDisplayName.iter().position(|&c| c == 0).unwrap_or(info.szDisplayName.len());
    let name = String::from_utf16_lossy(&info.szDisplayName[..len]).trim().to_string();
    (!name.is_empty()).then_some(name)
}

#[cfg(not(any(target_os = "macos", windows)))]
fn volumes() -> Vec<Place> {
    vec![]
}

/// 구글 드라이브, 원드라이브, 드롭박스, iCloud 동기화 폴더.
fn cloud_folders(home: Option<&Path>) -> Vec<Place> {
    let mut out = Vec::new();
    let Some(home) = home else { return out };
    if cfg!(target_os = "macos") {
        // 최신 맥의 클라우드 앱은 모두 ~/Library/CloudStorage 아래에 폴더를 만든다.
        if let Ok(rd) = std::fs::read_dir(home.join("Library/CloudStorage")) {
            for e in rd.filter_map(|e| e.ok()) {
                let raw = e.file_name().to_string_lossy().into_owned();
                if is_hidden(&raw) || !e.path().is_dir() {
                    continue;
                }
                let name = if let Some(rest) = raw.strip_prefix("GoogleDrive-") {
                    format!("Google Drive ({rest})")
                } else if let Some(rest) = raw.strip_prefix("OneDrive-") {
                    format!("OneDrive ({rest})")
                } else {
                    raw
                };
                out.push(Place {
                    name,
                    path: e.path().to_string_lossy().into_owned(),
                    icon: "cloud",
                });
            }
        }
        let icloud = home.join("Library/Mobile Documents/com~apple~CloudDocs");
        if icloud.is_dir() {
            out.push(Place {
                name: "iCloud Drive".into(),
                path: icloud.to_string_lossy().into_owned(),
                icon: "cloud",
            });
        }
    } else {
        for (sub, name) in [
            ("Google Drive", "Google Drive"),
            ("OneDrive", "OneDrive"),
            ("Dropbox", "Dropbox"),
            ("iCloudDrive", "iCloud Drive"),
        ] {
            let p = home.join(sub);
            if p.is_dir() {
                out.push(Place {
                    name: name.into(),
                    path: p.to_string_lossy().into_owned(),
                    icon: "cloud",
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn peek_folders_counts_and_names_hidden_kinds() {
        use super::*;
        let root = std::env::temp_dir().join(format!("isee-peek-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("자료/깊은")).unwrap();
        for f in ["a.jpg", "학급문집.hwp", ".DS_Store", "Thumbs.db"] {
            std::fs::write(root.join(f), b"x").unwrap();
        }
        std::fs::write(root.join("자료/명단.xlsx"), b"x").unwrap();
        std::fs::write(root.join("자료/b.png"), b"x").unwrap();
        std::fs::write(root.join("자료/깊은/c.mp4"), b"x").unwrap();
        let far = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let p = peek_folders(std::slice::from_ref(&root), |k| k == Kind::Image, 2, 1000, far);
        assert_eq!((p.images, p.files, p.dirs, p.hidden, p.truncated), (2, 3, 2, 3, false));
        let s = std::path::MAIN_SEPARATOR;
        // 위 폴더 것부터, 이름 2개까지
        assert_eq!(p.hidden_names, vec!["학급문집.hwp".to_string(), format!("자료{s}명단.xlsx")]);
        // 한도를 넘으면 멈춘다
        let p = peek_folders(std::slice::from_ref(&root), |k| k == Kind::Image, 2, 2, far);
        assert!(p.truncated);
        let _ = std::fs::remove_dir_all(&root);
    }

    use super::*;

    #[test]
    fn tree_collects_subfolders_and_stops_at_the_limit() {
        let d = std::env::temp_dir().join(format!("isee-tree-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for sub in ["a", "a/b", "c", ".hidden"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        for f in ["1.jpg", "a/2.jpg", "a/b/3.jpg", "c/4.jpg", ".hidden/5.jpg"] {
            std::fs::write(d.join(f), b"x").unwrap();
        }
        let other = std::env::temp_dir().join(format!("isee-tree2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&other);
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("9.jpg"), b"x").unwrap();

        // 하위 폴더 포함: 숨김 폴더는 빼고, 폴더 이름이 붙는다
        let t = list_tree(&[d.clone()], true, false, TreeLimits::default());
        let mut got: Vec<(Option<String>, String)> = t.files.iter().map(|e| (e.folder.clone(), e.name.clone())).collect();
        got.sort();
        assert_eq!(
            got,
            vec![
                (None, "1.jpg".into()),
                (Some("a".into()), "2.jpg".into()),
                (Some("a/b".into()), "3.jpg".into()),
                (Some("c".into()), "4.jpg".into()),
            ]
        );
        assert!(!t.truncated);
        // 다른 폴더와 함께 (하위 폴더 없이): 각 폴더 이름이 붙는다
        let t = list_tree(&[d.clone(), other.clone()], false, false, TreeLimits::default());
        assert_eq!(t.files.len(), 2);
        assert!(t.files.iter().all(|e| e.folder.is_some()));
        // 한도: 파일 2개까지만
        let t = list_tree(&[d.clone()], true, false, TreeLimits { max_files: 2, ..Default::default() });
        assert_eq!(t.files.len(), 2);
        assert!(t.truncated);
        std::fs::remove_dir_all(&d).unwrap();
        std::fs::remove_dir_all(&other).unwrap();
    }

    #[test]
    fn cloud_drives_are_recognized_by_path() {
        let c = |p: &str| cloud_drive(Path::new(p));
        assert_eq!(c("/Users/a/Library/CloudStorage/GoogleDrive-a@b.com/내 드라이브/사진"), Some("구글 드라이브"));
        assert_eq!(c("G:/My Drive/소풍"), Some("구글 드라이브"));
        assert_eq!(c("/Users/a/Library/CloudStorage/OneDrive-Personal/Pictures"), Some("OneDrive"));
        assert_eq!(c("/Users/a/Library/Mobile Documents/com~apple~CloudDocs/a"), Some("iCloud Drive"));
        assert_eq!(c("/Users/a/Dropbox/사진"), Some("Dropbox"));
        assert_eq!(c("/Users/a/Pictures/드라이브 사진"), None);
    }

    #[test]
    fn korean_names_come_out_in_one_spelling() {
        // 같은 글자의 두 꼴: 완성형(NFC)과 풀어 쓴 꼴(NFD, 구글 드라이브·Finder가 디스크에 쓰는 꼴)
        let nfd = |s: &str| nfd_variant(s).unwrap_or_else(|| s.to_string());
        assert!(matches!(nfc("IMG_0001.JPG"), Cow::Borrowed(_)), "영문은 복사하지 않음");
        assert!(nfd_variant("IMG_0001.JPG").is_none());
        if cfg!(target_os = "macos") {
            assert_ne!(nfd("세계박람회"), "세계박람회");
            assert_eq!(nfc(&nfd("세계박람회")), "세계박람회");
        } else {
            // 윈도우는 꼴이 다르면 다른 파일이라 바꾸지 않는다
            let d = "\u{1109}\u{1166}"; // "세"를 풀어 쓴 꼴
            assert_eq!(nfc(d), d);
        }
        let base = std::env::temp_dir().join(format!("isee-nfc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let disk_dir = base.join(nfd("학생활동"));
        std::fs::create_dir_all(disk_dir.join(nfd("오전"))).unwrap();
        std::fs::write(disk_dir.join(nfd("단체사진.jpg")), b"x").unwrap();
        std::fs::write(disk_dir.join("IMG_1.jpg"), b"x").unwrap();
        // 폴더를 읽어서 온 경로(디스크의 꼴)로 열든, 명령줄·설정에서 온 경로(NFC)로 열든 같은 이름·경로가 나온다
        let a = list_dir(&disk_dir, false).unwrap();
        let b = list_dir(&base.join("학생활동"), false).unwrap();
        let names = |v: &[Entry]| v.iter().map(|e| (e.name.clone(), e.path.clone())).collect::<Vec<_>>();
        assert_eq!(names(&a), names(&b));
        assert_eq!(a.len(), 3);
        for e in &a {
            assert_eq!(nfc(&e.path), e.path.as_str());
            assert_eq!(nfc(&e.name), e.name.as_str());
            assert!(Path::new(&e.path).exists(), "맞춘 경로로도 열려야 함: {}", e.path);
        }
        let sub = list_subdirs(&disk_dir, false).unwrap();
        assert_eq!(sub.len(), 1);
        assert_eq!((sub[0].name.as_str(), sub[0].path.as_str()), (a[0].name.as_str(), a[0].path.as_str()));
        std::fs::remove_dir_all(&base).unwrap();
    }
}
