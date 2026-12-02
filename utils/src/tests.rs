#[macro_export]
macro_rules! test_and_bench {
    ($function_call:ident { $($filename:ident => $expected:expr),* $(,)? }) => {
        mod $function_call {
            $(
                mod $filename {
                    use test::{Bencher, black_box};
                    use super::super::super::$function_call;

                    #[test]
                    fn test() {
                        let input = include_str!(concat!("input/", stringify!($filename), ".txt")).trim();
                        let solution = $function_call(input);
                        assert_eq!(solution, $expected);
                    }

                    #[bench]
                    fn bench(b: &mut Bencher) {
                        let input = include_str!(concat!("input/", stringify!($filename), ".txt")).trim();

                        b.iter(|| {
                            _ = $function_call(black_box(input));
                        })
                    }
                }
            )*
        }
    };
}

pub use test_and_bench;
