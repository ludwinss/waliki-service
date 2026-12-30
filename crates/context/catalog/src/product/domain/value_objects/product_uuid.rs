#![allow(dead_code)]
use shared::{Uuid, UuidError};

pub struct ProductUuid(Uuid);

impl ProductUuid {
    pub fn new() -> Self {
        Self(Uuid::generate_v7())
    }

    pub fn from(value: &str) -> Result<Self, UuidError> {
        Uuid::from(value).map(Self)
    }
}
