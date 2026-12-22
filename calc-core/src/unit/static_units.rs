use super::{
    base_unit::{BaseUnit, UnitName, b_unit_st},
    m_flag,
};
use crate::{
    types::Decimal,
    utils::{static_binary_search, static_sort_pairs},
};

type CustomHandler = fn(bool, &Decimal) -> Decimal;

#[derive(Debug, PartialEq)]
pub enum UnitType {
    CI,
    Imperial,
}

#[derive(Debug)]
pub struct StaticUnitInfo {
    pub tp: UnitType,
    pub base_unit: BaseUnit,
    pub factor: &'static str,
    pub modifiers_flags: u32,
    pub custom_handler: Option<CustomHandler>,
}

pub struct ModifierInfo(pub i8, pub u32);

macro_rules! unit {
    ( $tp:tt, $name:expr, $factor:expr, $modifiers:expr, $base_unit:expr ) => {
        (
            $name,
            StaticUnitInfo {
                tp: UnitType::$tp,
                factor: $factor,
                base_unit: $base_unit,
                modifiers_flags: $modifiers,
                custom_handler: None,
            },
        )
    };
    ( $tp:tt, $name:expr, $factor:expr, $modifiers:expr, $base_unit:expr, $handler:expr ) => {
        (
            $name,
            StaticUnitInfo {
                tp: UnitType::$tp,
                factor: $factor,
                base_unit: $base_unit,
                modifiers_flags: $modifiers,
                custom_handler: Some($handler),
            },
        )
    };
}

const T_FORCE: BaseUnit = BaseUnit::new(1, 1, -2, 0, 0);
const T_POWER: BaseUnit = BaseUnit::new(2, 1, -3, 0, 0);
const T_ENERGY: BaseUnit = BaseUnit::new(2, 1, -2, 0, 0);
const T_PRESSURE: BaseUnit = BaseUnit::new(-1, 1, -2, 0, 0);

const T_E_POTENTIAL: BaseUnit = BaseUnit::new(2, 1, -3, -1, 0);
const T_E_CAPACITANCE: BaseUnit = BaseUnit::new(-2, -1, 4, 2, 0);
const T_E_RESISTANCE: BaseUnit = BaseUnit::new(2, 1, -3, -2, 0);

#[rustfmt::skip]
pub static UNITS: &[(&str, StaticUnitInfo)] = &static_sort_pairs([
    // Base units
    unit!(CI, "m", "1", m_flag::ALL, b_unit_st![Meter, 1]),
    unit!(CI, "g", "0.001", m_flag::ALL, b_unit_st![Kilogram, 1]),
    unit!(CI, "s", "1", m_flag::ALL, b_unit_st![Second, 1]),
    unit!(CI, "K", "1", m_flag::ALL, b_unit_st![Kelvin, 1]),
    unit!(CI, "A", "1", m_flag::ALL, b_unit_st![Ampere, 1]),

    // length
    unit!(CI, "au", "149597870700", m_flag::NA, b_unit_st![Meter, 1]), // astronomical unit (see https://en.wikipedia.org/wiki/Astronomical_unit)

    // time
    unit!(CI, "min", "60", m_flag::NA, b_unit_st![Second, 1]), // minutes
    unit!(CI, "h", "3600", m_flag::NA, b_unit_st![Second, 1]), // hours
    unit!(CI, "d", "86400", m_flag::NA, b_unit_st![Second, 1]), // day

    // mass
    unit!(CI, "kg", "1", m_flag::NA, b_unit_st![Kilogram, 1]), // it is kilogram, just a kilogram

    // pressure
    unit!(CI, "Pa", "1", m_flag::COMMON, T_PRESSURE),
    unit!(CI, "bar", "100000", m_flag::NA, T_PRESSURE),

    // volume
    unit!(CI, "l", "0.001", m_flag::MILLI | m_flag::CENTI | m_flag::DECI, b_unit_st![Meter, 3]),

    // frequency
    unit!(CI, "Hz", "1", m_flag::COMMON, b_unit_st![Second, -1]),

    // energy
    unit!(CI, "J", "1", m_flag::COMMON, T_ENERGY),
    unit!(CI, "cal", "4.1868", m_flag::KILO | m_flag::NO_AUTO_CONVERSATION, T_ENERGY),

    // power
    unit!(CI, "W", "1", m_flag::COMMON, T_POWER),
    unit!(CI, "Wh", "3600", m_flag::COMMON, b_unit_st![Meter, 2, Kilogram, 1, Second, -2]), // Watt hours

    // force
    unit!(CI, "N", "1", m_flag::COMMON, T_FORCE),
    unit!(CI, "kgf", "9.80665", m_flag::NA, T_FORCE),

    // electric
    unit!(CI, "C", "1", m_flag::COMMON, b_unit_st![Ampere, 1, Second, 1]),
    unit!(CI, "V", "1", m_flag::COMMON, T_E_POTENTIAL),
    unit!(CI, "F", "1", m_flag::COMMON, T_E_CAPACITANCE),
    unit!(CI, "Om", "1", m_flag::COMMON, T_E_RESISTANCE),


    // other temperatures
    unit!(CI, "degC", "1", m_flag::NA, b_unit_st![Kelvin, 1],
        |apply, q| {
            if apply {Decimal::from_f64(q.to_f64().unwrap() + 273.15).unwrap()}
            else {Decimal::from_f64(q.to_f64().unwrap() - 273.15).unwrap()}
        }
    ),
    unit!(Imperial, "degF", "1", m_flag::NA, b_unit_st![Kelvin, 1],
        |apply, q| {
            if apply {Decimal::from_f64((q.to_f64().unwrap() + 459.67) * 5. / 9.).unwrap()}
            else {Decimal::from_f64(q.to_f64().unwrap() * 9. / 5. - 459.67).unwrap()}
        }
    ),

    // Length
    unit!(Imperial, "in", "0.0254", m_flag::NA, b_unit_st![Meter, 1]), // inch
    unit!(Imperial, "ft", "0.3048", m_flag::NA, b_unit_st![Meter, 1]), // foot
    unit!(Imperial, "yd", "0.9144", m_flag::NA, b_unit_st![Meter, 1]), // yard
    unit!(Imperial, "mi", "1609.344", m_flag::NA, b_unit_st![Meter, 1]), // mile

    // Mass
    unit!(Imperial, "oz", "0.028349523125", m_flag::NA, b_unit_st![Meter, 1]), // ounce
    unit!(Imperial, "lb", "0.45359237", m_flag::NA, b_unit_st![Meter, 1]), // pound
]);

