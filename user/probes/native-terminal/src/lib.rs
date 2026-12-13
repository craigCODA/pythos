#![no_std]

use pythos_shared::native_terminal::{LINE_LEN, Reply};

pub fn interpret(line: &[u8; LINE_LEN]) -> Reply {
    let end = line.iter().position(|&byte| byte == 0).unwrap_or(LINE_LEN);
    let (mut request, padding) = line.split_at(end);
    if padding.iter().any(|&byte| byte != 0) {
        return Reply::Unknown;
    }
    while let [b' ', rest @ ..] = request {
        request = rest;
    }
    while let [rest @ .., b' '] = request {
        request = rest;
    }
    match request {
        b"help" => Reply::Help,
        b"status" => Reply::Status,
        _ => Reply::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn padded(bytes: &[u8]) -> [u8; LINE_LEN] {
        let mut line = [0; LINE_LEN];
        line[..bytes.len()].copy_from_slice(bytes);
        line
    }

    #[test]
    fn recognizes_only_the_exact_lowercase_requests() {
        assert_eq!(interpret(&padded(b"help")), Reply::Help);
        assert_eq!(interpret(&padded(b" status ")), Reply::Status);
        for unknown in [b"".as_slice(), b"Help", b"help me", b"\thelp", b"help\xFF"] {
            assert_eq!(interpret(&padded(unknown)), Reply::Unknown);
        }
    }

    #[test]
    fn checks_every_byte_of_the_fixed_input() {
        let mut line = [b' '; LINE_LEN];
        line[LINE_LEN - 4..].copy_from_slice(b"help");
        assert_eq!(interpret(&line), Reply::Help);

        let mut line = padded(b"status");
        line[LINE_LEN - 1] = b' ';
        assert_eq!(interpret(&line), Reply::Unknown);
    }
}
