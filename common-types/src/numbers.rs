use crate::InvalidValue;

// A dummy ID or empty slot must be interpreted by its adapter before construction.
macro_rules! bounded {
    ($name:ident, $raw:ty, $wire:ty, $range:expr) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name($raw);

        impl $name {
            pub const fn get(self) -> $raw {
                self.0
            }
        }

        impl TryFrom<$wire> for $name {
            type Error = InvalidValue;

            fn try_from(value: $wire) -> Result<Self, Self::Error> {
                let value = <$raw>::try_from(value).map_err(|_| InvalidValue(stringify!($name)))?;
                if ($range).contains(&value) {
                    Ok(Self(value))
                } else {
                    Err(InvalidValue(stringify!($name)))
                }
            }
        }
    };
}

// design/shared/types/01.md — ordinary IDs only.
bounded!(AccountId, u64, u64, 1..u64::MAX);
bounded!(PlayerId, u64, u64, 1..u64::MAX);
bounded!(DiscordUserId, u64, u64, 1..=u64::MAX);
bounded!(GuildId, u64, u64, 1..=u64::MAX);
bounded!(GuildBattleId, u64, u64, 1..=u64::MAX);
bounded!(SkillId, u32, u32, 1..u32::MAX);
bounded!(AbilityId, u32, u32, 1..u32::MAX);
bounded!(FormationSlotId, u8, u32, 0..u8::MAX);

// design/shared/types/02.md — logical limits, independent of the current battle.
pub const MAX_TAVERN_USES: u8 = 3;
pub const MAX_TACTICS_COST: u8 = 100;
bounded!(SlotIndex, u8, u32, 0..=u8::MAX);
bounded!(Attack, u16, u32, 0..=u16::MAX);
bounded!(Defense, u16, u32, 0..=u16::MAX);
bounded!(Bp, u16, u32, 0..=u16::MAX);
bounded!(Tp, u8, u32, 0..=u8::MAX);
bounded!(TacticsCost, u8, u32, 0..=MAX_TACTICS_COST);
bounded!(TavernUseCount, u8, u32, 0..=MAX_TAVERN_USES);

// design/shared/types/07.md — JSON Number must preserve the full integer.
pub const MAX_OFFLINE_AMOUNT: u64 = 9_007_199_254_740_991;
bounded!(OfflineAmount, u64, u64, 0..=MAX_OFFLINE_AMOUNT);
bounded!(OfflineRewardCount, u64, u64, 1..=MAX_OFFLINE_AMOUNT);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserved_values_are_specific_to_each_id() {
        assert!(AccountId::try_from(0).is_err());
        assert!(PlayerId::try_from(0).is_err());
        assert!(GuildId::try_from(0).is_err());
        assert!(GuildBattleId::try_from(0).is_err());
        assert!(AccountId::try_from(u64::MAX).is_err());
        assert!(PlayerId::try_from(u64::MAX).is_err());
        assert!(GuildId::try_from(u64::MAX).is_ok());
        assert!(DiscordUserId::try_from(u64::MAX).is_ok());
        assert!(AbilityId::try_from(0).is_err());
        assert!(AbilityId::try_from(u32::MAX).is_err());
        assert!(SkillId::try_from(u32::MAX - 1).is_ok());
    }

    #[test]
    fn narrowing_checks_width_and_logical_limit() {
        assert_eq!(Bp::try_from(65535).map(Bp::get), Ok(65535));
        assert!(Bp::try_from(65536).is_err());
        assert!(Tp::try_from(256).is_err());
        assert!(Tp::try_from(255).is_ok());
        assert!(SlotIndex::try_from(255).is_ok());
        assert!(FormationSlotId::try_from(255).is_err());
        assert!(TacticsCost::try_from(101).is_err());
        assert!(TavernUseCount::try_from(3).is_ok());
        assert!(TavernUseCount::try_from(4).is_err());
    }

    #[test]
    fn offline_counts_stay_exact_in_json() {
        assert!(OfflineAmount::try_from(0).is_ok());
        assert!(OfflineRewardCount::try_from(0).is_err());
        assert!(OfflineRewardCount::try_from(MAX_OFFLINE_AMOUNT).is_ok());
        assert!(OfflineAmount::try_from(MAX_OFFLINE_AMOUNT + 1).is_err());
    }
}
