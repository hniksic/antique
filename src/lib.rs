mod bigint;

#[cfg(test)]
mod tests {
    use bigint::Bigint;
    use std::thread;

    trait AsBigint {
        fn as_bigint(self) -> Bigint;
    }
    impl AsBigint for i32 {
        fn as_bigint(self) -> Bigint {
            self.to_string().parse().unwrap()
        }
    }

    #[test]
    fn parse_good() {
        let x: Bigint = "0123".parse().unwrap();
        assert!(x.to_string() == "123");
        let x: Bigint = "-123".parse().unwrap();
        assert!(x.to_string() == "-123");
        let x: Bigint = "+123".parse().unwrap();
        assert!(x.to_string() == "123");
    }

    #[test]
    fn parse_bad() {
        for bad in ["++123", "abc123", "-+123", "", "foo"].iter() {
            let bad = bad.to_string();
            assert!(thread::spawn(move || {
                bad.parse::<Bigint>().unwrap()
            }).join().is_err());
        }
    }

    #[test]
    fn add_assign() {
        for &(s1, s2, expected) in [
            // simplest case
            (15, 11, 26),
            // different number of digits
            (15, 1, 16),
            // carry
            (15, 18, 33),
            // carry and an additional digit
            (99, 1, 100),
        ].iter() {
            let mut x = s1.as_bigint();
            let y = s2.as_bigint();
            x += y;
            assert!(x == expected.as_bigint());
        }
    }

    #[test]
    fn add() {
        assert!(15.as_bigint() + 11.as_bigint() == 26.as_bigint());
        assert!(99.as_bigint() + 1.as_bigint() == 100.as_bigint());
    }

    #[test]
    fn neg() {
        assert!(-(15.as_bigint()) == (-15).as_bigint());
        assert!(-((-15).as_bigint()) == 15.as_bigint());
    }
}
