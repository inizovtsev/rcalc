use crate::{
    quantity::Quantity,
    types::{Decimal, Str},
    unit::BaseUnit,
    utils::static_binary_search,
};

mod static_data {
    use crate::utils::static_sort_pairs;

    const PI_NUM: &str =
        "3.1415926535897932384626433832795028841971693993751058209749445923078164062862089";
    const E_NUM: &str = "2.71828182845904523536028747135266249775724709369995";
    // degrees, equals pi/180
    const DEG_NUM: &str = "0.017453292519943295769236907684886127134428718885417";

    #[rustfmt::skip]
    pub static CONSTANTS: &[(&str, &str)] = &static_sort_pairs([
        ("pi", PI_NUM),
        ("e", E_NUM),
        ("deg", DEG_NUM)
    ]);
}

#[derive(Debug, Clone)]
pub struct Constant {
    name: Str,
    q: Quantity,
}

impl Constant {
    fn from_str(name: Str, s: &str) -> Constant {
        Constant {
            name,
            q: Quantity::new(Decimal::from_str(s).unwrap(), BaseUnit::empty()),
        }
    }

    pub fn name(&self) -> Str {
        self.name.clone()
    }

    pub fn get_quantity(&self) -> Quantity {
        self.q.clone()
    }
}

pub struct ConstantsCollection {}

impl ConstantsCollection {
    pub fn new() -> ConstantsCollection {
        ConstantsCollection {}
    }

    pub fn get_constant(&self, name: &str) -> Option<Constant> {
        let (name, val) = static_binary_search(static_data::CONSTANTS, name)?;

        Some(Constant::from_str(name.into(), val))
    }
}

impl std::fmt::Debug for ConstantsCollection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConstantsCollection")
            .finish_non_exhaustive()
    }
}
