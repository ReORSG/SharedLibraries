use crate::InvalidValue;
use std::str::FromStr;

/// Replay identity includes the build metadata, so SemVer precedence is not identity.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Version(String);

impl Version {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Version {
    type Err = InvalidValue;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let (main, build) = split_suffix(raw, '+');
        let (core, pre) = split_suffix(main, '-');
        let mut parts = core.split('.');
        let valid = parts.next().is_some_and(number)
            && parts.next().is_some_and(number)
            && parts.next().is_some_and(number)
            && parts.next().is_none()
            && pre.is_none_or(|s| s.split('.').all(prerelease))
            && build.is_none_or(|s| s.split('.').all(identifier));
        if valid {
            Ok(Self(raw.to_owned()))
        } else {
            Err(InvalidValue("Version"))
        }
    }
}

fn split_suffix(value: &str, separator: char) -> (&str, Option<&str>) {
    match value.split_once(separator) {
        Some((head, suffix)) => (head, Some(suffix)),
        None => (value, None),
    }
}

fn number(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|b| b.is_ascii_digit())
        && (value == "0" || !value.starts_with('0'))
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn prerelease(value: &str) -> bool {
    if value.bytes().all(|b| b.is_ascii_digit()) {
        number(value)
    } else {
        identifier(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_preserves_build_identity() -> Result<(), InvalidValue> {
        let raw = "1.2.0-rc.1+build.001";
        assert_eq!(raw.parse::<Version>()?.as_str(), raw);
        assert_ne!("1.0.0+a".parse::<Version>()?, "1.0.0+b".parse::<Version>()?);
        Ok(())
    }

    #[test]
    fn malformed_versions_are_not_repaired() {
        for raw in [
            "1.2",
            "01.2.3",
            "1.2.3.4",
            "1.2.3-01",
            "1.2.3-",
            "1.2.3+",
            "1.2.3+a..b",
            "1.2.3-x_1",
        ] {
            assert!(raw.parse::<Version>().is_err(), "{raw}");
        }
    }
}
