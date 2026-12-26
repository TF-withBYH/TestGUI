//! 디버그 정보(ELF/DWARF)에서 **이름 → 주소**를 얻는 계층.
//!
//! [`fw`](crate::fw)가 "굽는 파일"의 포맷을 안다면 이 모듈은 "빌드 산출물"의 포맷을 안다.
//! 위로는 [`a2l`](crate::a2l)만 이 모듈을 쓰고, 이 모듈은 **A2L도 UI도 모른다** —
//! `isotp` 위에 `uds`가 따로 선 것과 같은 구분이다.
//!
//! # 왜 `.symtab`만으로는 안 되는가
//! A2L은 `teststruct.b`처럼 **구조체 멤버를 이름으로 가리킨다.** `.symtab`에는 그런 이름이
//! 없고 `teststruct` 하나만 있다. 멤버의 오프셋은 `.debug_info`(DWARF)의 타입 정보에만
//! 있으므로, 멤버 주소를 얻는 길은 DWARF뿐이다.
//! (`test_data/TestPrj.elf`가 정확히 이 경우다 — 8바이트 `T_TestType` 구조체의 멤버 셋.)
//!
//! # 없는 것은 지어내지 않는다
//! 이름을 못 찾으면 [`ResolveError`](table::ResolveError)가 **이유와 함께** 나온다. 주소 0을
//! 돌려주지 않는다 — 주소 0으로 쓴 A2L은 "갱신됐다"고 보이면서 엉뚱한 메모리를 읽기 때문에,
//! 틀렸다는 사실이 화면 어디에도 남지 않는다. [`ucb`](crate::ucb)가 없는 바이트를 0으로 메우지
//! 않는 것과 같은 규칙이다.

pub mod dwarf;
pub mod elf;
pub mod error;
pub mod loader;
pub mod table;
pub mod types;
