//! Private exchange between PythCore and the native terminal request task.

pub const LINE_LEN: usize = 32;
pub const REPLY_LEN: usize = 1;
pub const PRINCIPAL: u64 = 0x5059_5445_524D_0001;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reply {
    Help,
    Status,
    Unknown,
}

impl Reply {
    pub fn encode(self) -> [u8; REPLY_LEN] {
        [match self {
            Self::Help => 1,
            Self::Status => 2,
            Self::Unknown => 3,
        }]
    }

    pub fn decode(bytes: &[u8; REPLY_LEN]) -> Option<Self> {
        match bytes[0] {
            1 => Some(Self::Help),
            2 => Some(Self::Status),
            3 => Some(Self::Unknown),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admits_only_the_three_reply_codes() {
        assert_eq!(Reply::Help.encode(), [1]);
        assert_eq!(Reply::Status.encode(), [2]);
        assert_eq!(Reply::Unknown.encode(), [3]);
        for byte in 0..=u8::MAX {
            let bytes = [byte];
            match Reply::decode(&bytes) {
                Some(reply) => assert_eq!(reply.encode(), bytes),
                None => assert!(!(1..=3).contains(&byte)),
            }
        }
    }
}
