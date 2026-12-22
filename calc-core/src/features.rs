#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FeatureFlag(u32);

pub const NONE: FeatureFlag = FeatureFlag(0);

pub const IMPERIAL_UNITS: FeatureFlag = FeatureFlag(1 << 0);
pub const TRIGONOMETRIC_FUNCTIONS: FeatureFlag = FeatureFlag(1 << 1);
pub const BITWISE_OPS: FeatureFlag = FeatureFlag(1 << 2);
pub const PERCENTAGE: FeatureFlag = FeatureFlag(1 << 3);

pub const ALL: FeatureFlag = FeatureFlag(!0);

impl FeatureFlag {
    pub fn empty() -> Self {
        FeatureFlag(0)
    }

    pub fn bits(&self) -> u32 {
        self.0
    }

    pub fn has(&self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl std::ops::BitAnd for FeatureFlag {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl std::ops::BitOr for FeatureFlag {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::Not for FeatureFlag {
    type Output = Self;

    fn not(self) -> Self {
        Self(!self.0)
    }
}

impl From<FeatureFlag> for bool {
    fn from(flag: FeatureFlag) -> bool {
        flag.0 != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flags() {
        let f1 = FeatureFlag(0b001);
        let f2 = FeatureFlag(0b010);
        let f3 = FeatureFlag(0b100);

        let f = f1 | f2;

        let has: bool = (f & f2).into();
        assert!(has);
        assert!(Into::<bool>::into(f & f2));
        assert_eq!((f & f2).bits(), 0b10);

        let has: bool = (f & f3).into();
        assert!(!has);
        assert_eq!((f & f3).bits(), 0);

        assert_eq!((f & !f1).bits(), 0b10);
    }
}
