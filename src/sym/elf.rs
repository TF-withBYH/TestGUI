//! ELF 컨테이너를 열어 [`SymbolTable`]을 만든다.
//!
//! 여기서 하는 일은 **껍데기를 벗기는 것까지**다: 헤더를 읽고, `.symtab`을 훑고,
//! `.debug_*` 섹션 바이트를 꺼내 [`dwarf`](crate::sym::dwarf)에 넘긴다.
//! 타입 트리를 만드는 어려운 일은 전부 그쪽에 있다.

use std::collections::HashMap;

use object::read::{Object, ObjectSection, ObjectSymbol};
use object::{BinaryFormat, CompressionFormat, SectionKind, SymbolKind};

use crate::sym::dwarf;
use crate::sym::error::SymError;
use crate::sym::table::{Root, SymSource, SymStats, SymbolTable};
use crate::sym::types::TypeStore;

/// ELF 매직. 앞 4바이트가 이것이 아니면 볼 것도 없다.
const ELF_MAGIC: &[u8; 4] = b"\x7fELF";

/// 파일 자체에 대한 사실. 화면 요약 줄이 그대로 보여 준다.
///
/// 심볼이 몇 개인지 같은 것은 여기 없다 — 그쪽은 [`SymbolTable::stats`]에 있다.
/// 이 구조체는 "이 파일이 무엇인가"만 답한다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElfInfo {
    pub file_name: String,
    pub file_bytes: u64,
    /// 32 또는 64.
    pub class_bits: u8,
    pub little_endian: bool,
    /// `e_machine`을 사람이 읽는 이름으로. 모르는 값은 `0x2C` 꼴로 남긴다.
    pub machine: String,
    pub entry_point: u64,
}

impl ElfInfo {
    /// `ELF32 LE · TriCore · entry A000_0000` 꼴의 한 줄.
    pub fn summary(&self) -> String {
        let endian = if self.little_endian { "LE" } else { "BE" };
        format!(
            "ELF{} {} · {} · entry {:08X}",
            self.class_bits, endian, self.machine, self.entry_point
        )
    }
}

