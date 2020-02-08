mod bigint;

#[cfg(test)]
mod tests {
    use crate::bigint::Bigint;
    use std::thread;

    // it's easier to type 10.as_bigint() that Bigint::from(10)
    trait AsBigint {
        fn as_bigint(self) -> Bigint;
    }
    impl AsBigint for i32 {
        fn as_bigint(self) -> Bigint {
            Bigint::from(self)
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
        for &(op1, op2) in [
            // simplest case
            (15, 11),
            // different number of digits
            (15, 1),
            // carry
            (15, 18),
            // carry and an additional digit
            (99, 1),
        ]
        .iter()
        {
            for &(op1, op2) in [(op1, op2), (-op1, op2), (op1, -op2), (-op1, -op2)].iter() {
                let mut x = op1.as_bigint();
                let y = op2.as_bigint();
                x += &y;
                assert!(x == (op1 + op2).as_bigint());
            }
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

    #[test]
    fn sub() {
        for &(op1, op2) in [(1, 1), (19, 11), (100, 1), (100, 101), (1, 100), (10, 10)].iter() {
            for &(op1, op2) in [(op1, op2), (-op1, op2), (op1, -op2), (-op1, -op2)].iter() {
                let expected = op1 - op2;
                println!("{} - {} = {}", op1, op2, expected);
                assert!(op1.as_bigint() - op2.as_bigint() == expected.as_bigint());
            }
        }
    }

    #[test]
    fn mul() {
        for &(op1, op2) in [(1, 1), (19, 11), (100, 0), (100, 101), (1, 100), (10, 10)].iter() {
            for &(op1, op2) in [(op1, op2), (-op1, op2), (op1, -op2), (-op1, -op2)].iter() {
                let result = op1.as_bigint() * op2.as_bigint();
                let expected = op1 * op2;
                println!("{} * {} = {}", op1, op2, expected);
                println!("-> {} * {} = {}", op1.as_bigint(), op2.as_bigint(), result);
                assert!(result == expected.as_bigint());
            }
        }
    }

    #[test]
    fn div() {
        for &(op1, op2) in [
            (1, 1),
            (19, 11),
            (0, 10),
            (100, 101),
            (1, 100),
            (10, 10),
            (13, 3),
        ]
        .iter()
        {
            let result = op1.as_bigint() / op2.as_bigint();
            let expected = op1 / op2;
            println!("{} / {} = {}", op1, op2, expected);
            println!("-> {} / {} = {}", op1.as_bigint(), op2.as_bigint(), result);
            assert!(result == expected.as_bigint());
        }
    }

    #[test]
    fn rem() {
        for &(op1, op2) in [
            (1, 1),
            (19, 11),
            (0, 10),
            (100, 101),
            (1, 100),
            (10, 10),
            (13, 3),
        ]
        .iter()
        {
            for &(op1, op2) in [(op1, op2), (-op1, op2), (op1, -op2), (-op1, -op2)].iter() {
                let result = op1.as_bigint() % op2.as_bigint();
                let expected = op1 % op2;
                println!("{} / {} = {}", op1, op2, expected);
                println!("-> {} / {} = {}", op1.as_bigint(), op2.as_bigint(), result);
                assert!(result == expected.as_bigint());
            }
        }
    }

    #[test]
    fn conv() {
        assert!(Bigint::from(12.5f64) == 12.as_bigint());
        assert!(Bigint::from(3.14f32) == 3.as_bigint());
    }

    #[test]
    fn pow() {
        assert!(2.as_bigint().pow(3) == 8.as_bigint());
        assert!(100.as_bigint().pow(0) == 1.as_bigint());
        assert!(0.as_bigint().pow(0) == 1.as_bigint());
        assert!(
            13.as_bigint().pow(55).to_string()
                == "18487763498758903017821863604872883745551547783010632046513957"
        );
        assert!(10.as_bigint().pow(100).to_string()
                == "10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000");
    }

    #[test]
    fn shift() {
        assert!(1.as_bigint() << 10 == 1024.as_bigint());
        assert!(5.as_bigint() << 0 == 5.as_bigint());
        assert!(13.as_bigint() >> 2 == 3.as_bigint());
        assert!(1.as_bigint() >> 10 == 0.as_bigint());
        assert!(5.as_bigint() >> 0 == 5.as_bigint());

        let x = 10.as_bigint();
        let _ = &x >> 3;
        assert!(x == 10.as_bigint());
    }

    /*
        fn gcd(a: &Bigint, b: &Bigint) -> Bigint {
            let (mut a, mut b) = (a.clone(), b.clone());
            let zero = Bigint::from(0);
            while b != zero {
                let t = a;
                a = b.clone();
                b = t % b;
            }
            a
        }

        use std::time;

        #[test]
        fn bench_gcd() {
            let t0 = time::Instant::now();
            for _ in 0..1_000 {
                let n1 = Bigint::from(812072349324047u64);
                let n2 = Bigint::from(2109371232132u64);
                gcd(&n1, &n2);
            }
            let elapsed = t0.elapsed();
            println!("T = {}", elapsed.as_secs() as f64
                     + elapsed.subsec_nanos() as f64/ 1_000_000_000.0);
        }
    */
}
