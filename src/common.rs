use std::path::PathBuf;

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use serde::Deserialize;

// implements serde serialization and deserialization for a type that implements Display + FromStr
#[macro_export]
macro_rules! impl_serde_as_str {
    ($t:ty) => {
        impl ::serde::Serialize for $t {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                serializer.serialize_str(&self.to_string())
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $t {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: ::serde::Deserializer<'de>,
            {
                let s = String::deserialize(deserializer)?;
                <$t>::from_str(s.as_str()).map_err(|_| {
                    ::serde::de::Error::custom(format!(
                        "Invalid {} string: {}",
                        stringify!($t),
                        s
                    ))
                })
            }
        }
    };
}

/// Returns all weekdays (Mon-Fri) between start and end dates (inclusive)
pub fn weekdays(start: NaiveDate, end: NaiveDate) -> Vec<NaiveDate> {
    let mut dates = Vec::new();
    let mut current = start;
    while current <= end {
        match current.weekday() {
            Weekday::Sat | Weekday::Sun => {}
            _ => dates.push(current),
        }
        current += Duration::days(1);
    }
    dates
}

pub fn data_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join("daily");

    assert!(
        dir.is_dir(),
        "dataset directory not found at {}",
        dir.display()
    );
    dir
}
