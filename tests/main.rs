macro_rules! expect {
    ($name:ident, $expected:expr) => {
        #[test]
        fn $name() {
            let res = zauber::compile_and_run(include_str!(concat!(
                "examples/",
                stringify!($name),
                ".zbr"
            )));
            assert_eq!(res, $expected);
        }
    };
}

expect!(t_001, 1);
