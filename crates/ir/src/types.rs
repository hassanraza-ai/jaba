/// Bound recursive value layouts in the development compiler. Each lane
/// holds the possible leaf types for one exact array depth. Keeping lanes
/// distinct lets the solver infer a row from its matrix and vice versa.
pub const MAX_ARRAY_DEPTH: usize = 4;
const LANES: usize = MAX_ARRAY_DEPTH + 1;
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Ty([u128; LANES]);

impl Ty {
    pub const EMPTY: Self = Self([0; LANES]);

    const fn direct(bits: u128) -> Self {
        let mut t = Self::EMPTY;
        t.0[0] = bits;
        t
    }

    pub fn nominal(index: usize) -> Option<Self> {
        (index < 112).then(|| Self::direct(1u128 << (16 + index)))
    }

    pub const fn array(self) -> Self {
        let mut t = Self::EMPTY;
        let mut i = 0;
        while i < MAX_ARRAY_DEPTH {
            t.0[i + 1] = self.0[i] & LEAF.0[0];
            i += 1;
        }
        t
    }

    pub const fn element(self) -> Self {
        let mut t = Self::EMPTY;
        let mut i = 0;
        while i < MAX_ARRAY_DEPTH {
            t.0[i] = self.0[i + 1];
            i += 1;
        }
        t
    }

    pub fn leaves(self) -> Self {
        Self::direct(self.0.into_iter().fold(0, |a, b| a | b))
    }

    pub fn is_concrete(self) -> bool {
        self.0.into_iter().map(u128::count_ones).sum::<u32>() == 1
    }

    const fn union(mut self, rhs: Self) -> Self {
        let mut i = 0;
        while i < LANES {
            self.0[i] |= rhs.0[i];
            i += 1;
        }
        self
    }
}
impl std::ops::BitAnd for Ty {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] & rhs.0[i]))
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
        Self(self.0.map(|bits| !bits))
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
const LEAF: Ty = SCALAR.union(NOMINAL).union(DICT);
pub const ELEMENT: Ty = {
    let mut elements = Ty([LEAF.0[0]; LANES]);
    elements.0[MAX_ARRAY_DEPTH] = 0;
    elements
};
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
