//! DWARF(`.debug_info`)에서 전역 변수와 **타입 트리**를 뽑는다.
//!
//! `.symtab`이 못 하는 일 하나를 위해 이 모듈이 있다: **구조체 멤버의 오프셋**.
//! A2L은 `teststruct.b`처럼 멤버를 이름으로 가리키는데, 그 `+4`가 적혀 있는 곳은 여기뿐이다.
//!
//! # 실물에서 확인한 함정들
//! 기준 파일은 `test_data/TestPrj.elf`(TASKING VX-toolset, **DWARF 3**, TriCore)이다.
//!
//! 1. **`DW_AT_data_member_location`이 상수가 아니라 exprloc 블록이다.**
//!    DWARF 4+에서 흔한 `DW_FORM_data*`(→ [`AttributeValue::Udata`]) 대신
//!    `DW_OP_plus_uconst`가 든 블록으로 온다. `Udata`만 받으면 **모든 멤버 오프셋이 0**이 되어
//!    `teststruct.b`와 `teststruct.c`가 구조체와 같은 주소로 나온다 —
//!    오류 없이 틀린 값이 나오는 경로라 `a_struct_member_resolves_to_its_own_address`가 지킨다.
//! 2. **`DW_AT_location`도 exprloc다.** `DW_OP_addr` **하나뿐인** 식만 전역 변수로 받는다.
//!    레지스터·프레임 기준·loclist는 지역 변수라 조용히 건너뛴다(주소가 없는 것이 정상이다).
//! 3. **CU를 넘는 타입 참조가 있다.** 이 파일은 `DW_TAG_imported_unit`을 쓰므로 `DW_AT_type`이
//!    같은 CU 안(`UnitRef`)일 수도, 다른 CU(`DebugInfoRef`)일 수도 있다. 그래서 캐시 키를
//!    **`.debug_info` 전역 오프셋**으로 잡는다 — `UnitRef`만 처리하면 라이브러리 쪽 타입이
//!    통째로 안 풀린다.
//! 4. **`.debug_str` 섹션이 아예 없다.** 이름이 `DW_FORM_string`으로 인라인돼 있어서,
//!    문자열은 반드시 [`gimli::Dwarf::attr_string`]으로 읽는다(두 형식을 같은 길로 처리한다).
//! 5. **모르는 attribute가 있다**(`Unknown AT value: 2300`, TASKING 벤더 확장).
//!    모르는 것을 만나면 실패하는 코드를 쓰지 말 것 — 그냥 넘긴다.

use std::collections::HashMap;

use gimli::AttributeValue;

use crate::sym::error::SymError;
use crate::sym::table::{Root, SymSource, SymStats};
use crate::sym::types::{Member, TypeDef, TypeId, TypeStore};

type Slice<'a> = gimli::EndianSlice<'a, gimli::RunTimeEndian>;
type Dw<'a> = gimli::Dwarf<Slice<'a>>;
type Unit<'a> = gimli::Unit<Slice<'a>>;
/// DIE 하나. gimli 0.34에서 `DebuggingInformationEntry`는 수명 인자를 갖지 않는다.
type Die<'a> = gimli::DebuggingInformationEntry<Slice<'a>>;

/// 타입을 따라 들어갈 수 있는 최대 깊이. 순환하는 타입 그래프에 대한 방어다 —
/// 자리를 먼저 잡는 방식([`TypeStore::reserve_slot`])이 대부분을 막지만, `typedef`처럼
/// 슬롯을 안 잡고 그대로 통과시키는 경로가 남아 있다.
const MAX_TYPE_DEPTH: usize = 64;

/// CU 하나와 그것이 `.debug_info`에서 시작하는 위치.
struct UnitEntry<'a> {
    /// `.debug_info` 안에서의 시작 오프셋. 전역 오프셋으로 CU를 되찾는 데 쓴다.
    start: usize,
    unit: Unit<'a>,
}

