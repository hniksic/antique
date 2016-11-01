mod bigint;

#[cfg(test)]
mod tests {
    use bigint::Bigint;

    #[test]
    fn create1() {
        let x: Bigint = "0123".parse().unwrap();
        println!("number: {}", x);
    }

    #[test]
    fn create2() {
        let x: Bigint = "-123".parse().unwrap();
        println!("number: {}", x);
    }

    #[test]
    fn create3() {
        let x: Bigint = "+123".parse().unwrap();
        println!("number: {}", x);
    }
}