/// ELF 바이트열을 해석해 심볼 표를 만든다.
///
/// 디버그 정보가 없어도 **오류가 아니다** — `.symtab`만으로 표를 만들고
/// [`SymStats::has_debug_info`]를 내려, 화면이 "구조체 멤버는 풀 수 없다"고 알린다.
pub fn parse(bytes: &[u8], file_name: String) -> Result<(SymbolTable, ElfInfo), SymError> {
    if bytes.len() < 4 || &bytes[..4] != ELF_MAGIC {
        return Err(SymError::NotElf);
    }

    let file = object::read::File::parse(bytes).map_err(|e| SymError::Malformed(e.to_string()))?;
    if file.format() != BinaryFormat::Elf {
        return Err(SymError::NotElf);
    }

    let little_endian = file.is_little_endian();
    let info = ElfInfo {
        file_name,
        file_bytes: bytes.len() as u64,
        class_bits: if file.is_64() { 64 } else { 32 },
        little_endian,
        // `object`의 `Architecture`는 TriCore를 모른다(`Unknown`이 된다). 헤더의 `e_machine`을
        // 직접 읽는 이유가 그것이다 — 화면에 "Unknown"만 뜨면 파일을 잘못 골랐는지 판단할 수 없다.
        machine: machine_name(read_e_machine(bytes, little_endian)),
        entry_point: file.entry(),
    };

    // ── DWARF ────────────────────────────────────────────────────────────────
    let endian = if little_endian {
        gimli::RunTimeEndian::Little
    } else {
        gimli::RunTimeEndian::Big
    };
    let mut section_data: HashMap<String, &[u8]> = HashMap::new();
    let mut has_debug_info = false;

    // `.debug_*`만 모으면 된다. gimli가 이름으로 찾아가므로 섹션 목록을 우리가 알 필요가 없다.
    for section in file.sections() {
        let Ok(name) = section.name() else { continue };
        if !name.starts_with(".debug_") && !name.starts_with(".zdebug_") {
            continue;
        }
        // ⚠️ 압축된 디버그 섹션은 조용히 넘기지 않는다. 넘기면 심볼 0개인 채로 "성공"해서
        // 모든 A2L 항목이 "못 찾음"이 되는데, 원인은 화면 어디에도 나오지 않는다.
        match section.compressed_file_range() {
            Ok(range) if range.format != CompressionFormat::None => {
                return Err(SymError::CompressedDebugInfo(name.to_owned()));
            }
            Ok(_) => {}
            Err(e) => return Err(SymError::Malformed(e.to_string())),
        }
        let Ok(data) = section.data() else { continue };
        if name == ".debug_info" && !data.is_empty() {
            has_debug_info = true;
        }
        section_data.insert(name.to_owned(), data);
    }

    // 없는 섹션은 빈 슬라이스로 준다 — gimli는 그것을 정상으로 받는다. 이 프로젝트의 시험용
    // ELF(TASKING, DWARF 3)에는 `.debug_str`이 아예 없어서 이 경로를 늘 밟는다.
    let dwarf = gimli::Dwarf::load(|id| -> Result<gimli::EndianSlice<'_, gimli::RunTimeEndian>, SymError> {
        Ok(gimli::EndianSlice::new(
            section_data.get(id.name()).copied().unwrap_or(&[]),
            endian,
        ))
    })?;

    let mut types = TypeStore::default();
    let mut roots: HashMap<String, Root> = HashMap::new();
    let mut stats = SymStats {
        has_debug_info,
        ..SymStats::default()
    };

    if has_debug_info {
        dwarf::collect(&dwarf, &mut types, &mut roots, &mut stats)?;
    }
    stats.dwarf_vars = roots.len();

    // ── .symtab 보완 ─────────────────────────────────────────────────────────
    // DWARF가 이긴다. 타입이 딸려 오는 쪽이라 멤버로 들어갈 수 있기 때문이다.
    for symbol in file.symbols() {
        // 함수/파일/섹션 심볼은 제외 —  (변수만 담는다).
        if symbol.kind() != SymbolKind::Data {
            continue;
        }
        // 선언만 있고 정의가 없는 심볼(extern 등) 제외 — 실주소가 없는데 표에 있으면 엉뚱한 주소를 "있는 것"으로 띄울수 있다.
        if !symbol.is_definition() {
            continue;
        }
        let Ok(name) = symbol.name() else { continue }; // 이름을 몰라도 표에 넣을 수 없다 — 조용히 건너뛴다.
        // 이름 없음/이미 DWARF가 채운 것(contains_key) 제외 — DWARF가 이긴다. 타입 있는 쪽을 무시하고 덮어쓰면 멤버 접근이 사라진다.
        //    이 분기에서는 symtab_only를 세지 않는다 — 그 심볼의 정식 출처는 DWARF이므로.
        if name.is_empty() || roots.contains_key(name) {
            continue;
        }
        // ④ SHN_ABS 같은 섹션 없는 심볼 제외 — 실제 배치된 메모리 주소가 아니므로(§주석 위).
        if symbol.section().index().is_none() {
            continue;
        }
        roots.insert(
            name.to_owned(),
            Root {
                address: symbol.address(),
                size: symbol.size(),
                // `.symtab`에는 타입이 없다 — 오류가 아니라 사실이다. `.`으로 들어가려 하면
                // `ResolveError::NoTypeInfo`가 이유를 말한다.
                ty: None,
                source: SymSource::SymTab,
            },
        );
        stats.symtab_only += 1; // DWARF 빈곳을 메운 수 — 화면 요약줄이 보여 준다.
    }

    if roots.is_empty() {
        return Err(SymError::NoSymbols);
    }

    Ok((SymbolTable::new(roots, types, stats), info))
}

/// `e_machine`(헤더 오프셋 18, 2바이트). `object`가 모르는 기계도 숫자로는 읽을 수 있다.
fn read_e_machine(bytes: &[u8], little_endian: bool) -> u16 {
    let Some(raw) = bytes.get(18..20) else { return 0 };
    let raw = [raw[0], raw[1]];
    if little_endian {
        u16::from_le_bytes(raw)
    } else {
        u16::from_be_bytes(raw)
    }
}

