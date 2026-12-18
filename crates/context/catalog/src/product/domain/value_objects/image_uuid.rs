#![allow(dead_code)]
use shared::{Uuid, UuidError};

pub struct ImageUuid {
    value: Uuid,
}

impl ImageUuid {
    pub fn new(value: &str) -> Result<Self, UuidError> {
        Ok(Self {
            value: Uuid::from(value)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_uuid_is_valid() {
        let result = ImageUuid::new("01a0688f-6fd1-74e7-a842-b880ff8cca39");

        assert!(result.is_ok());
    }

    #[test]
    fn image_uuid_is_not_valid() {
        let result = ImageUuid::new("7fc275ab-5a08-4582-a4d2-4836743");

        assert!(result.is_err());
    }

    #[test]
    fn image_uuid_is_not_v7() {
        let result = ImageUuid::new("7fc275ab-5a08-4582-a4d2-4ccaaf836743");

        assert!(result.is_err());
    }
}
