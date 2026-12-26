//! ELF 파일 하나를 읽어 [`SymbolTable`]로 만드는 일과, 그것을 **UI 스레드 밖에서** 하기 위한
//! 상태머신. [`FwLoader`](crate::fw::loader::FwLoader)와 같은 모양이다.
//!
//! # 여기는 왜 동기(`load_now`)가 아닌가
//! `FwLoader`가 동기로 읽는 근거는 **실측**이다 — 릴리스에서 4MiB 펌웨어(HEX 11MB)가 74ms라,
//! 바로 옆 `rfd` 모달 다이얼로그가 이미 멈춰 세운 시간에 비하면 없는 것이나 마찬가지였다.
//!
//! 그럼 여기도 동기로 해도 되는가? **재 보았다**:
//!
//! ```text
//! cargo test --release -- --ignored --nocapture elf_load_cost
//! TestPrj.elf (2549612 바이트) — 5.0204ms · CU 134개 · 심볼 31개
//! ```
//!
//! 2.5MB 중 1.9MB가 `.debug_info`인데 5ms다 — gimli가 DIE를 게으르게 읽어서, 우리가 실제로
//! 들르는 것(최상위 변수 + 그 타입)만 푸는 덕이다. 그럼에도 비동기로 둔 이유는 셋이다:
//!
//! 1. **짝이 되는 A2L 쪽은 느리다.** 수십 MB짜리 텍스트를 토큰으로 쪼개는 일이라 초 단위가 된다.
//!    둘을 다른 모양으로 두면 "이건 기다려야 하고 저건 아니고"가 화면 코드에 섞인다.
//! 2. **2.5MB는 작은 ELF다.** 양산 프로젝트는 수십 MB에 전역 변수만 수천 개라,
//!    이 수치로 그쪽을 장담할 수 없다. 느려지면 그때 프레임이 멈추고, 이 앱은
//!    **프레임이 멈추면 CAN 채널이 차서 진짜 유실이 난다**(완충 1.6초).
//! 3. 비동기 경로의 비용은 `FwLoader`에서 이미 검증된 모양 하나뿐이다.
//!
//! 반대로, 이 수치 때문에 **로딩 중 스피너가 거의 안 보일 것**이라는 점도 알아 둘 것.
//! 그것은 버그가 아니다.
//!
//! 채널 용량이 1인 이유는 `FwLoader`와 같다: 결과는 로딩 한 번에 정확히 하나뿐이다.

use std::path::{Path, PathBuf};

use crossbeam_channel::{Receiver, TryRecvError, bounded};

use crate::sym::elf::{self, ElfInfo};
use crate::sym::error::SymError;
use crate::sym::table::SymbolTable;

/// 읽어 들일 ELF 크기의 상한.
///
/// `MAX_FIRMWARE_FILE_BYTES`(64MiB)보다 넉넉한 이유는 담고 있는 것이 다르기 때문이다 —
/// HEX는 굽는 바이트만 들었지만 ELF는 디버그 정보·심볼·문자열 표까지 함께 들었고, 그 대부분은
/// 플래시로 내려가지 않는다. 잘못 고른 파일 하나로 수 GB를 메모리에 올리지 않기 위한
/// 방어선이라는 성격은 같다.
pub const MAX_ELF_FILE_BYTES: u64 = 256 * 1024 * 1024;

type LoadResult = Result<(SymbolTable, ElfInfo), SymError>;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum SymLoadState {
    #[default]
    Idle,
    Loading {
        path: PathBuf,
    },
    Loaded,
    Failed(SymError),
}

/// ELF 하나의 로딩 상태와 결과. `AppState`가 소유하고 A2L 화면이 읽는다.
#[derive(Default)]
pub struct SymLoader {
    state: SymLoadState,
    /// 로딩 중일 때만 `Some`. 결과를 받으면 곧바로 버린다.
    rx: Option<Receiver<LoadResult>>,
    table: Option<SymbolTable>,
    info: Option<ElfInfo>,
}

impl SymLoader {
    pub fn state(&self) -> &SymLoadState {
        &self.state
    }

    pub fn is_loading(&self) -> bool {
        matches!(self.state, SymLoadState::Loading { .. })
    }

    pub fn table(&self) -> Option<&SymbolTable> {
        self.table.as_ref()
    }

    pub fn info(&self) -> Option<&ElfInfo> {
        self.info.as_ref()
    }

    pub fn error(&self) -> Option<&SymError> {
        match &self.state {
            SymLoadState::Failed(err) => Some(err),
            _ => None,
        }
    }

    /// 로딩을 시작한다. 완료되면 `ctx`를 다시 그리게 해서 결과가 곧바로 보이게 한다.
    pub fn start(&mut self, path: PathBuf, ctx: &egui::Context) {
        let ctx = ctx.clone();
        self.start_with_notify(path, move || ctx.request_repaint());
    }

    /// 깨우기를 클로저로 주입하는 버전. 헤드리스 테스트가 `egui::Context` 없이 쓰기 위한 것이다.
    ///
    /// 이미 로딩 중이면 **무시한다** — 버튼을 연타해도 워커가 쌓이지 않는다.
    pub fn start_with_notify(&mut self, path: PathBuf, notify: impl FnOnce() + Send + 'static) {
        if self.is_loading() {
            return;
        }

        // 이전 결과를 먼저 비운다. 로딩이 실패했을 때 옛 심볼 표가 남아 있으면, 화면의 주소가
        // 어느 ELF에서 나온 것인지 알 수 없다.
        self.table = None;
        self.info = None;
        self.state = SymLoadState::Loading { path: path.clone() };

        let (tx, rx) = bounded::<LoadResult>(1);
        let spawned = std::thread::Builder::new().name("elf-load".to_owned()).spawn(move || {
            let result = load_blocking(&path);
            // 실패해도 할 일이 없다 — 앱이 먼저 닫혔다는 뜻이다.
            let _ = tx.send(result);
            notify();
        });

        match spawned {
            Ok(_handle) => self.rx = Some(rx),
            Err(err) => {
                self.state = SymLoadState::Failed(SymError::Io(format!("로딩 스레드를 시작하지 못했습니다: {err}")));
            }
        }
    }

