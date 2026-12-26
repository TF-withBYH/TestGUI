//! 타입 트리. 조회할 때 따라 내려가려고 **소유만** 하고 미리 펼치지는 않는다.
//!
//! # 무엇을 보관하나 (일상어로)
//!
//! DWARF(디버그 정보)는 전역 변수의 **주소만** 주지 않는다 — 그 변수가 "어떤 모양의
//! 데이터인가", 즉 **타입**도 함께 알려 준다:
//!
//! ```text
//! struct T_TestType {
//!     unsigned int   a;   // 구조체 시작에서 +0, 4바이트
//!     unsigned short b;   // +4, 2바이트
//!     unsigned char  c;   // +6, 1바이트
//! };
//! T_TestType teststruct;  // 전역 변수 (주소는 .symtab·DWARF가 준다)
//! ```
//!
//! A2L에 `teststruct.b`라고 적혀 있으면 그 주소는 백 겹 밖 겹 — **타입을 먼저 풀어야
//! +4라는 오프셋을 알 수 있다.** 그래서 이 모듈은 (주소 표가 아니라) **타입의 모양
//! 자체를 item으로 저장해 두는 보관소**다. 조회는 [`crate::sym::table`]이 맡고, 여기는
//! 모양만 쑤셔 담는다.
//!
//! # 왜 "트리"인가
//!
//! 타입은 중첩된다: 구조체 안에 구조체가 들어 있고, 그 안에 배열이 들어 있고, 배열의
//! 요소도 타입이다.
//!
//! ```text
//! T_TestType            ← 나무의 뿌리
//!  ├─ a : unsigned int  ← 기본형 (더 몰려있는 잎)
//!  └─ inner : T_Inner   ← 다른 타입을 멤버로 가진다
//!       ├─ x : unsigned int
//!       └─ arr : int[4] ← 배열의 요소 타입도 가지
//! ```
//!
//! 타입 안에 타입이 들어 있으니 나무(트리) 모양이 되며, 이것은 구조가 아니라
//! **데이터의 성질**이다 — C의 선언이 그렇게 되어 있어서 내가 선택할 여지가 없다.
//!
//! # 왜 보관(소유)하나 — 그때 트리를 따라가는 쪽이 싸다
//!
//! 이름마다 `teststruct.a`/`teststruct.b`…를 미리 만들어 두고 해시에 올려 두는
//! "평탄화"는 편해 보이지만 두 가지로 죽는다:
//!
//! 1. `u8 buf[65536]` 하나가 항목 6만 개를 만든다 — 메모리·시간이 폭발한다.
//!    실제로 조회되는 것은 A2L에 적힌 이름뿐이라(수천 건이 느긋한 규모다), 대부분의
//!    접근인 지어낸 일이 된다.
//! 2. 자기 자신을 가리키는 타입(`struct node { struct node *next; }`)에서는
//!    평탄화 순회가 **아예 끝나지 않는다**.
//!
//! 그래서 저장은 **모양만** 엉성하게(`u8 buf[65536]`는 `Array` 정의 1개), 실제 주소
//! 계산은 그때 트리를 따라 내려가는 것([`crate::sym::table::SymbolTable::resolve`])이
//! 셋이다 — 실제로 필요해진 순간에만 비싼 따라가기를 하면, 존재하지 않는 항목 6만 개의
//! 저장·생성 비용을 통째로 아낰 수 있다.
//!
//! # 왜 참조가 아니라 인덱스(TypeId)로 가리키는가
//!
//! 멤버·배열 요소가 다른 타입을 가리킬 때 러스트의 `&TypeDef`는 소유권 검사에 막힌다
//! (보관소가 곧 소유자다). 게다가 `Vec`이 커지면 이전 요소의 주소가 몽땅 무효가 된다.
//! 그래서 "돌려받은 위치 번호만 추가"가 유일한 해법이고, **인덱스이므로 타입 그래프에
//! 순환이 있어도 끊기지 않는다** — 물리적으로 순환하는 그래프를 꽂아 둘 수 있다.
//! [`TypeId`]가 그 번호다.