/// 모든 CU를 훑어 전역 변수와 타입을 모은다.
pub(crate) fn collect(
    dwarf: &Dw<'_>,
    types: &mut TypeStore,
    roots: &mut HashMap<String, Root>,
    stats: &mut SymStats,
) -> Result<(), SymError> {
    // ── 1) CU를 전부 펼쳐 둔다 ──────────────────────────────────────────────
    // 타입 참조가 CU를 넘나들기 때문에, 조회할 때마다 헤더부터 다시 읽을 수는 없다.
    let mut units: Vec<UnitEntry<'_>> = Vec::new();
    let mut headers = dwarf.units();
    while let Some(header) = headers.next().map_err(dwarf_err)? {
        // `units()`가 도는 것은 전부 `.debug_info` 안이므로 섹션 오프셋이 곧 전역 오프셋이다.
        let start = header.offset().0;
        if stats.dwarf_version.is_none() {
            stats.dwarf_version = Some(header.encoding().version);
        }
        // CU 하나가 깨져도 나머지는 살린다 — 손으로 못 고치는 남의 라이브러리 때문에
        // 파일 전체를 못 읽게 되면 쓸 수가 없다.
        match dwarf.unit(header) {
            Ok(unit) => units.push(UnitEntry { start, unit }),
            Err(err) => tracing::debug!("CU 하나를 건너뜁니다 (+{start:#x}): {err}"),
        }
    }
    // `units()`는 이미 오프셋 순이지만, 이분 탐색의 근거를 코드에 남겨 둔다.
    units.sort_by_key(|u| u.start);
    stats.cu_count = units.len();

    // ── 2) CU마다 최상위 변수를 훑는다 ──────────────────────────────────────
    let mut cache: HashMap<usize, TypeId> = HashMap::new();

    for index in 0..units.len() {
        let unit = &units[index].unit;
        let mut tree = match unit.entries_tree(None) {
            Ok(tree) => tree,
            Err(err) => {
                tracing::debug!("CU 하나의 DIE 트리를 건너뜁니다: {err}");
                continue;
            }
        };
        let Ok(root) = tree.root() else { continue };

        // 최상위 변수만 본다(CU DIE의 직계 자식). 함수 안의 `static` 지역 변수까지 끌어오면
        // 서로 다른 함수의 같은 이름이 부딪히는데, 어느 쪽이 이겼는지 알 방법이 없다.
        let mut found: Vec<(String, u64, Option<usize>)> = Vec::new();
        let mut children = root.children();
        while let Ok(Some(child)) = children.next() {
            let entry = child.entry();
            if entry.tag() != gimli::DW_TAG_variable {
                continue;
            }
            let Some(address) = static_address(unit, entry) else {
                continue;
            };
            let Some(name) = die_name(dwarf, unit, entry) else {
                continue;
            };
            found.push((name, address, type_ref(unit, entry)));
        }

        // 트리 순회가 끝난 뒤에 타입을 푼다 — 타입 해석이 다른 CU의 트리를 새로 열기 때문에
        // 여기서 섞으면 빌림이 겹쳐 읽기 어려워진다.
        for (name, address, type_global) in found {
            let ty = type_global.and_then(|g| type_at(dwarf, &units, types, &mut cache, g, 0));
            let size = ty.and_then(|id| types.get(id)).map_or(0, |def| def.size(types));
            roots.insert(
                name,
                Root {
                    address,
                    size,
                    ty,
                    source: SymSource::Dwarf,
                },
            );
        }
    }

    Ok(())
}

/// `DW_AT_location`이 **`DW_OP_addr` 하나뿐인** 식일 때만 그 주소를 준다.
///
/// 나머지(레지스터·프레임 기준·loclist·`DW_OP_piece`가 붙은 쪼개진 변수)는 `None`이다.
/// 억지로 주소를 짜내면 지역 변수가 전역 심볼로 둔갑한다.
fn static_address(unit: &Unit<'_>, entry: &Die<'_>) -> Option<u64> {
    let AttributeValue::Exprloc(expr) = entry.attr_value(gimli::DW_AT_location)? else {
        return None;
    };
    let mut ops = expr.operations(unit.encoding());
    let first = ops.next().ok()??;
    let gimli::Operation::Address { address } = first else {
        return None;
    };
    // 뒤에 뭐가 더 붙어 있으면 단순한 전역 변수가 아니다.
    if ops.next().ok()?.is_some() {
        return None;
    }
    Some(address)
}

/// `DW_AT_name`을 문자열로. `.debug_str`이 없는 파일도 있으므로 반드시 `attr_string`을 거친다.
fn die_name(dwarf: &Dw<'_>, unit: &Unit<'_>, entry: &Die<'_>) -> Option<String> {
    let value = entry.attr_value(gimli::DW_AT_name)?;
    let text = dwarf.attr_string(unit, value).ok()?;
    let name = text.to_string_lossy().into_owned();
    if name.is_empty() { None } else { Some(name) }
}