/// 이름을 아는 것만 적는다. 나머지는 숫자 그대로 — 지어내지 않는다.
fn machine_name(machine: u16) -> String {
    match machine {
        0x02 => "SPARC".to_owned(),
        0x03 => "x86".to_owned(),
        0x08 => "MIPS".to_owned(),
        0x14 => "PowerPC".to_owned(),
        0x28 => "ARM".to_owned(),
        // 이 프로젝트가 실제로 다루는 것. AURIX(TC3xx)가 여기 온다.
        0x2C => "TriCore".to_owned(),
        0x3E => "x86-64".to_owned(),
        0x53 => "AVR".to_owned(),
        0x5A => "RH850(V850)".to_owned(),
        0xB7 => "AArch64".to_owned(),
        0xF3 => "RISC-V".to_owned(),
        other => format!("0x{other:02X}"),
    }
}

/// `.symtab`에 있지만 데이터가 아닌 섹션 종류(코드 등)를 걸러 낼 때 쓸 수 있도록 남겨 둔 헬퍼.
/// 지금은 [`SymbolKind`]로 충분해서 쓰지 않는다.
#[allow(dead_code)]
fn is_data_section(kind: SectionKind) -> bool {
    matches!(
        kind,
        SectionKind::Data | SectionKind::ReadOnlyData | SectionKind::UninitializedData
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_ELF: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/test_data/TestPrj.elf");
    const TEST_HEX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/test_data/TestPrj.hex");

    fn load() -> (SymbolTable, ElfInfo) {
        let bytes = std::fs::read(TEST_ELF).expect("시험용 ELF를 읽지 못했습니다");
        parse(&bytes, "TestPrj.elf".to_owned()).expect("ELF 해석 실패")
    }

    #[test]
    fn the_shipped_test_elf_is_a_32bit_little_endian_tricore_image() {
        let (_, info) = load();
        assert_eq!(info.class_bits, 32);
        assert!(info.little_endian);
        assert_eq!(info.machine, "TriCore");
        assert_eq!(info.entry_point, 0xA000_0000);
    }

    #[test]
    fn a_file_that_is_not_elf_fails_with_a_clear_reason() {
        // Intel HEX는 ASCII 텍스트라 매직에서 바로 걸린다.
        let bytes = std::fs::read(TEST_HEX).expect("시험용 HEX를 읽지 못했습니다");
        assert_eq!(parse(&bytes, "TestPrj.hex".to_owned()), Err(SymError::NotElf));
        assert_eq!(parse(b"", "empty".to_owned()), Err(SymError::NotElf));
    }

    /// `.symtab`에 있는 데이터 심볼은 **하나도 빠지지 않아야 한다.**
    ///
    /// 이 파일은 24개가 전부 DWARF에도 있어 `symtab_only`가 0이지만, 그것은 이
    /// 파일의 사정일 뿐이다 — 지키고 싶은 성질은 "어느 쪽에서 왔든 표에 있다"다.
    /// (`readelf -sW`의 OBJECT 심볼 목록과 대조한 값이다.)
    #[test]
    fn no_data_symbol_from_the_symbol_table_goes_missing() {
        let (table, _) = load();
        for name in [
            "abc",
            "teststruct",
            "g_cpuSyncEvent",
            "bmhd_0_orig",
            "bmhd_3_copy",
            "IfxScuCcu_MA_percent",
            "_malloc_start",
        ] {
            assert!(table.root(name).is_some(), "{name}이(가) 표에 없다");
        }

        // UCB 블록은 `.rodata`에 놓인 배열이다 (readelf: 0xAF400000, 500바이트).
        let bmhd = table.resolve("bmhd_0_orig").expect("bmhd_0_orig를 찾지 못했다");
        assert_eq!(bmhd.address, 0xAF40_0000);

        // 함수는 담지 않는다 — A2L은 코드 주소를 가리키지 않는다.
        assert!(table.root("core0_main").is_none(), "함수 심볼이 들어왔다");

        // DWARF가 이기므로 합계가 중복로 부풀지 않았는지.
        let stats = *table.stats();
        assert_eq!(table.len(), stats.dwarf_vars + stats.symtab_only);
    }
}