/// [`TypeStore`] 안의 타입 하나를 가리키는 손잡이. 그냥 `defs`의 인덱스다.
///
/// 심볼 이름(`teststruct.b`)이 아니다 — 이름은 A2L 쪽에서 붙여 주는 것이고, 여기 서는
/// "몇 번째 타입인가"만 안다. C의 선언에 있는 타입은 실제로 그렇게 저장된 것이 아니라,
/// DWARF를 읽는 [`super::dwarf`]가 발견하는 순서대로 번호가 매겨진다.
pub type TypeId = usize;

/// 구조체/공용체의 멤버 하나.
///
/// `ty`가 **번호**(`TypeId`)라는 점이 나무가 될 이유다 — "내 안의 멤버의 타입은 3번"이라고
/// 적어 두면, 3번을 정의하기 전에도 멤버를 만들 수 있다(아래 [`TypeStore::reserve_slot`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    /// 구조체 시작으로부터의 바이트 오프셋.
    pub offset: u64,
    /// 멤버의 타입. **번호**다 — 타입 안에 타입이 들어 있는 것(트리)을 러스트 소유권
    /// 검사 없이 표현하는 유일한 방법이고, 순환 그래프(`node.next → node`)도
    /// 프로그램이 Pin으로 만들 필요 없이 그대로 표현할 수 있다.
    pub ty: TypeId,
}

/// 한 타입의 모양. 주소 계산에 필요한 것만 담는다 — 부호·인코딩·비트필드는 A2L이 자기
/// `DataType`으로 이미 갖고 있어서 여기서 다시 알 필요가 없다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeDef {
    /// 더 들어갈 곳이 없는 Leaf. 기본형·열거형·포인터가 여기 온다.
    ///
    /// ⚠️ **포인터를 따라가지 않는 것이 의도다.** 가리키는 곳은 런타임 값이라 정적으로는
    /// 알 수 없는데, 따라가면 그럴듯한 주소가 나와서 틀렸다는 사실이 드러나지 않는다.
    Leaf { name: String, size: u64 },
    /// 구조체와 공용체. 공용체는 멤버 오프셋이 전부 0인 구조체와 같아서 따로 두지 않는다.
    Struct {
        name: String,
        size: u64,
        members: Vec<Member>,
    },
    /// 배열. `count`가 `None`이면 크기를 모르는 배열(`int x[]`)이라 첨자 범위를 검사할 수 없다.
    ///
    /// ⚠️ 배열을 **요소 하나씩 풀어 두지 않는 이유**는 머리말의 평탄화 논의와 같다.
    /// `[3]` 접근은 `index × elem_size` 곱셈 **한 번**으로 끝나서, 6만 개 항목을 미리
    /// 만들 필요가 없다 — 그리고 그 6만 개 중 실제로 조회되는 것은 A2L에 적힌 몇 개뿐이다.
    Array {
        elem: TypeId,
        elem_size: u64,
        count: Option<u64>,
    },
}

