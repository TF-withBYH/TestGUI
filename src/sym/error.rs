/// ELF/DWARF를 읽는 도중 나올 수 있는 오류.
///
/// [`FwError`](crate::fw/error/FwError)와 같은 방침이다 — `thiserror`가 속성에서
/// `Display`/`std::error::Error`를 생성한다. I/O 오류를 문자열로 눌러 담는 이유는 같다:
/// [`SymLoadState`](crate::sym::loader::SymLoadState)에 담기려면 `Clone + PartialEq`여야 한다.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SymError {
    /// 파일을 열거나 읽지 못했다.
    #[error("파일을 읽지 못했습니다: {0}")]
    Io(String),
    /// 방어 상한을 넘는 크기.
    #[error("파일이 너무 큽니다: {bytes} 바이트 (상한 {limit} 바이트)")]
    TooLarge { bytes: u64, limit: u64 },
    /// ELF 매직(`\x7FELF`)이 아니다. HEX나 다른 파일을 잘못 고른 경우다.
    #[error("ELF 파일이 아닙니다 (앞 4바이트가 \x7FELF가 아닙니다)")]
    NotElf,
    /// ELF이긴 한데 구조를 해석하지 못했다 (잘린 섹션 헤더 등).
    #[error("ELF 구조를 해석하지 못했습니다: {0}")]
    Malformed(String),
    /// 디버그 섹션이 압축돼 있다 (`SHF_COMPRESSED`, GCC `-gz`).
    ///
    /// **조용히 넘기지 않는다.** 넘기면 심볼이 0개인 채로 "성공"해, 모든 A2L 항목이 "못 찾음"이
    /// 되는데 원인은 화면 어디에도 안 나온다. `object`의 `compression` feature를 끈 대가이며,
    /// 켜면 flate2+ruzstd가 딸려 온다.
    #[error("디버그 섹션 {0}이(가) 압축돼 있어 읽을 수 없습니다 — 링커에서 -gz 옵션을 빼고 다시 빌드하세요")]
    CompressedDebugInfo(String),
    /// DWARF를 해석하지 못했다.
    #[error("디버그 정보(DWARF)를 해석하지 못했습니다: {0}")]
    Dwarf(String),
    /// 주소가 있는 심볼이 하나도 없다.
    #[error("주소를 가진 심볼이 하나도 없습니다")]
    NoSymbols,
}
