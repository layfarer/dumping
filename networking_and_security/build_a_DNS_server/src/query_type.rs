#[derive(Debug, PartialEq, Eq, Clone, Hash, Copy)]
pub enum QueryType {
    Unknown(u16),
    A, // 1
}

impl QueryType {
    pub fn to_num(&self) -> u16 {
        match *self {
            QueryType::Unknown(x) => x,
            QueryType::A => 1,
        }
    }

    pub fn from_num(num: u16) -> Self {
        match num {
            1 => QueryType::A,
            _ => QueryType::Unknown(num),
        }
    }
}
