#![allow(dead_code)]
use shared::Uuid;

pub struct VariantUuid(Uuid);

impl VariantUuid {
    pub fn new() -> Self {
        Self(Uuid::generate_v7())
    }
}
