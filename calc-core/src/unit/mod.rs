mod base_unit;
mod static_units;

use std::cell::OnceCell;
use std::collections::HashMap;
use std::rc::Rc;

use log::{Level, log_enabled, trace};

use crate::{
    features,
    quantity::Quantity,
    types::{Decimal, LazyDecimal, Str, dyn_fmt},
    utils::{self, PipelineBuilder},
};

pub use base_unit::BaseUnit;
use static_units::{MODIFIERS, StaticUnitInfo, UNITS, UnitType, find_modifier, find_unit};

type UnitHandler = fn(bool, &Decimal) -> Decimal;

#[derive(Debug, Clone)]
pub struct UnitInfo {
    name: Str,
    factor: LazyDecimal,
    base_unit: BaseUnit,
    // Available modifiers bitfield, no auto-conversation if equals 0
    modifiers_flags: u32,

    unit_handler: Option<UnitHandler>,
}

impl UnitInfo {
    #[cfg(test)]
    pub fn new(name: Str, factor: &'static str, base_unit: BaseUnit) -> Self {
        Self {
            name: name,
            factor: LazyDecimal::new(factor),
            base_unit,
            modifiers_flags: 0,
            unit_handler: None,
        }
    }

    pub fn from_static_info(name: &'static str, static_info: &StaticUnitInfo) -> Self {
        Self {
            name: name.into(),
            factor: LazyDecimal::new(static_info.factor),
            base_unit: static_info.base_unit,
            modifiers_flags: static_info.modifiers_flags,

            unit_handler: static_info.custom_handler,
        }
    }

    pub fn clone_with_modifier(&self, prefix: &str, power: i8) -> Self {
        let factor = self.factor.as_decimal_ref();
        let name = dyn_fmt!("{}{}", prefix, self.name);
        Self {
            name: name.into(),
            factor: (factor * Decimal::from_i64(10).powi(power as i64)).into(),
            base_unit: self.base_unit,
            modifiers_flags: 0,
            unit_handler: None,
        }
    }

    #[cfg(test)]
    pub fn set_modifiers(&mut self, modifiers: u32) -> &mut Self {
        self.modifiers_flags = modifiers;
        self
    }

    pub fn name(&self) -> Str {
        self.name.clone()
    }

    pub fn get_modifiers(&self) -> u32 {
        self.modifiers_flags
    }

    pub fn to_quantity(&self) -> Quantity {
        Quantity::new(self.factor.clone().into(), self.base_unit)
    }

    pub fn apply_to_quantity(&self, q: &Quantity) -> Quantity {
        // TODO: return Result
        let new_val = match self.unit_handler {
            Some(h) => (h)(true, q.get_decimal()),
            None => q.get_decimal() * self.factor.as_decimal_ref(),
        };
        let new_unit = q.get_base_unit().multiply(&self.base_unit);

        Quantity::new(new_val, new_unit)
    }

    pub fn un_apply_from_quantity(&self, q: &Quantity) -> Quantity {
        // TODO: return Result
        let new_val = match self.unit_handler {
            Some(h) => (h)(false, q.get_decimal()),
            None => q.get_decimal() / self.factor.as_decimal_ref(),
        };
        let new_unit = q.get_base_unit().divide(&self.base_unit);

        Quantity::new(new_val, new_unit)
    }
}

mod m_flag {
    // Not Applicable
    pub const NA: u32 = 0;

    pub const YOTTA: u32 = 1 << 9;
    pub const ZETTA: u32 = 1 << 8;
    pub const EXTA: u32 = 1 << 7;
    pub const PETA: u32 = 1 << 6;
    pub const TERA: u32 = 1 << 5;
    pub const GIGA: u32 = 1 << 4;
    pub const MEGA: u32 = 1 << 3;
    pub const KILO: u32 = 1 << 2;
    pub const HECTA: u32 = 1 << 1;
    pub const DECA: u32 = 1 << 0;

    pub const DECI: u32 = 1 << 10;
    pub const CENTI: u32 = 1 << 11;
    pub const MILLI: u32 = 1 << 12;
    pub const MICRO: u32 = 1 << 13;
    pub const NANO: u32 = 1 << 14;
    pub const PICO: u32 = 1 << 15;
    pub const FEMTO: u32 = 1 << 16;
    pub const ATTO: u32 = 1 << 17;
    pub const ZEPTO: u32 = 1 << 18;
    pub const YOCTO: u32 = 1 << 19;

