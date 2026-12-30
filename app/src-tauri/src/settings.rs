use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Kinds {
    pub image: bool,
    pub video: bool,
    pub pdf: bool,
    pub doc: bool,
    pub other: bool,
}

impl Default for Kinds {
    /// 기본은 이미지만 보여준다 (요구사항 7: 필요한 종류만 켜서 속도 유지).
    fn default() -> Self {
        Self {
            image: true,
            video: false,
            pdf: false,
            doc: false,
            other: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
#[allow(dead_code)] // 일부 필드는 화면 쪽에서만 쓴다
pub struct Settings {
    pub kinds: Kinds,
    /// "name" | "date" | "size" | "type"
    pub sort_by: String,
    pub sort_desc: bool,
    pub show_hidden: bool,
    pub show_info: bool,
    /// 속도 표시 (디코딩 시간 등)
    pub show_hud: bool,
    /// 창을 닫아도 앱을 띄워 두어 다음에 바로 열리게 한다 (맥)
    pub keep_running: bool,
    /// 보기 방식: "grid"(썸네일) | "list"(목록: 이름·날짜·크기)
    pub view_mode: String,
    /// 하위 폴더 사진도 함께 보기 (사진이 많아질 수 있어 기본은 꺼짐)
    pub include_subfolders: bool,
    /// 썸네일 칸 크기 (CSS px)
    pub thumb_size: u32,
    /// 왼쪽 위치 목록 폭 (CSS px). 경계를 끌어 바꾸고, 두 번 누르면 기본값으로.
    pub side_width: u32,
    /// 숫자키 1~9 빠른 이동 폴더
    pub quick_folders: Vec<Option<String>>,
    pub last_folder: Option<String>,
    /// 마지막 뷰어 화면 크기 (실제 픽셀). 사진을 열라는 요청이 오면 화면보다 먼저 이 크기로 디코딩을 시작한다.
    pub view_box: (u32, u32),
    /// 변환 결과 저장 방식: "new"(새 파일) | "overwrite"(덮어쓰기) | "folder"(지정 폴더)
    pub convert_save: String,
    pub convert_folder: Option<String>,
    /// 빠른 고르기 모드: P 남김, X 버림, 숫자키 별점
    pub culling: bool,
    /// 빠른 고르기 모드 보기: "all" | "picked" | "unflagged" | "rejected" | "rated"
    pub cull_filter: String,
    /// 비슷한 사진: 묶는 정도, 추천 장수, 기준 순서
    pub similar: isee_core::similar::Options,
    /// 날짜·장소별 정리: 폴더 이름 규칙, 장소 단위 등
    pub organize: isee_core::organize::Options,
    /// 정리할 때 복사 (기본은 이동)
    pub organize_copy: bool,
    /// 폴더를 열면 전체 썸네일을 미리 만든다 (끄면 화면에 보이는 것만)
    pub bg_prefill: bool,
    /// 인물: 같은 사람으로 묶는 엄격함 ("low" | "normal" | "high")
    pub face_accuracy: isee_core::people::Accuracy,
    /// 인물: 옆모습을 묶을지 ("all" | "half" | "front")
    pub face_profile: isee_core::people::Profile,
    /// 화면 색: "dark"(어두운 화면) | "light"(밝은 화면)
    pub theme: String,
    /// 파일·폴더를 휴지통으로 보내기 전에 한 번 묻는다 (기본 켜짐, 끄면 바로 보냄)
    pub confirm_trash: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            kinds: Kinds::default(),
            sort_by: "name".into(),
            sort_desc: false,
            show_hidden: false,
            show_info: true,
            show_hud: false,
            keep_running: true,
            view_mode: "grid".into(),
            include_subfolders: false,
            thumb_size: 168,
            side_width: 230,
            quick_folders: vec![None; 9],
            last_folder: None,
            view_box: (0, 0),
            convert_save: "new".into(),
            convert_folder: None,
            culling: false,
            cull_filter: "all".into(),
            similar: Default::default(),
            organize: Default::default(),
            organize_copy: false,
            bg_prefill: true,
            face_accuracy: Default::default(),
            face_profile: Default::default(),
            theme: "dark".into(),
            confirm_trash: true,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        let mut s: Settings = match std::fs::read(path) {
            Err(_) => Settings::default(),
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|e| {
                // 읽을 수 없는 설정 파일은 지우지 않고 옆에 남겨 둔다 (빠른 이동 폴더 등을 되살릴 수 있게)
                let _ = std::fs::rename(path, path.with_extension("json.bad"));
                eprintln!("[isee] 설정 파일을 읽지 못해 기본값으로 시작합니다 ({e}). 예전 파일: settings.json.bad");
                Settings::default()
            }),
        };
        s.quick_folders.resize(9, None);
        // 예전 판이 NFD로 저장했을 수 있다 (listing::nfc 참고)
        s.last_folder = s.last_folder.map(isee_core::listing::nfc_string);
        s
    }

    pub fn save(&self, path: &Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // 쓰는 도중 꺼져도 설정이 반쯤 잘려 기본값으로 돌아가지 않게 (임시 파일에 쓴 뒤 바꿔 끼움)
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let _ = isee_core::sys::write_atomic(path, &b);
        }
    }
}
