use std::fmt;

#[derive(Default)]
#[derive(Debug)]
pub struct Bigint {
    negative: bool,
    digits: Vec<u8>,
}

impl<'a> From<&'a str> for Bigint {
    fn from(s: &'a str) -> Bigint {
        let mut self_: Bigint = Bigint {..Default::default()};
        let mut chars = s.chars().peekable();
        match chars.peek() {
            Some(&'+') => { chars.next(); }
            Some(&'-') => { self_.negative = true; chars.next(); }
            _ => ()
        }
        for c in chars {
            let d = c.to_digit(10).unwrap(); // XXX implement TryFrom?
            self_.digits.push(d as u8);
        }
        self_.digits.reverse();
        self_.normalize();
        self_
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
        write!(f, "{}", String::from(self))
    }
}
