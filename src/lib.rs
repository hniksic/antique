mod bigint;

#[cfg(test)]
mod tests {
    use bigint::Bigint;
    use std::thread;

    #[test]
    fn parse_good() {
        let x: Bigint = "0123".parse().unwrap();
        assert!(String::from(&x) == "123");
        let x: Bigint = "-123".parse().unwrap();
        assert!(String::from(&x) == "-123");
        let x: Bigint = "+123".parse().unwrap();
        assert!(String::from(&x) == "123");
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
        // simplest case
        let mut x: Bigint = "15".parse().unwrap();
        let y: Bigint = "11".parse().unwrap();
        x += y;
        assert!(String::from(&x) == "26");

        // different number of digits
        let mut x: Bigint = "15".parse().unwrap();
        let y: Bigint = "1".parse().unwrap();
        x += y;
        assert!(String::from(&x) == "16");

        // carry
        let mut x: Bigint = "15".parse().unwrap();
        let y: Bigint = "18".parse().unwrap();
        x += y;
        assert!(String::from(&x) == "33");

        // carry and an additional digit
        let mut x: Bigint = "99".parse().unwrap();
        let y: Bigint = "1".parse().unwrap();
        x += y;
        assert!(String::from(&x) == "100");
    }

    #[test]
    fn add() {
        // simplest case
        let x: Bigint = "15".parse().unwrap();
        let y: Bigint = "11".parse().unwrap();
        assert!(String::from(&(x + y)) == "26");
    }
}
