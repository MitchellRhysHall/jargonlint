use core::borrow::Borrow;
use core::fmt::{self, Display, Formatter, Write as _};
use core::iter::Sum;
use core::ops::{Add, Div, Mul, Sub};
use core::str::FromStr;

use dashu::base::ParseError;
use dashu::{Decimal, Integer};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::models::{Num, StrBuf};

impl Num {
    pub fn count(value: usize, precision: usize) -> Self {
        Self(Decimal::from(value).with_precision(precision).value())
    }

    pub fn decimal(significand: i64, exponent: isize) -> Self {
        Self(Decimal::from_parts(Integer::from(significand), exponent))
    }

    pub fn sqrt(&self) -> Self {
        Self(self.0.sqrt())
    }
}

impl<Rhs: Borrow<Self>> Add<Rhs> for Num {
    type Output = Self;

    fn add(self, rhs: Rhs) -> Self {
        Self(self.0 + &rhs.borrow().0)
    }
}

impl<Rhs: Borrow<Num>> Add<Rhs> for &Num {
    type Output = Num;

    fn add(self, rhs: Rhs) -> Num {
        Num(&self.0 + &rhs.borrow().0)
    }
}

impl Clone for Num {
    fn clone(&self) -> Self {
        Self(Decimal::ZERO + &self.0)
    }
}

impl<'de> Deserialize<'de> for Num {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let value = f64::deserialize(deserializer)?;
        let mut text = StrBuf::new();
        write!(text, "{value}").map_err(De::Error::custom)?;
        text.as_str().parse().map_err(De::Error::custom)
    }
}

impl Display for Num {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl<Rhs: Borrow<Self>> Div<Rhs> for Num {
    type Output = Self;

    fn div(self, rhs: Rhs) -> Self {
        Self(self.0 / &rhs.borrow().0)
    }
}

impl<Rhs: Borrow<Num>> Div<Rhs> for &Num {
    type Output = Num;

    fn div(self, rhs: Rhs) -> Num {
        Num(&self.0 / &rhs.borrow().0)
    }
}

impl From<usize> for Num {
    fn from(value: usize) -> Self {
        Self(Decimal::from(value))
    }
}

impl FromStr for Num {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, ParseError> {
        text.parse().map(Self)
    }
}

impl<Rhs: Borrow<Self>> Mul<Rhs> for Num {
    type Output = Self;

    fn mul(self, rhs: Rhs) -> Self {
        Self(self.0 * &rhs.borrow().0)
    }
}

impl<Rhs: Borrow<Num>> Mul<Rhs> for &Num {
    type Output = Num;

    fn mul(self, rhs: Rhs) -> Num {
        Num(&self.0 * &rhs.borrow().0)
    }
}

impl<Rhs: Borrow<Self>> Sub<Rhs> for Num {
    type Output = Self;

    fn sub(self, rhs: Rhs) -> Self {
        Self(self.0 - &rhs.borrow().0)
    }
}

impl<Rhs: Borrow<Num>> Sub<Rhs> for &Num {
    type Output = Num;

    fn sub(self, rhs: Rhs) -> Num {
        Num(&self.0 - &rhs.borrow().0)
    }
}

impl Sum for Num {
    fn sum<Iter>(iter: Iter) -> Self
    where
        Iter: Iterator<Item = Self>,
    {
        iter.fold(Self(Decimal::ZERO), |total, value| total + value)
    }
}