impl TypeDef {
    /// 화면 표의 "타입" 열에 그대로 그릴 문자열을 만든다.
    ///
    /// 구조체·기본형은 자기 이름 그대로지만, **배열은 이름이 하나로 존재하지 않는다** —
    /// `u8 buf[4]`의 "타입"은 `u8[4]`인데, 그 중 `u8`(요소 타입)은 배열 정의가 아니라
    /// **다른 타입 번호**에 있다. 그래서 두 가지가 필요해 진다:
    ///
    /// 1. 인자로 **`&TypeStore`를 받는다** — 요소 타입을 또 찾아야 해서다.
    ///    `Array → 요소 → 요소의 요소…`로 내려가며 **바깥 차원부터** 모은 뒤 기본형에 붙인다:
    ///
    ///    ```text
    ///    Array{ elem: u8, count: 4 }      → "u8[4]"
    ///    Array{ elem: char[10], count: 5 } → "char[5][10]"   (C 선언 순서)
    ///    ```
    ///
    ///    ⚠️ **C 선언과 같은 순서(바깥 차원 먼저)로 쓴다.** 타입 트리는 안쪽 배열을 요소로
    ///    품으므로(`outer{ elem: inner }`) 요소 이름을 먼저 찍으면 `[10][5]`로 뒤집힌다.
    ///    이 문자열의 목적이 "소스 코드와 눈으로 대조"라서 뒤집히면 쓸모가 없다.
    ///
    /// 2. **`String`을 소유해 돌려준다** — 조립 결과가 곧 이 함수의 소유물이다.
    ///
    /// 모양 정보만 트리에 담았기(머리말)에 여기는 **자기 자리만 그리고 멈춘다**:
    /// `Struct`는 멤버를 따라가지 않는다 — 표의 한 줄은 `T_TestType` 하나고, 멤버 단위의
    /// 주소·타입은 `resolve`의 경로 따라가기(`table.rs`)가 맡는다. 여기서 멤버를
    /// 펼치기 시작하면 `u8 buf[65536]` 함정이 다시 나타난다(머리말 "왜 보관하나" 참고).
    ///
    /// # `"?"`가 나올 때
    ///
    /// 배열의 요소 타입이 [`TypeStore::reserve_slot`]과 [`TypeStore::fill`] 사이의
    /// **빈 자리**이거나, 트리에 아예 없는 번호를 가리킬 때. 그럴듯한 이름을 지어내지
    /// 않고 `?`를 남긴다 — 화면에 `?[3]`이 보여야 "배열의 요소 타입을 못 찾았다"고
    /// 바로 알린 바 있다. 숨기지 않는다.
    ///
    /// # 자기 이름만 그리는 것: 포인터
    ///
    /// `Leaf`가 포인터까지 커버하는 것도 같은 이유다 — 가리키는 대상은 런타임 값이라
    /// 정적으로 알 수 없고, 화면에 보일 수 있는 것은 `char *`**라는 표기 자체**다.
    /// `display_name`은 `Leaf` 잎에서 멈추므로 포인터를 따라가는 재귀 경로 자체가 없다.
    pub fn display_name(&self, store: &TypeStore) -> String {
        match self {
            Self::Leaf { name, .. } | Self::Struct { name, .. } => name.clone(),
            Self::Array { .. } => {
                let mut dimensions = String::new();
                let mut current = self;
                while let Self::Array { elem, count, .. } = current {
                    match count {
                        Some(n) => dimensions.push_str(&format!("[{n}]")),
                        // 크기 모르는 배열도 `?`가 아니라 `[]`로 그려야 실제 코드(`int x[]`)와
                        // 눈으로 대조된다.
                        None => dimensions.push_str("[]"),
                    }
                    let Some(next) = store.get(*elem) else {
                        return format!("?{dimensions}");
                    };
                    current = next;
                }
                format!("{}{dimensions}", current.display_name(store))
            }
        }
    }

    pub fn size(&self, store: &TypeStore) -> u64 {
        match self {
            Self::Leaf { size, .. } | Self::Struct { size, .. } => *size,
            Self::Array { elem_size, count, .. } => {
                let _ = store;
                elem_size.saturating_mul(count.unwrap_or(0))
            }
        }
    }
}

/// 타입들의 보관소. [`TypeId`]가 인덱스라 트리에 순환이 있어도 참조가 끊기지 않는다
/// (DWARF의 타입 그래프는 실제로 순환한다 — `struct node { struct node *next; }`).
///
/// "보관소"가 하는 일은 두 가지뿐이다:
/// 1. DWARF를 읽는 [`super::dwarf`]가 발견하는 대로 타입을 **저장**한다 — 발견 순서대로
///    번호가 매겨진다.
/// 2. 조회 시(`table.rs`의 `resolve`) 그 번호로 **찾아 준다** — `count: Option` 같은
///    "모양" 정보를 그대로 돌려주며, 실제 계산은 찾아 보는 쪽이 한다.
///
/// 여기서 새로운 타입 형태를 추가할 일이 생기면(`Leaf`/`Struct`/`Array` 외에) 그것이
/// **정적으로 풀 수 있는 모양**인지 다시 물어야 한다 — 포인터처럼 런타임 값에 의존하는
/// 모양은 애초에 이 트리에 담지 않는다(머리말 "왜 트리인가" 참고).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypeStore {
    defs: Vec<TypeDef>,
}

