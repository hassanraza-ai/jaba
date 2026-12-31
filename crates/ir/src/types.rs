/// A type constraint is a set of possible direct values and array elements.
/// Keep nominal identity in both sets. These bits never cross the runtime ABI.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Ty {
    direct: u128,
    elements: u128,
}

impl Ty {
    pub const EMPTY: Self = Self::direct(0);
    const fn direct(bits: u128) -> Self {
        Self {
            direct: bits,
            elements: 0,
        }
    }
    pub fn nominal(index: usize) -> Option<Self> {
        (index < 112).then(|| Self::direct(1u128 << (16 + index)))
    }
    pub const fn array(self) -> Self {
        Self {
            direct: 0,
            elements: self.direct & ELEMENT.direct,
        }
    }
    pub const fn element(self) -> Self {
        Self::direct(self.elements)
    }
    pub const fn is_concrete(self) -> bool {
        self.direct.count_ones() + self.elements.count_ones() == 1
    }
    const fn union(self, rhs: Self) -> Self {
        Self {
            direct: self.direct | rhs.direct,
            elements: self.elements | rhs.elements,
        }
    }
}
impl std::ops::BitAnd for Ty {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self {
            direct: self.direct & rhs.direct,
            elements: self.elements & rhs.elements,
        }
    }
}
impl std::ops::BitOr for Ty {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}
impl std::ops::BitAndAssign for Ty {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = *self & rhs
    }
}
impl std::ops::BitOrAssign for Ty {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = *self | rhs
    }
}
impl std::ops::Not for Ty {
    type Output = Self;
    fn not(self) -> Self {
        Self {
            direct: !self.direct,
            elements: !self.elements,
        }
    }
}

pub const INT: Ty = Ty::direct(1);
pub const BOOL: Ty = Ty::direct(2);
pub const CHAR: Ty = Ty::direct(4);
pub const TEXT: Ty = Ty::direct(8);
pub const DECIMAL: Ty = Ty::direct(16);
pub const NUMBER: Ty = INT.union(DECIMAL);
pub const SCALAR: Ty = Ty::direct(31);
pub const NOMINAL: Ty = Ty::direct(u128::MAX << 16);
pub const ELEMENT: Ty = SCALAR.union(NOMINAL);
pub const SCALAR_ARRAY: Ty = SCALAR.array();
pub const ARRAY: Ty = ELEMENT.array();
pub const UNIT: Ty = Ty::direct(1 << 10);
pub const DICT: Ty = Ty::direct(1 << 11);
pub const TASK: Ty = Ty::direct(1 << 12);
pub const CHANNEL: Ty = Ty::direct(1 << 13);
pub const LOCK: Ty = Ty::direct(1 << 14);
pub const GUARD: Ty = Ty::direct(1 << 15);
pub const OWNED: Ty = TEXT
    .union(ARRAY)
    .union(NOMINAL)
    .union(DICT)
    .union(TASK)
    .union(CHANNEL)
    .union(LOCK)
    .union(GUARD);
pub const VALUE: Ty = ELEMENT
    .union(ARRAY)
    .union(DICT)
    .union(TASK)
    .union(CHANNEL)
    .union(LOCK);
pub const ANY: Ty = VALUE.union(UNIT);
