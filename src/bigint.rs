use std::fmt;
use std::str::FromStr;
use std::error::Error;

#[derive(Default)]
#[derive(Debug)]
pub struct Bigint {
    negative: bool,
    digits: Vec<u8>,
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
        ret.extend(bigint.digits.iter()
                   .map(|d| (d + '0' as u8) as char));
        ret
    }
}

impl Bigint {
    fn normalize(&mut self) {
        let digits = &mut self.digits;
        while let Some(&0) = digits.last() {
            digits.pop();
        }
    }
}

impl fmt::Display for Bigint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&String::from(self))
    }
}
