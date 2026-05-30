use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Timeframe {
    Second1,
    Minute1,
    Minute5,
    Minute15,
    Minute30,
    Hour1,
    Hour4,
    Day1,
    Week1,
    Month1,
}

impl Timeframe {
    pub fn as_seconds(&self) -> u64 {
        match self {
            Timeframe::Second1  =>      1,
            Timeframe::Minute1  =>     60,
            Timeframe::Minute5  =>    300,
            Timeframe::Minute15 =>    900,
            Timeframe::Minute30 =>   1800,
            Timeframe::Hour1    =>   3600,
            Timeframe::Hour4    =>  14400,
            Timeframe::Day1     =>  86400,
            Timeframe::Week1    => 604800,
            Timeframe::Month1   => 2592000,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Timeframe::Second1  => "1s",
            Timeframe::Minute1  => "1m",
            Timeframe::Minute5  => "5m",
            Timeframe::Minute15 => "15m",
            Timeframe::Minute30 => "30m",
            Timeframe::Hour1    => "1h",
            Timeframe::Hour4    => "4h",
            Timeframe::Day1     => "1d",
            Timeframe::Week1    => "1w",
            Timeframe::Month1   => "1M",
        }
    }
}

impl std::fmt::Display for Timeframe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label())
    }
}
