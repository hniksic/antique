use std::fmt;
use std::str::FromStr;
use std::error::Error;

use std::ops::{AddAssign, SubAssign, MulAssign, DivAssign, RemAssign, ShrAssign, ShlAssign};
use std::ops::{Add, Sub, Mul, Div, Rem, Shr, Shl};
use std::ops::Neg;

use std::cmp::Ord;
use std::cmp::Ordering;

type DigVec = Vec<u8>;

// fn digvec_str(dv: &DigVec) -> String {
//     let out = String::new();
//     Bigint::print_digits(dv, out)
// }

fn normalize_digits(digits: &mut DigVec) {
    while let Some(&0) = digits.last() {
        digits.pop();
    }
}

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
        normalize_digits(&mut self.digits);
        if self.digits.is_empty() {
            self.negative = false;
        }
    }

    fn print_digits(digits: &DigVec, mut out: String) -> String {
        out.extend(digits.iter().rev()
                   .map(|d| (d + '0' as u8) as char));
        out
    }

    pub fn pow(self, exp: u64) -> Bigint {
        let mut ret = Bigint::from(1);
        for _ in 0..exp {
            ret *= &self;
        }
        ret
    }
}

#[derive(Debug)]
pub struct ParseError(String);

impl fmt::Display for ParseError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        let ParseError(ref msg) = *self;
        fmt.write_str(&msg)
    }
}

impl Error for ParseError {
    fn description(&self) -> &str {"unparsable input string"}
}

