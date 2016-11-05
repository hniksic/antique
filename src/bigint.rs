use std::fmt;
use std::str::FromStr;
use std::error::Error;

use std::ops::AddAssign;
use std::ops::Add;
use std::ops::Neg;
use std::ops::SubAssign;
use std::ops::Sub;
use std::ops::MulAssign;
use std::ops::Mul;

use std::cmp::Ord;
use std::cmp::Ordering;

type DigVec = Vec<u8>;

// fn digvec_str(dv: &DigVec) -> String {
//     let out = String::new();
//     Bigint::print_digits(dv, out)
// }

#[derive(Default)]
#[derive(Debug)]
#[derive(Eq)]
#[derive(PartialEq)]
#[derive(Clone)]
pub struct Bigint {
    negative: bool,
    digits: DigVec,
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

    fn print_digits(digits: &DigVec, mut out: String) -> String {
        out.extend(digits.iter().rev()
                   .map(|d| (d + '0' as u8) as char));
        out
    }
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
        let ret = match bigint.negative {
            false => String::new(),
            true => String::from("-"),
        };
        Bigint::print_digits(&bigint.digits, ret)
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

fn sub_digits(lhs: &mut DigVec, rhs: &DigVec) {
    let mut it_lhs = lhs.iter_mut();
    let mut it_rhs = rhs.iter().peekable();

    let mut carry = 0u8;
    while it_rhs.peek().is_some() || carry != 0 {
        let mut d1 = it_lhs.next().unwrap();
        let decval = it_rhs.next().unwrap_or(&0) + carry;
        if *d1 >= decval {
            *d1 -= decval;
            carry = 0;
        }
        else {
            *d1 += 10 - decval;
            carry = 1;
        }
    }
    assert!(carry == 0);
}

impl AddAssign for Bigint {
    fn add_assign(&mut self, rhs: Bigint) {
        match (self.negative, rhs.negative) {
            (false, true)
                => *self -= -rhs,
            (true, false)
                => *self = -(-self.clone() - rhs),
            (true, true) | (false, false)
                => add_digits(&mut self.digits, &rhs.digits),
        }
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

    fn neg(mut self) -> Bigint {
        if !self.digits.is_empty() {
            self.negative = !self.negative;
        }
        self
    }
}

impl<'a> Neg for &'a Bigint {
    type Output = Bigint;

    fn neg(self) -> Bigint {
        -self.clone()
    }
}

fn cmp_digits(lhs: &DigVec, rhs: &DigVec) -> Ordering {
    let len_cmp = lhs.len().cmp(&rhs.len());
    if len_cmp != Ordering::Equal {
        return len_cmp
    }
    for (d1, d2) in lhs.iter().zip(rhs.iter()).rev() {
        let cmp = d1.cmp(d2);
        if cmp != Ordering::Equal {
            return cmp
        }
    }
    Ordering::Equal
}

impl PartialOrd for Bigint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Bigint {
    fn cmp(&self, rhs: &Self) -> Ordering {
        match (self.negative, rhs.negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => cmp_digits(&self.digits, &rhs.digits),
            (true, true) => match cmp_digits(&self.digits, &rhs.digits) {
                Ordering::Greater => Ordering::Less,
                Ordering::Less => Ordering::Greater,
                Ordering::Equal => Ordering::Equal,
            }
        }
    }
}

impl SubAssign for Bigint {
    fn sub_assign(&mut self, rhs: Bigint) {
        match (self.negative, rhs.negative) {
            (false, true)
                => *self += -rhs,
            (true, false)
                => *self = -(-self.clone() + rhs),
            (true, true) | (false, false)
                =>
                if let Ordering::Less = cmp_digits(&self.digits, &rhs.digits) {
                    *self = -(&rhs - &*self)
                } else {
                    sub_digits(&mut self.digits, &rhs.digits);
                    self.normalize();
                },
        }
    }
}

impl Sub for Bigint {
    type Output = Bigint;

    fn sub(self, rhs: Bigint) -> Bigint {
        let mut copy = self;
        copy -= rhs;
        return copy;
    }
}

impl<'a> Sub for &'a Bigint {
    type Output = Bigint;

    fn sub(self, rhs: &'a Bigint) -> Bigint {
        let mut copy = self.clone();
        copy -= rhs.clone();
        return copy;
    }
}

fn mult_by_single(dv: &DigVec, d: u8) -> DigVec {
    if d == 0 {
        let ret = vec![];
        return ret
    }
    if d == 1 {
        return dv.clone();
    }

    let mut ret: DigVec = vec![];
    let mut it = dv.iter().peekable();
    let mut carry = 0u8;
    while it.peek().is_some() || carry != 0 {
        let d1 = *it.next().unwrap_or(&0u8);
        let mult = d1 * d + carry;
        ret.push(mult % 10);
        carry = mult / 10;
    }

    ret
}

fn mult_digits(lhs: &DigVec, rhs: &DigVec) -> DigVec {
    let mut accum: DigVec = vec![];

    for &rhs_digit in rhs.iter().rev() {
        accum.insert(0, 0);
        let mbs = mult_by_single(lhs, rhs_digit);
        add_digits(&mut accum, &mbs);
    }

    accum
}

impl MulAssign for Bigint {
    fn mul_assign(&mut self, rhs: Bigint) {
        if rhs.digits.len() < self.digits.len() {
            self.digits = mult_digits(&self.digits, &rhs.digits);
        } else {
            self.digits = mult_digits(&rhs.digits, &self.digits);
        }
        if rhs.negative {
            self.negative = !self.negative
        }
        self.normalize();
    }
}

impl Mul for Bigint {
    type Output = Bigint;

    fn mul(self, rhs: Bigint) -> Bigint {
        let mut copy = self;
        copy *= rhs;
        return copy;
    }
}

impl<'a> Mul for &'a Bigint {
    type Output = Bigint;

    fn mul(self, rhs: &'a Bigint) -> Bigint {
        let mut copy = self.clone();
        copy *= rhs.clone();
        return copy;
    }
}

impl fmt::Display for Bigint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&String::from(self))
    }
}
