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
}