/// `DW_AT_type`이 가리키는 곳의 **`.debug_info` 전역 오프셋**.
fn type_ref(unit: &Unit<'_>, entry: &Die<'_>) -> Option<usize> {
    match entry.attr_value(gimli::DW_AT_type)? {
        // 같은 CU 안.
        AttributeValue::UnitRef(offset) => Some(offset.to_debug_info_offset(&unit.header)?.0),
        // 다른 CU. `DW_TAG_imported_unit`을 쓰는 툴체인에서 실제로 나온다.
        AttributeValue::DebugInfoRef(offset) => Some(offset.0),
        _ => None,
    }
}

/// `DW_AT_byte_size`. 없으면 `None` — 0으로 때우지 않는다.
fn byte_size(entry: &Die<'_>) -> Option<u64> {
    entry.attr(gimli::DW_AT_byte_size)?.udata_value()
}

/// `DW_AT_data_member_location`. **상수 형식과 exprloc 형식을 모두** 받는다.
///
/// ⚠️ 이 함수의 exprloc 갈래가 이 모듈에서 가장 중요한 부분이다 — 빠뜨리면 DWARF 2/3
/// 툴체인에서 모든 멤버 오프셋이 0이 되고, 그 사실이 어디에도 드러나지 않는다.
fn member_offset(unit: &Unit<'_>, entry: &Die<'_>) -> u64 {
    let Some(attr) = entry.attr(gimli::DW_AT_data_member_location) else {
        // 공용체(union) 멤버는 이 속성이 아예 없다. 그때는 0이 맞다.
        return 0;
    };
    if let Some(value) = attr.udata_value() {
        return value;
    }
    if let Some(value) = attr.sdata_value() {
        return value.max(0) as u64;
    }
    if let AttributeValue::Exprloc(expr) = attr.value() {
        let mut ops = expr.operations(unit.encoding());
        if let Ok(Some(gimli::Operation::PlusConstant { value })) = ops.next() {
            return value;
        }
    }
    0
}

