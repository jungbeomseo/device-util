use sha2::{Sha256, Digest};
use wasm_bindgen::prelude::*;
use base64::{engine::general_purpose::STANDARD, Engine as _};

#[wasm_bindgen(getter_with_clone)]
pub struct Analysis {
    pub input: String,
    pub sha256_base64: String,
    pub length: u32,
    pub luhn_check: bool,
}

#[wasm_bindgen]
pub fn analyze(input: &str) -> Analysis {
    let input = input.trim();
    Analysis {
        input: input.to_string(),
        sha256_base64: sha256_base64(input),
        length: input.chars().count() as u32,
        luhn_check: luhn(input),
    }
}

fn sha256_base64(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    STANDARD.encode(digest)
}

fn luhn(input: &str) -> bool {
    let mut sum = 0;
    let mut digits = 0;
    let mut double = false;

    for c in input.chars().rev() {
        if let Some(digit) = c.to_digit(10) {
            digits += 1;
            let value = if double {
                let doubled = digit * 2;
                if doubled > 9 { doubled - 9 } else { doubled }
            } else {
                digit
            };
            sum += value;
            double = !double;
        } else if !c.is_whitespace() {
            return false;
        }
    }

    digits >= 2 && sum % 10 == 0
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyze_value() {
        let a = analyze(" 490154203237518 ");
        assert_eq!(a.input, "490154203237518");
        assert_eq!(a.sha256_base64, "HwtitfBfMF6SUciL4nyeUZRJ6ONKAKWewKU02F7Prwg=");
        assert_eq!(a.length, 15u32);
        assert_eq!(a.luhn_check, true);
    }

    #[test]
    fn base64_values() {
        assert_eq!(sha256_base64("abc"), "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0=");
        assert_eq!(sha256_base64("hello"), "LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ=");
    }
}
