#![allow(dead_code)]
use shared::money::Money;

use crate::product::domain::value_objects::{VariantLabel, VariantUuid};

pub struct Variant {
    id: VariantUuid,
    label: VariantLabel,
    suggested_price: Money,
    active: bool,
}

impl Variant {
    pub fn new(id: VariantUuid, label: VariantLabel, suggested_price: Money, active: bool) -> Self {
        Self {
            id,
            label,
            suggested_price,
            active,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn label(&self) -> &VariantLabel {
        &self.label
    }
}
