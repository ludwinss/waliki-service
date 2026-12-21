#![allow(dead_code)]
use shared::money::Money;

use crate::product::domain::value_objects::{VariantLabel, VariantUuid};

pub struct Variant {
    id: VariantUuid,
    label: VariantLabel,
    suggested_price: Money,
    active: bool,
}