/// 전역 오프셋이 어느 CU에 속하는지. `units`가 오프셋 오름차순이라는 성질 위의 이분 탐색이다.
fn unit_index_for(units: &[UnitEntry<'_>], global: usize) -> Option<usize> {
    let index = units.partition_point(|u| u.start <= global);
    if index == 0 { None } else { Some(index - 1) }
}

/// 전역 오프셋에 있는 타입 DIE를 [`TypeDef`]로 바꾼다. 결과는 오프셋을 키로 캐시한다.
fn type_at<'a>(
    dwarf: &Dw<'a>,
    units: &[UnitEntry<'a>],
    types: &mut TypeStore,
    cache: &mut HashMap<usize, TypeId>,
    global: usize,
    depth: usize,
) -> Option<TypeId> {
    if depth > MAX_TYPE_DEPTH {
        return None;
    }
    if let Some(id) = cache.get(&global) {
        return Some(*id);
    }

    let index = unit_index_for(units, global)?;
    let unit = &units[index].unit;
    let unit_offset = gimli::DebugInfoOffset(global).to_unit_offset(&unit.header)?;

    let mut tree = unit.entries_tree(Some(unit_offset)).ok()?;
    let node = tree.root().ok()?;
    let entry = node.entry();
    let tag = entry.tag();
    let name = die_name(dwarf, unit, entry);
    let size = byte_size(entry);
    let inner = type_ref(unit, entry);

    match tag {
        // ── 그대로 통과시키는 것들 ─────────────────────────────────────────
        // A2L에 적히는 이름은 `T_TestType`이 아니라 `teststruct.b`다. typedef/const/volatile은
        // 주소 계산에 아무 영향이 없으므로 실체를 가리키게 하고 슬롯도 만들지 않는다.
        gimli::DW_TAG_typedef
        | gimli::DW_TAG_const_type
        | gimli::DW_TAG_volatile_type
        | gimli::DW_TAG_restrict_type
        | gimli::DW_TAG_atomic_type => {
            drop(tree);
            let id = inner.and_then(|g| type_at(dwarf, units, types, cache, g, depth + 1))?;
            cache.insert(global, id);
            Some(id)
        }

        // ── 구조체·공용체 ──────────────────────────────────────────────────
        gimli::DW_TAG_structure_type | gimli::DW_TAG_union_type | gimli::DW_TAG_class_type => {
            // 멤버를 읽기 **전에** 자리를 잡고 캐시에 넣는다. 자기 자신을 가리키는 타입
            // (`struct node { struct node *next; }`)에서 무한 재귀를 막는 유일한 방법이다.
            let id = types.reserve_slot();
            cache.insert(global, id);

            let mut raw: Vec<(String, u64, Option<usize>)> = Vec::new();
            let mut children = node.children();
            while let Ok(Some(child)) = children.next() {
                let child_entry = child.entry();
                if child_entry.tag() != gimli::DW_TAG_member {
                    continue;
                }
                let Some(member_name) = die_name(dwarf, unit, child_entry) else {
                    continue;
                };
                raw.push((
                    member_name,
                    member_offset(unit, child_entry),
                    type_ref(unit, child_entry),
                ));
            }
            drop(tree);

            let members = raw
                .into_iter()
                .map(|(member_name, offset, ty_global)| {
                    let ty = ty_global
                        .and_then(|g| type_at(dwarf, units, types, cache, g, depth + 1))
                        // 타입을 못 푼 멤버도 **오프셋은 맞다.** 자리를 지우면 그 뒤 멤버의
                        // 이름을 못 찾게 되므로, 크기 0짜리 잎으로 남긴다.
                        .unwrap_or_else(|| {
                            types.push(TypeDef::Leaf {
                                name: String::new(),
                                size: 0,
                            })
                        });
                    Member {
                        name: member_name,
                        offset,
                        ty,
                    }
                })
                .collect();

            types.fill(
                id,
                TypeDef::Struct {
                    name: name.unwrap_or_else(|| "(무명 구조체)".to_owned()),
                    size: size.unwrap_or(0),
                    members,
                },
            );
            Some(id)
        }

        // ── 배열 ───────────────────────────────────────────────────────────
        gimli::DW_TAG_array_type => {
            let id = types.reserve_slot();
            cache.insert(global, id);

            // 차원은 `DW_TAG_subrange_type`의 **나열 순서대로 바깥 → 안쪽**이다.
            // ⚠️ 개수를 곱해 1차원으로 눕히지 말 것 — `mat[1]`(행)이 `flat[1]`(원소 하나)로
            // 조용히 어긋나고, A2L의 `[r][c]`는 두 번째 첨자에서 `NotAnArray`로 죽는다.
            // 차원마다 Array를 겹쳐야 `table::resolve`가 한 번에 한 차원씩 소비할 수 있다.
            let mut counts: Vec<Option<u64>> = Vec::new();
            let mut children = node.children();
            while let Ok(Some(child)) = children.next() {
                let child_entry = child.entry();
                if child_entry.tag() != gimli::DW_TAG_subrange_type {
                    continue;
                }
                counts.push(subrange_count(child_entry));
            }
            drop(tree);

            let elem = inner.and_then(|g| type_at(dwarf, units, types, cache, g, depth + 1))?;
            fill_nested_array(types, id, elem, &counts);
            Some(id)
        }

        // ── 그 밖에는 전부 잎 ──────────────────────────────────────────────
        // 포인터도 여기 온다. ⚠️ **따라가지 않는 것이 의도다** — 가리키는 곳은 런타임 값이라
        // 정적으로 알 수 없는데, 따라가면 그럴듯한 주소가 나와 틀렸다는 사실이 드러나지 않는다.
        _ => {
            let address_size = u64::from(unit.encoding().address_size);
            drop(tree);
            let id = types.push(TypeDef::Leaf {
                name: name.unwrap_or_else(|| tag_label(tag)),
                size: size.unwrap_or(if tag == gimli::DW_TAG_pointer_type {
                    address_size
                } else {
                    0
                }),
            });
            cache.insert(global, id);
            Some(id)
        }
    }
}

/// `DW_TAG_subrange_type`이 말하는 원소 개수.
///
/// `DW_AT_count`가 있으면 그대로, 없으면 `DW_AT_upper_bound + 1`이다. 둘 다 없으면
/// 크기를 모르는 배열(`int x[]`)이라 `None` — 0이라고 우기면 첨자가 전부 범위 초과가 된다.
fn subrange_count(entry: &Die<'_>) -> Option<u64> {
    if let Some(attr) = entry.attr(gimli::DW_AT_count)
        && let Some(count) = attr.udata_value()
    {
        return Some(count);
    }
    let attr = entry.attr(gimli::DW_AT_upper_bound)?;
    if let Some(upper) = attr.udata_value() {
        return Some(upper.saturating_add(1));
    }
    // 음수 상한은 "원소 0개"라는 뜻이다(빈 배열).
    let upper = attr.sdata_value()?;
    Some(if upper < 0 { 0 } else { upper as u64 + 1 })
}

/// 차원 개수만큼 [`TypeDef::Array`]를 겹쳐 채운다.
///
/// `outer`는 호출부가 **이미 예약해 캐시에 넣은** 바깥 차원의 번호다(순환 방어). `counts`는
/// 바깥 → 안쪽 순서이고, 각 차원의 원소 수가 `None`이면 크기를 모르는 차원이다. `elem`은
/// 가장 안쪽 차원의 요소 타입이다.
///
/// ```text
/// counts = [Some(5), Some(10)], elem = unsigned char
///   → outer(예약된 번호): Array{ count=5,  elem: Array{ count=10, elem: unsigned char } }
/// ```
///
/// 두 차원을 **곱해서 한 겹으로 만들지 않는 것**이 핵심이다. `table::resolve`는 `[1]`을 만나면
/// 현재 배열의 `elem_size`만큼 더하고 요소 타입으로 내려가는데, 겹쳐 두면 두 번째 `[2]`가
/// 안쪽 배열을 만나 정확히 `+2`를 더한다.
fn fill_nested_array(types: &mut TypeStore, outer: TypeId, elem: TypeId, counts: &[Option<u64>]) {
    let mut current = elem;
    // 안쪽 차원부터 만든다 — `counts`의 마지막이 가장 안쪽이다.
    for count in counts.iter().skip(1).rev() {
        let elem_size = types.get(current).map_or(0, |def| def.size(types));
        current = types.push(TypeDef::Array {
            elem: current,
            elem_size,
            count: *count,
        });
    }

    // 바깥 차원은 호출부가 잡아 둔 슬롯에 채운다(그 슬롯이 캐시에 이미 들어 있다).
    let elem_size = types.get(current).map_or(0, |def| def.size(types));
    let count = counts.first().copied().flatten();
    types.fill(
        outer,
        TypeDef::Array {
            elem: current,
            elem_size,
            count,
        },
    );
}

/// 이름이 없는 타입에 붙일 표시. `DW_TAG_pointer_type` → `pointer`.
fn tag_label(tag: gimli::DwTag) -> String {
    tag.static_string().map_or_else(
        || format!("{tag}"),
        |s| s.strip_prefix("DW_TAG_").unwrap_or(s).to_owned(),
    )
}

fn dwarf_err(err: gimli::Error) -> SymError {
    SymError::Dwarf(err.to_string())
}

#[cfg(test)]
mod tests {
    use crate::sym::elf;
    use crate::sym::table::{ResolveError, SymSource, SymbolTable};
    use crate::sym::types::{TypeDef, TypeStore};

    use super::fill_nested_array;

    const TEST_ELF: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/test_data/TestPrj.elf");

    fn table() -> SymbolTable {
        let bytes = std::fs::read(TEST_ELF).expect("시험용 ELF를 읽지 못했습니다");
        elf::parse(&bytes, "TestPrj.elf".to_owned()).expect("ELF 해석 실패").0
    }

    /// **exprloc 오프셋 함정의 회귀 테스트다.**
    ///
    /// `DW_AT_data_member_location`을 `Udata`로만 읽으면 전부 `..9C`가 나온다 —
    /// 오류 하나 없이 A2L에 틀린 주소가 박히는 경로이므로 이 값들을 못으로 박아 둔다.
    /// (`readelf --debug-dump=info`로 대조: `T_TestType` 24바이트,
    ///  a@+0 · b@+4 · c@+6 · arr@+8(16바이트))
    #[test]
    fn a_struct_member_resolves_to_its_own_address() {
        let t = table();
        assert_eq!(t.resolve("teststruct").unwrap().address, 0x7000_009C);
        assert_eq!(t.resolve("teststruct.a").unwrap().address, 0x7000_009C);
        assert_eq!(t.resolve("teststruct.b").unwrap().address, 0x7000_00A0);
        assert_eq!(t.resolve("teststruct.c").unwrap().address, 0x7000_00A2);

        // 배열 멤버: 시작 주소는 +8, 원소는 `index × elem_size`(4바이트)로 계산된다.
        assert_eq!(t.resolve("teststruct.arr").unwrap().address, 0x7000_00A4);
        assert_eq!(t.resolve("teststruct.arr[2]").unwrap().address, 0x7000_00AC);
        assert_eq!(t.resolve("teststruct.arr[2]").unwrap().size, 4);

        // 타입까지 딸려 와야 멤버로 들어갈 수 있다 — 출처가 DWARF임을 함께 확인한다.
        let root = t.resolve("teststruct").unwrap();
        assert_eq!(root.source, SymSource::Dwarf);
        assert_eq!(root.size, 24);
        assert_eq!(t.resolve("teststruct.arr").unwrap().type_name, "unsigned int[4]");
    }

    #[test]
    fn a_plain_global_keeps_its_own_address() {
        let t = table();
        // `readelf -sW`: abc = 0x70000098, 4바이트.
        let abc = t.resolve("abc").unwrap();
        assert_eq!(abc.address, 0x7000_0098);
        assert_eq!(abc.size, 4);
    }

    /// ⚠️ **2차원 배열을 1차원으로 눕히면 `mat[1]`이 행이 아니라 원소 하나가 된다.**
    ///
    /// `testarray`는 `unsigned char[5][10]` @ `0x7000_00E8`이고, TASKING은 이것을
    /// **중첩 array 타입**(바깥 5 → 안쪽 10 → unsigned char)으로 낸다. 차원을 하나씩
    /// 소비해야 `[r][c]`가 맞는다 — 선형 첨자(`testarray[5]`)는 지원하지 않는다.
    #[test]
    fn a_multidimensional_array_is_indexed_one_dimension_at_a_time() {
        let t = table();

        let whole = t.resolve("testarray").unwrap();
        assert_eq!(whole.address, 0x7000_00E8);
        assert_eq!(whole.size, 50);
        // 차원은 C 선언 순서(바깥 → 안쪽)로 보여야 소스와 대조할 수 있다.
        assert_eq!(whole.type_name, "unsigned char[5][10]");

        let row = t.resolve("testarray[1]").unwrap();
        assert_eq!(row.address, 0x7000_00F2); // +1 × 10바이트
        assert_eq!(row.size, 10);

        let element = t.resolve("testarray[1][2]").unwrap();
        assert_eq!(element.address, 0x7000_00F4);
        assert_eq!(element.size, 1);
        assert_eq!(element.index_depth, 2);

        assert_eq!(t.resolve("testarray[4][9]").unwrap().address, 0x7000_0119);

        // 선형 첨자는 일부러 지원하지 않는다 — 바깥 차원(5)을 넘으면 명시적으로 실패한다.
        assert!(matches!(
            t.resolve("testarray[5]"),
            Err(ResolveError::IndexOutOfRange { count: 5, .. })
        ));
    }

    /// `DW_TAG_subrange_type`이 여러 개인 인코딩(GCC 계열)도 **중첩**으로 만들어야 한다.
    /// 이 픽스처(TASKING)에는 그 인코딩이 없어서, 순수 헬퍼로 따로 지킨다.
    #[test]
    fn multiple_subranges_become_nested_dimensions_not_a_product() {
        let mut types = TypeStore::default();
        let base = types.push(TypeDef::Leaf {
            name: "unsigned char".to_owned(),
            size: 1,
        });
        let outer = types.reserve_slot();
        fill_nested_array(&mut types, outer, base, &[Some(5), Some(10)]);

        let def = types.get(outer).unwrap();
        assert_eq!(def.size(&types), 50);
        assert_eq!(def.display_name(&types), "unsigned char[5][10]");
    }

    #[test]
    fn a_local_variable_never_becomes_a_global_symbol() {
        let t = table();
        // 지역 변수는 `DW_OP_addr`가 아니라 프레임/레지스터 기준이라 표에 없어야 한다.
        // (`Ifx__jump_and_link`의 매개변수 `fun`이 그런 DIE다.)
        assert!(t.root("fun").is_none(), "지역 변수/매개변수가 전역 심볼로 들어왔다");
    }

    #[test]
    fn the_debug_info_of_the_shipped_elf_is_dwarf_3() {
        let t = table();
        let stats = *t.stats();
        assert!(stats.has_debug_info);
        assert_eq!(stats.dwarf_version, Some(3));
        // CU가 실제로 훑였는지. readelf 기준 136개다.
        assert_eq!(stats.cu_count, 136);
        assert!(stats.dwarf_vars > 0, "DWARF에서 얻은 전역 변수가 하나도 없다");
    }
}
