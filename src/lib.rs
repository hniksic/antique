mod bigint;

#[cfg(test)]
mod tests {
    use bigint::Bigint;

    #[test]
    fn create1() {
        let x = Bigint::from("0123");
        println!("number: {}", x);
    }

    #[test]
    fn create2() {
        let x = Bigint::from("-123");
        println!("number: {}", x);
    }

    #[test]
    fn create3() {
        let x = Bigint::from("+123");
        println!("number: {}", x);
    }
}
