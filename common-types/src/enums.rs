use crate::InvalidValue;

// Values follow design/shared/types, independently of the generated protobuf crate.
macro_rules! logical_enum {
    ($name:ident { $($variant:ident = $code:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        #[repr(i32)]
        pub enum $name {
            $($variant = $code),+
        }

        impl TryFrom<i32> for $name {
            type Error = InvalidValue;

            fn try_from(value: i32) -> Result<Self, Self::Error> {
                match value {
                    $($code => Ok(Self::$variant),)+
                    _ => Err(InvalidValue(stringify!($name))),
                }
            }
        }
    };
}

logical_enum!(ArenaMode { Random = 0, Friend = 1 });
logical_enum!(CharacterAttribute { Slash = 0, Pierce = 1, Strike = 2, Ranged = 3 });
logical_enum!(Rarity { N = 0, R = 1, Sr = 2, Ssr = 3, Ur = 4 });
logical_enum!(GuildBattleResult { Win = 0, Lose = 1, Draw = 2 });
logical_enum!(GuildBattleStatus {
    Scheduled = 0,
    InProgress = 1,
    Resolving = 2,
    Completed = 3,
    PreloadFailed = 4,
    Canceled = 5,
    Replaced = 6,
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_codes_do_not_default_to_the_first_variant() {
        assert_eq!(ArenaMode::try_from(0), Ok(ArenaMode::Random));
        assert_eq!(
            GuildBattleStatus::try_from(6),
            Ok(GuildBattleStatus::Replaced)
        );
        assert!(GuildBattleStatus::try_from(7).is_err());
        assert!(Rarity::try_from(-1).is_err());
    }
}