    pub const COMMON: u32 = GIGA | MEGA | KILO | MILLI | MICRO;

    pub const ALL: u32 = (1 << 20) - 1;

    pub const NO_AUTO_CONVERSATION: u32 = 1 << 31;
}

#[derive(Clone)]
pub struct UnitsCollection {
    flags: features::FeatureFlag,

    conversation_map_lazy: OnceCell<HashMap<BaseUnit, Vec<Rc<UnitInfo>>>>,
    // TODO: add units cache??
}

impl UnitsCollection {
    pub fn new() -> Self {
        Self {
            conversation_map_lazy: OnceCell::new(),
            flags: features::NONE,
        }
    }

    pub fn init(flags: features::FeatureFlag) -> Self {
        let mut c = UnitsCollection::new();
        c.flags = flags;

        c
    }

    fn make_conversation_map(&self) -> HashMap<BaseUnit, Vec<Rc<UnitInfo>>> {
        let mut map: HashMap<BaseUnit, Vec<Rc<UnitInfo>>> = HashMap::new();

        for (name, static_info) in UNITS {
            if static_info.tp != UnitType::CI {
                continue;
            }

            if (static_info.modifiers_flags != 0)
                || (static_info.modifiers_flags & m_flag::NO_AUTO_CONVERSATION == 0)
            {
                let unit_info = Rc::new(UnitInfo::from_static_info(name, static_info));
                match map.get_mut(&unit_info.base_unit) {
                    Some(v) => {
                        v.push(unit_info.clone());
                    }
                    None => {
                        map.insert(unit_info.base_unit, vec![unit_info.clone()]);
                    }
                }
            }
        }

        map
    }

    fn find_unit(&self, name: &str) -> Option<(&'static str, &StaticUnitInfo)> {
        let (name, static_info) = find_unit(name)?;

        match static_info.tp {
            UnitType::CI => Some((name, static_info)),
            UnitType::Imperial => {
                if self.flags.has(features::IMPERIAL_UNITS) {
                    Some((name, static_info))
                } else {
                    None
                }
            }
        }
    }

    pub fn get_unit_info_by_name(&self, name: &str) -> Option<Rc<UnitInfo>> {
        if let Some((name, static_info)) = self.find_unit(name) {
            return Some(Rc::new(UnitInfo::from_static_info(name, static_info)));
        };

        if name.len() < 2 {
            return None;
        }

        let unit_name = utils::get_str_subslice(name, 1..usize::MAX)?;

        let (unit_name, static_info) = self.find_unit(unit_name)?;
        let unit = Rc::new(UnitInfo::from_static_info(unit_name, static_info));

        if unit.get_modifiers() == 0 {
            return None;
        }

        // Try to create unit using modifier
        let modifier_prefix = utils::get_str_subslice(name, 0..1)?;

        // TODO: add case for deca unit modifier (2 chars)
        let modifier_info = find_modifier(modifier_prefix)?.1;

        Some(Rc::new(
            unit.clone_with_modifier(modifier_prefix, modifier_info.0),
        ))
    }

    pub fn guess_unit(&self, q: Quantity) -> Option<(Quantity, String)> {
        let map = self
            .conversation_map_lazy
            .get_or_init(|| self.make_conversation_map());

        let units = map.get(q.get_base_unit())?;
        trace!("guess_unit: units are {:?}", units);

        // TODO: try check them all, not just first?
        let unit = units.first()?;

        let options_iter = MODIFIERS
            .iter()
            .filter_map(|(prefix, m_info)| {
                if (unit.modifiers_flags & m_info.1) == 0 {
                    // modifier is not applicable for unit during auto-conversion
                    return None;
                };
                Some((
                    prefix,
                    (q.get_decimal() / unit.factor.as_decimal_ref())
                        / (Decimal::from_i64(10).powi(m_info.0 as i64)),
                ))
            })
            .filter_map(|(prefix, value)| {
                if value.is_zero() {
                    return None;
                }
                let weight = if value < Decimal::one() {
                    Decimal::one() / value.clone() * 10 // 10 - factor, so 60mA has more weight compare to  0.06A
                } else {
                    value.clone()
                };
                Some((prefix, value, weight.abs().to_f64()?))
            });

        let mut options_iter = PipelineBuilder::new(options_iter);
        if log_enabled!(Level::Trace) {
            options_iter = options_iter.with_filter_map(|(name, value, weight)| {
                trace!(
                    "options_iter: name={} value={} weight:{}",
                    name,
                    value.to_f64()?,
                    weight
                );
                Some((name, value, weight))
            });
        }

        let (prefix, value, _) = options_iter.iter().min_by(|a, b| a.2.total_cmp(&b.2))?;

        Some((
            Quantity::new(value.clone(), *q.get_base_unit()),
            format!("{}{}", prefix, unit.name),
        ))
    }
}