pub static SYNONYMS: &[(&str, &str)] = &static_sort_pairs([
    // Base units
    ("meter", "m"),
    ("gram", "g"),
    ("second", "s"),
    ("sec", "s"),
    ("kelvin", "K"),
    ("ampere", "A"),
    // Imperial
    ("inch", "in"),
    ("foot", "ft"),
    ("yard", "yd"),
    ("mile", "mi"),
    ("ounce", "oz"),
    ("pound", "lb"),
]);

pub static MODIFIERS: &[(&str, ModifierInfo)] = &static_sort_pairs([
    ("Y", ModifierInfo(24, m_flag::YOTTA)),
    ("Z", ModifierInfo(21, m_flag::ZETTA)),
    ("E", ModifierInfo(18, m_flag::EXTA)),
    ("P", ModifierInfo(15, m_flag::PETA)),
    ("T", ModifierInfo(12, m_flag::TERA)),
    ("G", ModifierInfo(9, m_flag::GIGA)),
    ("M", ModifierInfo(6, m_flag::MEGA)),
    ("k", ModifierInfo(3, m_flag::KILO)),
    ("h", ModifierInfo(2, m_flag::HECTA)),
    ("da", ModifierInfo(1, m_flag::DECA)),
    ("d", ModifierInfo(-1, m_flag::DECI)),
    ("c", ModifierInfo(-2, m_flag::CENTI)),
    ("m", ModifierInfo(-3, m_flag::MILLI)),
    ("u", ModifierInfo(-6, m_flag::MICRO)),
    ("n", ModifierInfo(-9, m_flag::NANO)),
    ("p", ModifierInfo(-12, m_flag::PICO)),
    ("f", ModifierInfo(-15, m_flag::FEMTO)),
    ("a", ModifierInfo(-18, m_flag::ATTO)),
    ("z", ModifierInfo(-21, m_flag::ZEPTO)),
    ("y", ModifierInfo(-24, m_flag::YOCTO)),
    // Empty modifier for correct auto-conversation.
    // Flags are set to `ALL` in order to not been filtered.
    ("", ModifierInfo(0, m_flag::ALL)),
]);

pub fn find_unit(name: &str) -> Option<(&'static str, &'static StaticUnitInfo)> {
    let mut static_info = static_binary_search(UNITS, name);
    if static_info.is_none() {
        let (_, unit_name) = static_binary_search(SYNONYMS, name)?;
        static_info = static_binary_search(UNITS, unit_name);
    };
    static_info
}

pub fn find_modifier(name: &str) -> Option<(&'static str, &'static ModifierInfo)> {
    static_binary_search(MODIFIERS, name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_unit() {
        assert!(static_binary_search(UNITS, "m").is_some());
        assert!(static_binary_search(UNITS, "mm").is_none());
    }

    #[test]
    fn test_search_synonyms() {
        assert!(static_binary_search(SYNONYMS, "s").is_none());
        assert!(static_binary_search(SYNONYMS, "sec").is_some());
    }

    #[test]
    fn test_find_unit() {
        let unit = find_unit("second");
        assert!(unit.is_some());

        let (name, unit) = unit.unwrap();
        assert_eq!(name, "s");

        assert_eq!(unit.base_unit, BaseUnit::new(0, 0, 1, 0, 0));
    }
}
