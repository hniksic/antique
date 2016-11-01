use std::fmt;
use std::str::FromStr;
use std::error::Error;

use std::ops::AddAssign;
use std::ops::Add;
use std::ops::Neg;

type DigVec = Vec<u8>;

#[derive(Default)]
#[derive(Debug)]
#[derive(PartialEq)]
#[derive(Eq)]
pub struct Bigint {
    negative: bool,
    digits: DigVec,
}

#[derive(Debug)]
pub struct ParseError(());

impl fmt::Display for ParseError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        fmt.write_str(self.description())
    }
}

impl Error for ParseError {
    fn description(&self) -> &str {
        "garbage in input"
    }
}

impl FromStr for Bigint {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Bigint, ParseError> {
        let mut bigint: Bigint = Bigint {..Default::default()};
        let mut chars = s.chars().peekable();
        match chars.peek() {
            Some(&'+') => { chars.next(); }
            Some(&'-') => { bigint.negative = true; chars.next(); }
            _ => ()
        }
        // reject string without digits
        if chars.peek().is_none() {
            return Err(ParseError(()));
        }
        for c in chars {
            let d = try!(c.to_digit(10).ok_or(ParseError(())));
            bigint.digits.push(d as u8);
        }
        bigint.digits.reverse();
        bigint.normalize();
        Ok(bigint)
    }
}

impl<'a> From<&'a Bigint> for String {
    fn from(bigint: &'a Bigint) -> String {
        let mut ret = match bigint.negative {
            false => String::new(),
            true => String::from("-"),
        };
        ret.extend(bigint.digits.iter().rev()
                   .map(|d| (d + '0' as u8) as char));
        ret
    }
}

fn add_digits(lhs: &mut DigVec, rhs: &DigVec) {
    let mut more: DigVec = vec![];

    {
        let mut it_lhs = lhs.iter_mut();
        let mut it_rhs = rhs.iter().peekable();

        let mut carry = 0u8;

        while it_rhs.peek().is_some() || carry != 0 {
            let mut d1 = it_lhs.next().unwrap_or_else(|| {
                more.push(0);
                more.last_mut().unwrap()
            });
            let d2 = *it_rhs.next().unwrap_or(&0);

            let sum = *d1 + d2 + carry;
            *d1 = sum % 10;
            carry = sum / 10;
        }
    }

    lhs.extend(more);
}

impl AddAssign for Bigint {
    fn add_assign(&mut self, rhs: Bigint) {
        add_digits(&mut self.digits, &rhs.digits);
    }
}

impl Add for Bigint {
    type Output = Bigint;

    fn add(self, rhs: Bigint) -> Bigint {
        let mut copy = self;
        copy += rhs;
        return copy;
    }
}

impl Neg for Bigint {
    type Output = Bigint;

    fn neg(self) -> Bigint {
        let mut copy = self;
        if !copy.digits.is_empty() {
            copy.negative = !copy.negative;
        }
        return copy;
    }
}

impl Bigint {
    fn normalize(&mut self) {
        // remove trailing zeros - this is important for
        // equality/ordering checks, and for general sanity
        let digits = &mut self.digits;
        while let Some(&0) = digits.last() {
            digits.pop();
        }
        if digits.is_empty() {
            self.negative = false;
        }
    }
}

impl fmt::Display for Bigint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&String::from(self))
    }
}
