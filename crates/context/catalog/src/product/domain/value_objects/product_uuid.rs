#![allow(dead_code)]
use shared::Uuid;

pub struct ProductUuid(Uuid);

impl ProductUuid {
    pub fn new() -> Self {
        Self(Uuid::generate_v7())
    }
}