impl std::fmt::Debug for UnitsCollection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UnitsCollection").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::base_unit::b_unit_st;
    use crate::unit::base_unit::UnitName;

    use super::*;

    fn init_logger(level: log::LevelFilter) {
        let _ = env_logger::builder()
            .is_test(true)
            .filter_level(level)
            .try_init();
    }

    #[test]
    fn test_base_unit_modifications_1() {
        let mut b = BaseUnit::empty();
        b[UnitName::Second] = 2;
        b[UnitName::Second] *= 2;
        assert_eq!(b[UnitName::Second], 4);
        assert_eq!(b[UnitName::Meter], 0);
    }

    #[test]
    fn test_print_base_uint() {
        let u = BaseUnit::new(-2, -1, 4, 2, 0);
        assert_eq!(u.to_string(), "[s^4 * A^2 / (m^2 * kg)]");

        let mut u = BaseUnit::empty();
        u[UnitName::Meter] = 2;
        assert_eq!(u.to_string(), "[m^2]");

        let u = *BaseUnit::empty().set(UnitName::Meter, -2);
        assert_eq!(u.to_string(), "[1 / m^2]");
    }

    #[test]
    fn test_unit_collection() {
        let uc = UnitsCollection::new();
        match uc.get_unit_info_by_name("m") {
            Some(ui) => {
                assert_eq!(ui.name, "m".into());
                assert_eq!(*ui.factor, Decimal::one());
            }
            None => panic!("unit is not found"),
        };
    }

    fn check_unit_ques(c: &UnitsCollection, n: &str, bu: &BaseUnit, expected: &str) {
        let r = c
            .guess_unit(Quantity::new(Decimal::from_str(n).unwrap(), *bu))
            .unwrap();
        let s = r.0.get_decimal().to_string(Some(10));
        let s = format!("{} {}", s.unwrap(), r.1);
        assert_eq!(s, expected);
    }

    #[test]
    fn test_ques_unit() {
        init_logger(log::LevelFilter::Warn);

        let c = UnitsCollection::init(features::ALL);

        check_unit_ques(
            &c,
            "0.01",
            BaseUnit::empty().set(UnitName::Meter, 1),
            "1 cm",
        );
        check_unit_ques(
            &c,
            "0.001",
            BaseUnit::empty().set(UnitName::Meter, 1),
            "1 mm",
        );
        check_unit_ques(
            &c,
            "10_000",
            BaseUnit::empty().set(UnitName::Meter, 1),
            "10 km",
        );
    }

    #[test]
    fn test_apply_unit_info() {
        let liter = UnitInfo::new(
            "l".into(),
            "0.001",
            *BaseUnit::empty().set(UnitName::Meter, 3),
        );

        let q = Quantity::new(
            Decimal::from_i64(42),
            *BaseUnit::empty().set(UnitName::Meter, 3),
        );

        let q1 = liter.un_apply_from_quantity(&q);
        assert_eq!(q1.get_decimal().to_f64(), Some(42000.));
        assert_eq!(q1.get_base_unit().to_string(), "");

        let q2 = liter.apply_to_quantity(&q1);
        assert_eq!(q2.get_decimal().to_f64(), Some(42.));
        assert_eq!(q2.get_base_unit().to_string(), "[m^3]");
    }

    #[test]
    fn test_check_unit_name_is_static() {
        let u = Rc::new(
            UnitInfo::new("m".into(), "1", b_unit_st![Meter, 1])
                .set_modifiers(m_flag::NO_AUTO_CONVERSATION)
                .to_owned(),
        );

        let Str::Static(_) = u.name else {
            panic!("string should be static")
        };
    }
}
