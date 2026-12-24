//! 이 컴퓨터의 성능(코어 수·메모리)을 알아보고 그에 맞춰 작업 크기를 정한다.
//! 메모리가 넉넉한 컴퓨터는 더 많이 미리 준비해 두고, 메모리가 적은 컴퓨터는 캐시를 줄여
//! 디스크로 밀려나는(스왑) 일을 막는다 — 스왑이 일어나면 사진 넘기기가 몇 배로 느려진다.
//! 보통 컴퓨터(메모리 16GB까지)는 0.1.14와 같은 값이다.
//!
//! 손상된 DB 다루기(open_db_or_reset)도 여기 둔다: 하나가 망가져도 앱이 켜지게.

use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// 메모리 8GB 이하 또는 4코어 이하
    Low,
    Mid,
    /// 메모리 16GB 넘고 8코어 이상
    High,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Machine {
    pub cores: usize,
    /// 실제 메모리 (바이트). 알 수 없으면 0
    pub ram: u64,
}

/// 성능에 맞춘 작업 크기
#[derive(Clone, Debug, Serialize)]
pub struct Plan {
    pub tier: Tier,
    pub cores: usize,
    pub ram_gb: f64,
    /// 썸네일 만들기 스레드
    pub thumb_workers: usize,
    /// 썸네일 메모리 캐시 (장 수, 한 장 약 36KB)
    pub thumb_mem: usize,
    /// 크게 보기 디코딩 스레드와 엔진이 남겨 둘 준비된 사진 수 (화면 크기 한 장 약 20MB)
    pub viewer_workers: usize,
    pub viewer_keep: usize,
    /// 비슷한 사진·얼굴 분석 스레드 (사진 보기를 방해하지 않게 코어 일부만)
    pub analysis_workers: usize,
    pub face_workers: usize,
    /// 화면 쪽: 준비해 둘 사진 수와 미리 불러올 앞뒤 사진 (+1 다음, -1 이전)
    pub frame_keep: usize,
    pub prefetch: Vec<i32>,
}

impl Machine {
    pub fn detect() -> Self {
        Self { cores: std::thread::available_parallelism().map_or(4, |n| n.get()), ram: ram_bytes() }
    }

    pub fn plan(&self) -> Plan {
        let gb = self.ram as f64 / (1u64 << 30) as f64;
        // 메모리를 모르면 보통으로 본다
        let tier = if (self.ram > 0 && gb <= 8.5) || self.cores <= 4 {
            Tier::Low
        } else if self.ram == 0 || gb <= 16.5 || self.cores < 8 {
            Tier::Mid
        } else {
            Tier::High
        };
        let c = self.cores;
        Plan {
            tier,
            cores: c,
            ram_gb: (gb * 10.0).round() / 10.0,
            thumb_workers: c.saturating_sub(2).max(2),
            thumb_mem: match tier {
                Tier::Low => 8_000,
                Tier::Mid => 20_000,
                Tier::High => 30_000,
            },
            viewer_workers: match tier {
                Tier::Low => (c / 2).clamp(2, 3),
                Tier::Mid => 4,
                Tier::High => (c / 2).clamp(4, 6),
            },
            viewer_keep: match tier {
                Tier::Low => 8,
                Tier::Mid => 12,
                Tier::High => 20,
            },
            analysis_workers: (c / 2).clamp(1, 6),
            face_workers: (c / 4).clamp(1, 3),
            frame_keep: match tier {
                Tier::Low => 10,
                Tier::Mid => 14,
                Tier::High => 22,
            },
            prefetch: match tier {
                Tier::High => vec![1, 2, 3, -1, -2],
                _ => vec![1, 2, -1],
            },
        }
    }
}