impl FromStr for Bigint {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Bigint, ParseError> {
        let mut bigint = Bigint {..Default::default()};
        let mut chars = s.chars().peekable();
        match chars.peek() {
            Some(&'+') => { chars.next(); }
            Some(&'-') => { bigint.negative = true; chars.next(); }
            _ => ()
        }
        // reject string without digits
        if chars.peek().is_none() {
            return Err(ParseError("no digits in input".to_string()));
        }
        for c in chars {
            let d = try!(c.to_digit(10).ok_or(
                ParseError(
                    format!("non-digit '{}' in input", c))));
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

impl<'a> AddAssign<&'a Bigint> for Bigint {
    fn add_assign(&mut self, rhs: &'a Bigint) {
        match (self.negative, rhs.negative) {
            (false, true)
                => *self -= &-rhs,
            (true, false)
                => *self = -(-&*self - rhs),
            (true, true) | (false, false)
                => add_digits(&mut self.digits, &rhs.digits),
        }
    }
}

impl Neg for Bigint {
    type Output = Bigint;

    fn neg(self) -> Bigint {
        let mut clone = self.clone();
        if !clone.digits.is_empty() {
            clone.negative = !clone.negative;
        }
        clone
    }
}

impl<'a> Neg for &'a Bigint {
    type Output = Bigint;

    fn neg(self) -> Bigint {
        let mut clone = self.clone();
        if !clone.digits.is_empty() {
            clone.negative = !clone.negative;
        }
        clone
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

impl<'a> SubAssign<&'a Bigint> for Bigint {
    fn sub_assign(&mut self, rhs: &'a Bigint) {
        match (self.negative, rhs.negative) {
            (false, true)
                => *self += &-rhs,
            (true, false)
                => *self = -(-&*self + rhs),
            (true, true) | (false, false)
                =>
                if let Ordering::Less = cmp_digits(&self.digits, &rhs.digits) {
                    *self = -(rhs.clone() - &*self)
                } else {
                    sub_digits(&mut self.digits, &rhs.digits);
                    self.normalize();
                },
        }
    }
}


fn mul_by_single(dv: &DigVec, d: u8) -> DigVec {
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
        let mul = d1 * d + carry;
        ret.push(mul % 10);
        carry = mul / 10;
    }

    ret
}

fn mul_digits(lhs: &DigVec, rhs: &DigVec) -> DigVec {
    let mut accum: DigVec = vec![];

    for &rhs_digit in rhs.iter().rev() {
        accum.insert(0, 0);
        let mbs = mul_by_single(lhs, rhs_digit);
        add_digits(&mut accum, &mbs);
    }

    accum
}

impl<'a> MulAssign<&'a Bigint> for Bigint {
    fn mul_assign(&mut self, rhs: &'a Bigint) {
        if rhs.digits.len() < self.digits.len() {
            self.digits = mul_digits(&self.digits, &rhs.digits);
        } else {
            self.digits = mul_digits(&rhs.digits, &self.digits);
        }
        if rhs.negative {
            self.negative = !self.negative
        }
        self.normalize();
    }
}

fn div_digits(lhs: &DigVec, rhs: &DigVec) -> (DigVec, DigVec) {
    let mut div: DigVec = vec![];
    let mut rem: DigVec = vec![];

    for &lhs_digit in lhs.iter().rev() {
        rem.insert(0, lhs_digit);
        normalize_digits(&mut rem);
        let mut multiplied;
        let mut dmult = 10u8;
        while {
            dmult -= 1;
            multiplied = mul_by_single(rhs, dmult);
            cmp_digits(&multiplied, &rem) == Ordering::Greater
        } {}
        if dmult != 0 {
            sub_digits(&mut rem, &multiplied);
            normalize_digits(&mut rem);
        }
        div.push(dmult);
    }
    div.reverse();

    (div, rem)
}

impl<'a> DivAssign<&'a Bigint> for Bigint {
    fn div_assign(&mut self, rhs: &'a Bigint) {
        if rhs.digits.is_empty() {
            panic!("division or modulo by zero");
        }
        let (digits, _) = div_digits(&self.digits, &rhs.digits);
        self.digits = digits;
        if rhs.negative {
            self.negative = !self.negative
        }
        self.normalize();
    }
}

impl<'a> RemAssign<&'a Bigint> for Bigint {
    fn rem_assign(&mut self, rhs: &'a Bigint) {
        if rhs.digits.is_empty() {
            panic!("division or modulo by zero");
        }
        let (_, digits) = div_digits(&self.digits, &rhs.digits);
        self.digits = digits;
        self.normalize();
    }
}

impl ShlAssign<u64> for Bigint {
    fn shl_assign(&mut self, rhs: u64) {
        for _ in 0..rhs {
            *self *= &Bigint::from(2);
        }
    }
}

impl<'a> ShlAssign<&'a u64> for Bigint {
    fn shl_assign(&mut self, rhs: &'a u64) { *self <<= *rhs }
}

impl ShrAssign<u64> for Bigint {
    fn shr_assign(&mut self, rhs: u64) {
        for _ in 0..rhs {
            *self /= &Bigint::from(2);
        }
    }
}

impl<'a> ShrAssign<&'a u64> for Bigint {
    fn shr_assign(&mut self, rhs: &'a u64) { *self >>= *rhs }
}

macro_rules! def_trait_with_assign {
    ($trait_: ident,
     $meth: ident,
     $op: tt,
     $rhs_type: ty) => {
        impl<'a> $trait_<&'a $rhs_type> for Bigint {
            type Output = Bigint;
            fn $meth(mut self, rhs: &'a $rhs_type) -> Bigint {self $op rhs; self}
        }
        impl<'a, 'b> $trait_<&'a $rhs_type> for &'b Bigint {
            type Output = Bigint;
            fn $meth(self, rhs: &'a $rhs_type) -> Bigint {
                let mut clone = self.clone();
                clone $op rhs;
                clone
            }
        }
        impl<'a> $trait_<$rhs_type> for &'a Bigint {
            type Output = Bigint;
            fn $meth(self, rhs: $rhs_type) -> Bigint {
                let mut clone = self.clone();
                clone $op &rhs;
                clone
            }
        }
        impl $trait_<$rhs_type> for Bigint {
            type Output = Bigint;
            fn $meth(self, rhs: $rhs_type) -> Bigint {
                let mut clone = self.clone();
                clone $op &rhs;
                clone
            }
        }
    }
}

def_trait_with_assign!(Add, add, +=, Bigint);
def_trait_with_assign!(Sub, sub, -=, Bigint);
def_trait_with_assign!(Mul, mul, *=, Bigint);
def_trait_with_assign!(Div, div, /=, Bigint);
def_trait_with_assign!(Rem, rem, %=, Bigint);
def_trait_with_assign!(Shl, shl, <<=, u64);
def_trait_with_assign!(Shr, shr, >>=, u64);

impl fmt::Display for Bigint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&String::from(self))
    }
}

impl From<i64> for Bigint {
    fn from(mut num: i64) -> Bigint {
        let mut bigint: Bigint = Bigint {..Default::default()};
        if num < 0 {
            bigint.negative = true;
            num = -num;
        }
        while num != 0 {
            bigint.digits.push((num % 10) as u8);
            num /= 10;
        }
        bigint
    }
}

impl From<u64> for Bigint {
    fn from(mut num: u64) -> Bigint {
        let mut bigint: Bigint = Bigint {..Default::default()};
        while num != 0 {
            bigint.digits.push((num % 10) as u8);
            num /= 10;
        }
        bigint
    }
}

macro_rules! define_signed_conv {
    ($t: ty) => {
        impl From<$t> for Bigint {
            fn from(num: $t) -> Bigint { Bigint::from(num as i64) }
        }
    }
}
macro_rules! define_unsigned_conv {
    ($t: ty) => {
        impl From<$t> for Bigint {
            fn from(num: $t) -> Bigint { Bigint::from(num as u64) }
        }
    }
}

define_signed_conv!(i8);
define_signed_conv!(i16);
define_signed_conv!(i32);
define_signed_conv!(f64);
define_signed_conv!(f32);

define_unsigned_conv!(u8);
define_unsigned_conv!(u16);
define_unsigned_conv!(u32);
