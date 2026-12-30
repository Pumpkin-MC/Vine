use std::fmt;

use super::generated::RELEASES;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProtocolVersion(pub u32);

impl ProtocolVersion {
    pub const V1_8: Self = Self(47);
    pub const V1_11: Self = Self(315);
    pub const V1_12_2: Self = Self(340);
    pub const V1_13: Self = Self(393);
    pub const V1_16: Self = Self(735);
    pub const V1_19: Self = Self(759);
    pub const V1_19_1: Self = Self(760);
    pub const V1_19_3: Self = Self(761);
    pub const V1_20_2: Self = Self(764);
    pub const V1_20_3: Self = Self(765);
    pub const V1_20_5: Self = Self(766);
    pub const V26_4: Self = Self(778);

    pub fn name(self) -> Option<&'static str> {
        RELEASES
            .binary_search_by_key(&self.0, |(protocol, _)| *protocol)
            .ok()
            .map(|release| RELEASES[release].1)
    }

    pub fn is_known(self) -> bool {
        self.name().is_some()
    }
}

impl fmt::Display for ProtocolVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (protocol {})",
            self.name().unwrap_or("unknown"),
            self.0
        )
    }
}
