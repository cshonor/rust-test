/// Add two integers.
///
/// # Examples
///
/// ```
/// let v = rust_test_demo::add(2, 3);
/// assert_eq!(v, 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    internal_add(a, b)
}

fn internal_add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_public_api() {
        assert_eq!(add(1, 2), 3);
    }

    #[test]
    fn test_internal_add_private_fn() {
        assert_eq!(internal_add(10, 20), 30);
    }

    #[test]
    fn test_add_table_driven() {
        struct Case {
            name: &'static str,
            a: i32,
            b: i32,
            want: i32,
        }

        let cases = [
            Case {
                name: "positive",
                a: 1,
                b: 2,
                want: 3,
            },
            Case {
                name: "with zero",
                a: 7,
                b: 0,
                want: 7,
            },
            Case {
                name: "negative",
                a: -3,
                b: -4,
                want: -7,
            },
        ];

        for c in cases {
            assert_eq!(add(c.a, c.b), c.want, "case failed: {}", c.name);
        }
    }
}
