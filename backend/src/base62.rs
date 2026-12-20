const ALPHABET: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

pub fn encode(mut n: u64) -> String {
    if n == 0 {
        return String::from("0");
    }

    let mut chars = Vec::new();

    while n > 0 {
        chars.push(ALPHABET[(n % 62) as usize]);
        n /= 62;
    }

    chars.reverse();
    String::from_utf8(chars).unwrap()
}

#[cfg(test)]

mod test {
    use super::*;

    #[test]
    fn test_encode() {
        assert_eq!(encode(0), "0");
    }

    #[test]
    fn encode_small_numbers() {
        assert_eq!(encode(10), "A");
        assert_eq!(encode(36), "a");
        assert_eq!(encode(61), "z");
        assert_eq!(encode(62), "10");
    }

    #[test]
    fn encode_large_numbers() {
        assert_eq!(encode(1_000_000), "4C92");
    }
}
