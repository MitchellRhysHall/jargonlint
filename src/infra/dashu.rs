use core::borrow::Borrow;
use core::fmt::{self, Display, Formatter, Write as _};
use core::iter::Sum;
use core::ops::{Add, Div, Mul, Sub};

use dashu::{Decimal, Integer};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::models::{Num, StrBuf};

const PRECISION: usize = 30;

impl Num {
    pub fn decimal(significand: i64, exponent: isize) -> Self {
        Self::exact(Decimal::from_parts(Integer::from(significand), exponent))
    }

    fn exact(value: Decimal) -> Self {
        Self(value.with_precision(PRECISION).value())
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

impl<'de> Deserialize<'de> for Num {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let value = f64::deserialize(deserializer)?;
        if !value.is_finite() {
            return Err(De::Error::custom("number must be finite"));
        }
        let mut text = StrBuf::new();
        write!(text, "{value}").map_err(De::Error::custom)?;
        text.as_str()
            .parse::<Decimal>()
            .map(Self::exact)
            .map_err(De::Error::custom)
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
        Self::exact(Decimal::from(value))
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
        iter.fold(Self::from(0_usize), |total, value| total + value)
    }
}
