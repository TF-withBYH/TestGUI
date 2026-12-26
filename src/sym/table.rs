//! 이름 → 주소 조회. A2L에 적힌 이름 하나를 받아 주소·크기·타입으로 바꾼다.

use std::collections::HashMap;
use std::fmt;

use crate::sym::types::{TypeDef, TypeId, TypeStore};

/// 경로를 따라 들어갈 수 있는 최대 깊이. 순환하는 타입(`struct node { struct node *next; }`)에
/// 대한 방어이자, 사람이 손으로 쓸 수 있는 이름의 현실적인 상한이다.
pub const MAX_DEPTH: usize = 16;

/// 이 심볼을 어디서 얻었는가.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymSource {
    /// `.debug_info`. 타입이 딸려 오므로 멤버로 들어갈 수 있다.
    Dwarf,
    /// `.symtab`. 이름과 주소뿐이라 `.`으로 더 들어갈 수 없다.
    SymTab,
}

impl fmt::Display for SymSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dwarf => write!(f, "DWARF"),
            Self::SymTab => write!(f, "심볼 테이블"),
        }
    }
}

/// 최상위(전역 변수) 항목.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    pub address: u64,
    pub size: u64,
    /// `.symtab`에서만 온 심볼은 타입이 없다 — 그래서 `.`으로 들어가려 하면
    /// [`ResolveError::NoTypeInfo`]가 난다.
    pub ty: Option<TypeId>,
    pub source: SymSource,
}

/// 조회에 성공한 결과.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSymbol {
    pub address: u64,
    pub size: u64,
    pub type_name: String,
    pub source: SymSource,
    /// 실제로 적용된 `[n]` 단계 수. 0이면 배열 원소가 아니다.
    ///
    /// 문자열에 `[`가 있는지로 판정하지 않는 이유는 A2L 식별자에도 `[`가 들어갈 수 있어서다
    /// (`a2lfile`의 `is_identchar`). "우리가 첨자를 **적용했다**"는 사실만이 근거다.
    pub index_depth: usize,
}

/// 조회에 실패한 **이유**.
///
/// ⚠️ "못 찾음" 한 마디로 뭉치지 않는다. 이름을 잘못 썼는지, ELF가 옛날 것인지, 애초에 디버그
/// 정보가 없는지는 전부 다른 문제이고 사람이 할 일도 다르다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    /// 빈 이름.
    Empty,
    /// 최상위 이름 자체가 없다.
    UnknownRoot(String),
    /// 그 자리에는 그런 멤버가 없다.
    NoMember { at: String, name: String },
    /// 첨자를 붙였는데 배열이 아니다.
    NotAnArray { at: String },
    /// 첨자가 배열 크기를 넘는다.
    IndexOutOfRange { at: String, index: u64, count: u64 },
    /// `.symtab`에만 있는 심볼이라 멤버로 들어갈 수 없다.
    NoTypeInfo(String),
    /// [`MAX_DEPTH`]를 넘었다.
    TooDeep,
    /// 첨자를 숫자로 읽지 못했다.
    BadIndex(String),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "이름이 비어 있습니다"),
            Self::UnknownRoot(name) => write!(f, "ELF에 없는 심볼입니다: {name}"),
            Self::NoMember { at, name } => write!(f, "{at}에는 {name} 멤버가 없습니다"),
            Self::NotAnArray { at } => write!(f, "{at}은(는) 배열이 아닙니다"),
            Self::IndexOutOfRange { at, index, count } => {
                write!(f, "{at}[{index}]는 범위를 넘습니다 (원소 {count}개)")
            }
            Self::NoTypeInfo(name) => {
                write!(
                    f,
                    "{name}은(는) 심볼 테이블에만 있어 멤버 주소를 알 수 없습니다 (DWARF 없음)"
                )
            }
            Self::TooDeep => write!(f, "이름이 너무 깊습니다 (최대 {MAX_DEPTH}단계)"),
            Self::BadIndex(text) => write!(f, "배열 첨자를 읽지 못했습니다: [{text}]"),
        }
    }
}

