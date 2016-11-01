mod bigint;

#[cfg(test)]
mod tests {
    use bigint::Bigint;

    #[test]
    fn it_works() {
        let x = Bigint::from("0123");
        println!("number: {}", x);
    }
}
