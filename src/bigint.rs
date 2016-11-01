use std::fmt;
use std::iter::FromIterator;

#[derive(Default)]
#[derive(Debug)]
pub struct Bigint {
    negative: bool,
    digits: Vec<u8>,
}

impl From<&'static str> for Bigint {
    fn from(s: &'static str) -> Bigint {
        let mut self_: Bigint = Bigint {..Default::default()};
        for c in s.chars() {
            let d = c.to_digit(10).unwrap(); // XXX
            self_.digits.push(d as u8);
        }
        self_.digits.reverse();
        self_.normalize();
        self_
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
        let digits = String::from_iter(self.digits.iter()
                                       .map(|d| (d + '0' as u8) as char));
        write!(f, "{}", digits)
    }
}
