//! 64-bit integers as canonical decimal strings in JSON.
//!
//! JavaScript numbers are exact only to 2^53, so a JSON number such as a
//! u64 size or an i64 timestamp can silently change in a JS reader. These
//! serde helpers write `"18446744073709551615"` instead, and read back only
//! canonical decimal strings (no sign on u64, no `+`, no leading zeros, no
//! JSON numbers), so every value has exactly one encoding.
//!
//! ```ignore
//! #[serde(with = "ragbaz_unit_core::decimal::u64")] size: u64,
//! ```

fn canonical(text: &str, signed: bool) -> bool {
    let digits = if signed { text.strip_prefix('-').unwrap_or(text) } else { text };
    !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'))
        && !(signed && text == "-0")
}

pub mod u64 {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &u64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(value)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
        let text = String::deserialize(deserializer)?;
        if !super::canonical(&text, false) {
            return Err(D::Error::custom("expected a canonical unsigned decimal string"));
        }
        text.parse().map_err(|_| D::Error::custom("decimal out of u64 range"))
    }
}

pub mod i64 {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &i64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(value)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
        let text = String::deserialize(deserializer)?;
        if !super::canonical(&text, true) {
            return Err(D::Error::custom("expected a canonical signed decimal string"));
        }
        text.parse().map_err(|_| D::Error::custom("decimal out of i64 range"))
    }
}

pub mod option_u64 {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &Option<u64>, serializer: S) -> Result<S::Ok, S::Error> {
        match value {
            Some(v) => serializer.collect_str(v),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u64>, D::Error> {
        #[derive(Deserialize)]
        struct Wrapped(#[serde(with = "super::u64")] u64);
        Ok(Option::<Wrapped>::deserialize(deserializer)?.map(|Wrapped(v)| v))
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Sample {
        #[serde(with = "crate::decimal::u64")]
        size: u64,
        #[serde(with = "crate::decimal::i64")]
        at: i64,
        #[serde(with = "crate::decimal::option_u64", default)]
        ttl: Option<u64>,
    }

    #[test]
    fn extremes_round_trip_exactly() {
        let sample = Sample { size: u64::MAX, at: i64::MIN, ttl: Some((1 << 53) + 1) };
        let json = serde_json::to_string(&sample).unwrap();
        assert_eq!(json, r#"{"size":"18446744073709551615","at":"-9223372036854775808","ttl":"9007199254740993"}"#);
        assert_eq!(serde_json::from_str::<Sample>(&json).unwrap(), sample);
        let none: Sample = serde_json::from_str(r#"{"size":"0","at":"0","ttl":null}"#).unwrap();
        assert_eq!(none.ttl, None);
    }

    #[test]
    fn only_canonical_strings_are_accepted() {
        for bad in [
            r#"{"size":1,"at":"0"}"#,
            r#"{"size":"01","at":"0"}"#,
            r#"{"size":"+1","at":"0"}"#,
            r#"{"size":"-1","at":"0"}"#,
            r#"{"size":"1","at":"-0"}"#,
            r#"{"size":"18446744073709551616","at":"0"}"#,
            r#"{"size":" 1","at":"0"}"#,
        ] {
            assert!(serde_json::from_str::<Sample>(bad).is_err(), "{bad}");
        }
    }
}