    /// 결과가 도착했으면 받아 상태를 갱신한다. `MyApp::logic`이 매 프레임 부른다.
    pub fn poll(&mut self) {
        let Some(rx) = &self.rx else { return };

        match rx.try_recv() {
            Ok(result) => {
                self.rx = None;
                self.finish(result);
            }
            Err(TryRecvError::Empty) => {}
            // 워커가 결과를 못 보내고 사라졌다(패닉 등). 로딩 중 상태로 영영 남지 않게 끊는다.
            Err(TryRecvError::Disconnected) => {
                self.rx = None;
                self.finish(Err(SymError::Io("로딩 스레드가 중단됐습니다".to_owned())));
            }
        }
    }

    /// 결과를 상태에 반영한다. 로그도 여기 한 곳에서만 낸다.
    fn finish(&mut self, result: LoadResult) {
        match result {
            Ok((table, info)) => {
                let stats = *table.stats();
                tracing::info!(
                    "ELF 로딩 완료: {} — {} · 심볼 {}개 (DWARF {} + 심볼 테이블 {})",
                    info.file_name,
                    info.summary(),
                    table.len(),
                    stats.dwarf_vars,
                    stats.symtab_only
                );
                // ⚠️ 디버그 정보가 없으면 **반드시 알린다.** 조용히 넘어가면 구조체 멤버를 쓰는
                // A2L 항목이 전부 "못 찾음"으로 나오는데, 원인이 화면 어디에도 없다.
                if !stats.has_debug_info {
                    tracing::warn!(
                        "이 ELF에는 디버그 정보(.debug_info)가 없습니다 — 구조체 멤버(`a.b`)를 쓰는 A2L 항목은 풀 수 없습니다"
                    );
                }
                self.table = Some(table);
                self.info = Some(info);
                self.state = SymLoadState::Loaded;
            }
            Err(err) => {
                tracing::warn!("ELF 로딩 실패: {err}");
                self.table = None;
                self.info = None;
                self.state = SymLoadState::Failed(err);
            }
        }
    }

    /// 불러온 표를 버린다. 로딩 중이면 결과를 무시하도록 채널만 끊는다.
    pub fn clear(&mut self) {
        self.state = SymLoadState::Idle;
        self.rx = None;
        self.table = None;
        self.info = None;
    }
}

/// 파일 하나를 읽어 심볼 표와 요약을 만든다. **블로킹**이므로 UI 스레드에서 부르지 말 것.
pub fn load_blocking(path: &Path) -> LoadResult {
    let metadata = std::fs::metadata(path).map_err(|e| SymError::Io(e.to_string()))?;
    let file_bytes = metadata.len();
    if file_bytes > MAX_ELF_FILE_BYTES {
        return Err(SymError::TooLarge {
            bytes: file_bytes,
            limit: MAX_ELF_FILE_BYTES,
        });
    }

    let bytes = std::fs::read(path).map_err(|e| SymError::Io(e.to_string()))?;
    let file_name = path
        .file_name()
        .map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned());

    elf::parse(&bytes, file_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_ELF: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/test_data/TestPrj.elf");

    #[test]
    fn a_finished_worker_hands_the_table_over_on_the_next_poll() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut loader = SymLoader::default();
        loader.start_with_notify(PathBuf::from(TEST_ELF), move || {
            let _ = tx.send(());
        });
        // 워커가 끝났다고 알릴 때까지 기다린다.
        rx.recv_timeout(std::time::Duration::from_secs(60))
            .expect("워커가 끝나지 않았다");
        loader.poll();

        assert_eq!(loader.state(), &SymLoadState::Loaded);
        assert_eq!(loader.info().unwrap().machine, "TriCore");
        assert_eq!(
            loader.table().unwrap().resolve("teststruct.b").unwrap().address,
            0x7000_00A0
        );
    }

    #[test]
    fn a_missing_file_fails_without_leaving_a_stale_table() {
        let mut loader = SymLoader::default();
        loader.finish(load_blocking(Path::new("존재하지_않는_파일.elf")));
        assert!(matches!(loader.state(), SymLoadState::Failed(SymError::Io(_))));
        assert!(loader.table().is_none());
    }

    /// DWARF 전체 순회가 실제로 얼마나 걸리는지. 판정은 하지 않고 수치만 남긴다 —
    /// 나중에 동기(`load_now`)로 되돌릴지 판단할 근거다.
    ///
    /// **반드시 `--release`로.** 디버그 빌드는 10배 이상 느려 실제 부하를 대변하지 못한다.
    /// `cargo test --release -- --ignored --nocapture elf_load_cost`
    #[test]
    #[ignore]
    fn elf_load_cost() {
        let started = std::time::Instant::now();
        let (table, info) = load_blocking(Path::new(TEST_ELF)).expect("ELF 해석 실패");
        let elapsed = started.elapsed();
        let stats = *table.stats();
        println!(
            "{} ({} 바이트) — {:?} · CU {}개 · 심볼 {}개 (DWARF {} + 심볼 테이블 {})",
            info.file_name,
            info.file_bytes,
            elapsed,
            stats.cu_count,
            table.len(),
            stats.dwarf_vars,
            stats.symtab_only
        );
    }
}