#[cfg(target_os = "macos")]
fn ram_bytes() -> u64 {
    let mut v: u64 = 0;
    let mut len = std::mem::size_of::<u64>();
    // SAFETY: hw.memsize는 u64를 돌려주고, 버퍼와 길이를 그 크기로 넘긴다
    let r = unsafe { libc::sysctlbyname(c"hw.memsize".as_ptr(), (&mut v as *mut u64).cast(), &mut len, std::ptr::null_mut(), 0) };
    if r == 0 { v } else { 0 }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn ram_bytes() -> u64 {
    // SAFETY: sysconf는 인자만 읽는다
    let (pages, size) = unsafe { (libc::sysconf(libc::_SC_PHYS_PAGES), libc::sysconf(libc::_SC_PAGESIZE)) };
    if pages > 0 && size > 0 { pages as u64 * size as u64 } else { 0 }
}

#[cfg(windows)]
fn ram_bytes() -> u64 {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut st = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: dwLength를 채운 구조체를 넘긴다
    if unsafe { GlobalMemoryStatusEx(&mut st) }.is_ok() { st.ullTotalPhys } else { 0 }
}

/// DB를 연다. 열지 못하면(파일이 망가짐) 그 파일을 "<이름>.bad-<시각>"으로 옮겨 두고 새로 만든다.
/// 하나가 망가져도 앱이 켜지게 한다. 옮겨 둔 파일은 지우지 않는다 (얼굴 이름·표시는 사용자의 것이라 되살릴 수 있게).
/// 돌려주는 값: (연 DB, 옮겨 둔 파일)
pub fn open_db_or_reset<T>(path: &Path, open: impl Fn(&Path) -> anyhow::Result<T>) -> anyhow::Result<(T, Option<PathBuf>)> {
    match open(path) {
        Ok(t) => Ok((t, None)),
        // 파일이 없는데 못 여는 것은 손상이 아니다 (폴더 권한 등): 그대로 알린다
        Err(e) if !path.exists() => Err(e),
        Err(_) => {
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let bad = path.with_file_name(format!("{name}.bad-{secs}"));
            std::fs::rename(path, &bad)?;
            for side in ["-wal", "-shm"] {
                let p = path.with_file_name(format!("{name}{side}"));
                if p.exists() {
                    let _ = std::fs::rename(&p, bad.with_file_name(format!("{name}.bad-{secs}{side}")));
                }
            }
            Ok((open(path)?, Some(bad)))
        }
    }
}

/// 파일을 안전하게 쓴다: 옆에 임시 파일로 다 쓴 뒤 바꿔 끼운다.
/// 쓰는 도중 전원이 꺼지거나 앱이 멈춰도 예전 파일이 반쯤 잘린 채로 남지 않는다.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_follow_the_machine() {
        let gb = 1u64 << 30;
        let low = Machine { cores: 4, ram: 8 * gb }.plan();
        let mid = Machine { cores: 10, ram: 16 * gb }.plan();
        let high = Machine { cores: 14, ram: 24 * gb }.plan();
        let unknown = Machine { cores: 8, ram: 0 }.plan();
        assert_eq!((low.tier, mid.tier, high.tier, unknown.tier), (Tier::Low, Tier::Mid, Tier::High, Tier::Mid));
        // 보통 컴퓨터는 0.1.14와 같은 값
        assert_eq!((mid.thumb_mem, mid.viewer_workers, mid.viewer_keep, mid.frame_keep), (20_000, 4, 12, 14));
        assert_eq!(mid.prefetch, vec![1, 2, -1]);
        assert!(low.thumb_mem < mid.thumb_mem && high.viewer_keep > mid.viewer_keep);
        assert!(high.prefetch.len() > mid.prefetch.len());
        assert!(Machine::detect().cores >= 1);
    }

    #[test]
    fn broken_db_is_set_aside_and_recreated() {
        let dir = std::env::temp_dir().join(format!("isee-sys-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("marks.db");
        std::fs::write(&db, b"this is not a database at all, just junk bytes......").unwrap();
        let (m, bad) = open_db_or_reset(&db, |p| crate::marks::Marks::open(Some(p))).unwrap();
        let bad = bad.expect("망가진 파일을 옮겨 둔다");
        assert!(bad.exists() && std::fs::read(&bad).unwrap().starts_with(b"this is not"));
        drop(m);
        // 다시 열면 멀쩡한 새 DB
        let (_m, again) = open_db_or_reset(&db, |p| crate::marks::Marks::open(Some(p))).unwrap();
        assert!(again.is_none());
        // 안전하게 쓰기: 임시 파일이 남지 않는다
        let f = dir.join("settings.json");
        write_atomic(&f, b"{}").unwrap();
        write_atomic(&f, b"{\"a\":1}").unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"{\"a\":1}");
        assert!(!dir.join(".settings.json.tmp").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
