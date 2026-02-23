macro_rules! expect {
    ($name:ident, $expected:expr) => {
        #[test]
        fn $name() {
            let res = zauber::interpret(include_str!(concat!(
                "examples/",
                stringify!($name),
                ".zbr"
            )));
            assert_eq!(res, $expected);
        }
    };
}

expect!(t_001, 1);
expect!(t_002, 2);