/// 이 ELF에서 무엇을 얼마나 얻었는지. 화면 요약 줄이 그대로 보여 준다.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SymStats {
    /// DWARF에서 얻은 전역 변수 수.
    pub dwarf_vars: usize,
    /// DWARF에는 없고 `.symtab`에만 있어서 채운 심볼 수.
    pub symtab_only: usize,
    /// 훑은 컴파일 단위(CU) 수.
    pub cu_count: usize,
    /// DWARF 버전 (여러 개면 처음 만난 것).
    pub dwarf_version: Option<u16>,
    /// 디버그 정보가 있었는가. `false`면 구조체 멤버를 풀 수 없다.
    pub has_debug_info: bool,
}

/// 이름으로 주소를 찾는 표.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SymbolTable {
    roots: HashMap<String, Root>,
    types: TypeStore,
    stats: SymStats,
}

/// 이름 한 조각.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    Member(String),
    Index(u64),
}

impl SymbolTable {
    pub(crate) fn new(roots: HashMap<String, Root>, types: TypeStore, stats: SymStats) -> Self {
        Self { roots, types, stats }
    }

    pub fn len(&self) -> usize {
        self.roots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    pub fn stats(&self) -> &SymStats {
        &self.stats
    }

    pub fn types(&self) -> &TypeStore {
        &self.types
    }

    /// 최상위 심볼 이름들. 화면의 심볼 찾기가 쓴다.
    pub fn root_names(&self) -> impl Iterator<Item = &str> {
        self.roots.keys().map(String::as_str)
    }

    pub fn root(&self, name: &str) -> Option<&Root> {
        self.roots.get(name)
    }

    /// `a.b[2].c` 꼴의 이름을 주소로 바꾼다.
    ///
    /// 먼저 **경로 전체를 하나의 심볼 이름으로** 찾아본다 — 툴체인에 따라 심볼 이름 자체에
    /// 점이 들어가는 경우가 있어서, 그것을 멤버 접근으로 잘못 읽으면 있는 심볼을 놓친다.
    pub fn resolve(&self, path: &str) -> Result<ResolvedSymbol, ResolveError> {
        let path = path.trim();
        if path.is_empty() {
            return Err(ResolveError::Empty);
        }

        // 1) 이름 전체가 곧 심볼인 경우.
        if let Some(root) = self.roots.get(path) {
            return Ok(self.resolved(root, root.address, root.ty, 0));
        }

        // 2) 첫 조각을 최상위 심볼로 보고 나머지를 따라 내려간다.
        let steps = parse_path(path)?;
        let mut iter = steps.into_iter();
        let Some(Step::Member(root_name)) = iter.next() else {
            return Err(ResolveError::Empty);
        };
        let root = self
            .roots
            .get(&root_name)
            .ok_or_else(|| ResolveError::UnknownRoot(root_name.clone()))?;

        let mut address = root.address;
        let mut current = root.ty;
        let mut at = root_name;
        let mut index_depth = 0usize;

        for (depth, step) in iter.enumerate() {
            if depth >= MAX_DEPTH {
                return Err(ResolveError::TooDeep);
            }
            // 타입이 없으면 더 들어갈 수 없다. 0으로 때우지 않는다.
            let Some(ty) = current.and_then(|id| self.types.get(id)) else {
                return Err(ResolveError::NoTypeInfo(at));
            };
            match step {
                Step::Member(name) => {
                    let TypeDef::Struct { members, .. } = ty else {
                        return Err(ResolveError::NoMember { at, name });
                    };
                    let Some(member) = members.iter().find(|m| m.name == name) else {
                        return Err(ResolveError::NoMember { at, name });
                    };
                    address = address.wrapping_add(member.offset);
                    current = Some(member.ty);
                    at = format!("{at}.{name}");
                }
                Step::Index(index) => {
                    let TypeDef::Array { elem, elem_size, count } = ty else {
                        return Err(ResolveError::NotAnArray { at });
                    };
                    // 크기를 모르는 배열(`int x[]`)은 검사할 근거가 없어 통과시킨다 —
                    // 여기서 막으면 정상적인 A2L 항목이 이유 없이 "못 찾음"이 된다.
                    if let Some(count) = count
                        && index >= *count
                    {
                        return Err(ResolveError::IndexOutOfRange {
                            at,
                            index,
                            count: *count,
                        });
                    }
                    address = address.wrapping_add(index.wrapping_mul(*elem_size));
                    current = Some(*elem);
                    at = format!("{at}[{index}]");
                    index_depth += 1;
                }
            }
        }

        Ok(self.resolved(root, address, current, index_depth))
    }

    fn resolved(&self, root: &Root, address: u64, ty: Option<TypeId>, index_depth: usize) -> ResolvedSymbol {
        let (size, type_name) = match ty.and_then(|id| self.types.get(id)) {
            Some(def) => (def.size(&self.types), def.display_name(&self.types)),
            // 타입을 모르면 크기는 최상위 심볼의 것뿐이다. 지어내지 않고 그대로 쓴다.
            None => (root.size, String::new()),
        };
        ResolvedSymbol {
            address,
            size,
            type_name,
            source: root.source,
            index_depth,
        }
    }
}

/// `a.b[2].c` → `[Member(a), Member(b), Index(2), Member(c)]`.
///
/// 지원하는 것은 `.`(멤버)과 `[n]`(배열 원소) 둘뿐이다. `->`나 포인터 역참조는 없다 —
/// 가리키는 주소가 런타임 값이라 정적으로 풀 수 없기 때문이다.
fn parse_path(path: &str) -> Result<Vec<Step>, ResolveError> {
    let mut steps = Vec::new();
    let mut name = String::new();

    let mut chars = path.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '.' => {
                if !name.is_empty() {
                    steps.push(Step::Member(std::mem::take(&mut name)));
                }
            }
            '[' => {
                if !name.is_empty() {
                    steps.push(Step::Member(std::mem::take(&mut name)));
                }
                let mut digits = String::new();
                let mut closed = false;
                for ch in chars.by_ref() {
                    if ch == ']' {
                        closed = true;
                        break;
                    }
                    digits.push(ch);
                }
                let text = digits.trim().to_owned();
                if !closed || text.is_empty() {
                    return Err(ResolveError::BadIndex(digits));
                }
                let index = text.parse::<u64>().map_err(|_| ResolveError::BadIndex(digits))?;
                steps.push(Step::Index(index));
            }
            _ => name.push(ch),
        }
    }
    if !name.is_empty() {
        steps.push(Step::Member(name));
    }
    if steps.is_empty() {
        return Err(ResolveError::Empty);
    }
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sym::types::Member;

    /// `struct { u32 a; u16 b; u8 c; }` 하나와 `u8 buf[4]` 하나를 가진 작은 표.
    fn table() -> SymbolTable {
        let mut types = TypeStore::default();
        let u32_id = types.push(TypeDef::Leaf {
            name: "unsigned int".to_owned(),
            size: 4,
        });
        let u16_id = types.push(TypeDef::Leaf {
            name: "unsigned short".to_owned(),
            size: 2,
        });
        let u8_id = types.push(TypeDef::Leaf {
            name: "unsigned char".to_owned(),
            size: 1,
        });
        let st = types.push(TypeDef::Struct {
            name: "T_TestType".to_owned(),
            size: 8,
            members: vec![
                Member {
                    name: "a".to_owned(),
                    offset: 0,
                    ty: u32_id,
                },
                Member {
                    name: "b".to_owned(),
                    offset: 4,
                    ty: u16_id,
                },
                Member {
                    name: "c".to_owned(),
                    offset: 6,
                    ty: u8_id,
                },
            ],
        });
        let arr = types.push(TypeDef::Array {
            elem: u8_id,
            elem_size: 1,
            count: Some(4),
        });

        let mut roots = HashMap::new();
        roots.insert(
            "teststruct".to_owned(),
            Root {
                address: 0x7000_009C,
                size: 8,
                ty: Some(st),
                source: SymSource::Dwarf,
            },
        );
        roots.insert(
            "buf".to_owned(),
            Root {
                address: 0x7000_0100,
                size: 4,
                ty: Some(arr),
                source: SymSource::Dwarf,
            },
        );
        roots.insert(
            "_plain".to_owned(),
            Root {
                address: 0x7000_0200,
                size: 4,
                ty: None,
                source: SymSource::SymTab,
            },
        );
        SymbolTable::new(roots, types, SymStats::default())
    }

    #[test]
    fn a_member_offset_is_added_to_the_struct_address() {
        let t = table();
        assert_eq!(t.resolve("teststruct").unwrap().address, 0x7000_009C);
        assert_eq!(t.resolve("teststruct.a").unwrap().address, 0x7000_009C);
        assert_eq!(t.resolve("teststruct.b").unwrap().address, 0x7000_00A0);
        assert_eq!(t.resolve("teststruct.c").unwrap().address, 0x7000_00A2);
    }

    #[test]
    fn an_unknown_name_never_resolves_to_zero() {
        let t = table();
        // 주소 0을 돌려주는 대신 이유가 나온다 — 0으로 갱신한 A2L은 틀렸다는 사실이
        // 어디에도 안 남는다.
        assert_eq!(t.resolve("nope"), Err(ResolveError::UnknownRoot("nope".to_owned())));
        assert!(matches!(t.resolve("teststruct.zz"), Err(ResolveError::NoMember { .. })));
    }

    #[test]
    fn an_array_index_is_computed_not_flattened() {
        let t = table();
        assert_eq!(t.resolve("buf[0]").unwrap().address, 0x7000_0100);
        assert_eq!(t.resolve("buf[3]").unwrap().address, 0x7000_0103);
        // "첨자를 실제로 적용했다"는 사실이 결과에 남는다 — A2L 화면의 배열 배지가 이것을 쓴다.
        // 문자열 `[`를 세는 방식이면 이름에 대괄호가 든 심볼을 잘못 읽는다.
        assert_eq!(t.resolve("buf[3]").unwrap().index_depth, 1);
        assert_eq!(t.resolve("buf").unwrap().index_depth, 0);
        assert_eq!(t.resolve("teststruct.b").unwrap().index_depth, 0);
        assert_eq!(
            t.resolve("buf[4]"),
            Err(ResolveError::IndexOutOfRange {
                at: "buf".to_owned(),
                index: 4,
                count: 4
            })
        );
        assert!(matches!(
            t.resolve("teststruct[0]"),
            Err(ResolveError::NotAnArray { .. })
        ));
    }

    #[test]
    fn a_symtab_only_symbol_cannot_be_entered_with_a_dot() {
        let t = table();
        // 이름 자체는 찾힌다.
        assert_eq!(t.resolve("_plain").unwrap().address, 0x7000_0200);
        assert_eq!(t.resolve("_plain").unwrap().source, SymSource::SymTab);
        // 멤버로 들어가려 하면 "타입 정보가 없다"고 명확히 말한다.
        assert_eq!(
            t.resolve("_plain.x"),
            Err(ResolveError::NoTypeInfo("_plain".to_owned()))
        );
    }

    #[test]
    fn a_name_that_is_itself_a_symbol_is_not_split_on_dots() {
        let mut types = TypeStore::default();
        let leaf = types.push(TypeDef::Leaf {
            name: "int".to_owned(),
            size: 4,
        });
        let mut roots = HashMap::new();
        // 심볼 이름 자체에 점이 든 경우. 멤버 접근으로 읽으면 있는 심볼을 놓친다.
        roots.insert(
            "mod.var".to_owned(),
            Root {
                address: 0x1234,
                size: 4,
                ty: Some(leaf),
                source: SymSource::SymTab,
            },
        );
        let t = SymbolTable::new(roots, types, SymStats::default());
        assert_eq!(t.resolve("mod.var").unwrap().address, 0x1234);
    }

    #[test]
    fn a_malformed_index_is_reported_rather_than_ignored() {
        let t = table();
        assert!(matches!(t.resolve("buf[x]"), Err(ResolveError::BadIndex(_))));
        assert!(matches!(t.resolve("buf[2"), Err(ResolveError::BadIndex(_))));
        assert_eq!(t.resolve("  "), Err(ResolveError::Empty));
    }
}