impl TypeStore {
    /// 자리를 먼저 잡고 나중에 채운다. 구조체 멤버가 자기 자신을 가리킬 수 있어서, DWARF를
    /// 읽는 쪽은 **정의를 다 읽기 전에** 이 id를 알아야 한다.
    ///
    /// ```text
    /// ① reserve_slot()  ─ "node"의 번호(예: 7)를 먼저 돌려 받는다
    /// ② 멤버의 ty에     ─ Member{ name: "next", ty: 7 }
    ///   그 7을 담은 정의를 만든다
    /// ③ fill(7, def)    ─ 정의가 완성되면 그 자리에 채운다
    /// ```
    ///
    /// 순환을 만드는 "가리키는 것"은 타입 안의 **번호**일 뿐이라, 주소나 포인터가 아니라
    /// `Vec`이 커져도 재배치는 안전하다(번호는 고정이다).
    pub fn reserve_slot(&mut self) -> TypeId {
        self.defs.push(TypeDef::Leaf {
            name: String::new(),
            size: 0,
        });
        self.defs.len() - 1
    }

    pub fn fill(&mut self, id: TypeId, def: TypeDef) {
        if let Some(slot) = self.defs.get_mut(id) {
            *slot = def;
        }
    }

    pub fn push(&mut self, def: TypeDef) -> TypeId {
        self.defs.push(def);
        self.defs.len() - 1
    }

    pub fn get(&self, id: TypeId) -> Option<&TypeDef> {
        self.defs.get(id)
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `unsigned char[5][10]` — 바깥 배열이 안쪽 배열을 요소로 품는 실제 트리 모양이다.
    fn two_dimensional() -> (TypeStore, TypeId) {
        let mut store = TypeStore::default();
        let u8_id = store.push(TypeDef::Leaf {
            name: "unsigned char".to_owned(),
            size: 1,
        });
        let inner = store.push(TypeDef::Array {
            elem: u8_id,
            elem_size: 1,
            count: Some(10),
        });
        let outer = store.push(TypeDef::Array {
            elem: inner,
            elem_size: 10,
            count: Some(5),
        });
        (store, outer)
    }

    /// ⚠️ 차원 순서를 뒤집으면(`[10][5]`) 소스 코드와 눈으로 대조할 수 없다.
    #[test]
    fn dimensions_are_written_in_c_declaration_order() {
        let (store, outer) = two_dimensional();
        let def = store.get(outer).unwrap();
        assert_eq!(def.display_name(&store), "unsigned char[5][10]");
        assert_eq!(def.size(&store), 50);
    }

    #[test]
    fn a_one_dimensional_array_is_unchanged() {
        let mut store = TypeStore::default();
        let u8_id = store.push(TypeDef::Leaf {
            name: "unsigned char".to_owned(),
            size: 1,
        });
        let id = store.push(TypeDef::Array {
            elem: u8_id,
            elem_size: 1,
            count: Some(4),
        });
        assert_eq!(store.get(id).unwrap().display_name(&store), "unsigned char[4]");
    }

    #[test]
    fn an_unknown_count_and_a_missing_element_type_are_not_hidden() {
        let mut store = TypeStore::default();
        let u8_id = store.push(TypeDef::Leaf {
            name: "unsigned char".to_owned(),
            size: 1,
        });
        let unknown = store.push(TypeDef::Array {
            elem: u8_id,
            elem_size: 1,
            count: None,
        });
        assert_eq!(store.get(unknown).unwrap().display_name(&store), "unsigned char[]");

        // 트리에 없는 번호를 가리키면 이름을 지어내지 않고 `?` + 차원만 남긴다.
        let dangling = store.push(TypeDef::Array {
            elem: 999,
            elem_size: 1,
            count: Some(3),
        });
        assert_eq!(store.get(dangling).unwrap().display_name(&store), "?[3]");
    }
}
