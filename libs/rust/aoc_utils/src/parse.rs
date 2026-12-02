use std::str::FromStr;

/// Iterates over non-trailing-empty lines (preserving blank interior lines).
pub fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.trim_end_matches(['\r', '\n']).lines()
}

/// Splits input on blank lines (`\n\n` or `\r\n\r\n`).
pub fn blocks(input: &str) -> impl Iterator<Item = &str> {
    let trimmed = input.trim_matches(['\r', '\n']);
    let sep = if trimmed.contains("\r\n\r\n") {
        "\r\n\r\n"
    } else {
        "\n\n"
    };
    trimmed.split(sep).filter(|b| !b.is_empty())
}

/// Extracts all signed integers from arbitrary text.
/// A `'-'` starts a negative integer only when not immediately preceded by an ASCII digit
/// (so ranges like `"2-4"` extract `[2, 4]`, while `"x=-5, y=-12"` extracts `[-5, -12]`).
pub fn extract_ints<T: FromStr>(input: &str) -> Vec<T> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let neg = bytes[i] == b'-'
            && i + 1 < bytes.len()
            && bytes[i + 1].is_ascii_digit()
            && (i == 0 || !bytes[i - 1].is_ascii_digit());

        if neg || bytes[i].is_ascii_digit() {
            let start = i;
            if neg {
                i += 1;
            }
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if let Ok(val) = input[start..i].parse::<T>() {
                out.push(val);
            }
        } else {
            i += 1;
        }
    }
    out
}

/// Extracts all unsigned integers from arbitrary text (ignoring signs).
pub fn extract_uints<T: FromStr>(input: &str) -> Vec<T> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if let Ok(val) = input[start..i].parse::<T>() {
                out.push(val);
            }
        } else {
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_ints_and_ranges() {
        assert_eq!(extract_ints::<i64>("x=-5, y=12..18"), vec![-5, 12, 18]);
        assert_eq!(extract_ints::<i64>("2-4,6-8"), vec![2, 4, 6, 8]);
        assert_eq!(extract_uints::<u64>("a-5 b=10"), vec![5, 10]);
        assert_eq!(blocks("a\nb\n\nc\nd\n").collect::<Vec<_>>(), vec!["a\nb", "c\nd"]);
        assert_eq!(lines("1\n\n2\n").collect::<Vec<_>>(), vec!["1", "", "2"]);
        assert_eq!(lines("1\n2\n").collect::<Vec<_>>(), vec!["1", "2"]);
    }
}
