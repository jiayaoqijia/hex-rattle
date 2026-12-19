// Copyright 2026 The hex-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `hex` 0.4.3.
//!
//! A case is a line `KIND ROOM INPUT STATUS CHARACTER PLACE OUTPUT`, with all numbers in base 10. INPUT and OUTPUT are
//! numbers of bytes: those of the input follow the line, then those of the output, and then a line break. The kinds
//! are:
//!
//! - `e` and `u`: `encode` and `encode_upper`
//! - `s`: `encode_to_slice`, with a slice of ROOM bytes that are all 170. The output is what the slice holds then.
//! - `d`: `decode`
//! - `t`: `decode_to_slice`, with a slice as above
//! - `a`: `<[u8; ROOM]>::from_hex`
//! - `m`: `decode`, where the output is the error's text, and then what `{:?}` gives for it
//!
//! STATUS is 0 for `Ok`, 1 for `InvalidHexCharacter`, 2 for `OddLength` and 3 for `InvalidStringLength`.

use hex::{FromHex, FromHexError};
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    /// Digits in lower case, in upper case, or in both.
    fn digits(&mut self, len: usize) -> Vec<u8> {
        let case = self.below(3);
        (0..len)
            .map(|_| {
                let is_upper = case == 1 || case == 2 && self.below(2) == 0;
                let v = self.below(16);
                if is_upper { b"0123456789ABCDEF"[v] } else { b"0123456789abcdef"[v] }
            })
            .collect()
    }

    /// A character that isn't a digit, and often one that is close to those that are.
    fn bad(&mut self) -> u8 {
        loop {
            let close = b"/:@G`g\0 \x10\x19\x80\xb0\xc1\xe1\xff";
            let c = if self.below(2) == 0 { close[self.below(close.len())] } else { self.next() as u8 };
            if !c.is_ascii_hexdigit() {
                return c;
            }
        }
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
}

impl Cases {
    fn case(&mut self, kind: char, room: usize, input: &[u8], error: Option<FromHexError>, output: &[u8]) {
        let (status, c, place) = match error {
            None => (0, 0, 0),
            Some(FromHexError::InvalidHexCharacter { c, index }) => (1, c as u32, index),
            Some(FromHexError::OddLength) => (2, 0, 0),
            Some(FromHexError::InvalidStringLength) => (3, 0, 0),
        };
        let (from, to) = (input.len(), output.len());
        writeln!(self.out, "{kind} {room} {from} {status} {c} {place} {to}").unwrap();
        self.out.write_all(input).unwrap();
        self.out.write_all(output).unwrap();
        self.out.write_all(b"\n").unwrap();
    }

    fn encoding(&mut self, bytes: &[u8], rooms: &[usize]) {
        self.case('e', 0, bytes, None, hex::encode(bytes).as_bytes());
        self.case('u', 0, bytes, None, hex::encode_upper(bytes).as_bytes());
        for &room in rooms {
            let mut slice = vec![170; room];
            let error = hex::encode_to_slice(bytes, &mut slice).err();
            self.case('s', room, bytes, error, &slice);
        }
    }

    fn decoding(&mut self, text: &[u8], rooms: &[usize]) {
        let result = hex::decode(text);
        if let Err(error) = result {
            self.case('m', 0, text, Some(error), format!("{error}{error:?}").as_bytes());
        }
        self.case('d', 0, text, result.clone().err(), &result.unwrap_or_default());
        for &room in rooms {
            let mut slice = vec![170; room];
            let error = hex::decode_to_slice(text, &mut slice).err();
            self.case('t', room, text, error, &slice);
        }
        self.array::<1>(text);
        self.array::<4>(text);
        self.array::<16>(text);
        self.array::<32>(text);
        self.array::<33>(text);
    }

    fn array<const N: usize>(&mut self, text: &[u8])
    where
        [u8; N]: FromHex<Error = FromHexError>,
    {
        // A few of wrong sizes are enough.
        if text.len() / 2 == N || text.len() < 4 {
            let result = <[u8; N]>::from_hex(text);
            self.case('a', N, text, result.err(), &result.map(|it| it.to_vec()).unwrap_or_default());
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()) };
    let mut random = Random { state: 20261220 };

    // Each byte alone, and each character in each half of a pair: alone, and at some place of a longer text
    for c in 0..=255 {
        cases.encoding(&[c], &[0, 1, 2, 3]);
        cases.decoding(&[c, b'7'], &[0, 1, 2]);
        cases.decoding(&[b'7', c], &[1]);
        for place in 0..70 {
            let mut text = random.digits(70);
            text[place] = c;
            cases.decoding(&text, &[35]);
        }
    }

    for len in (0..=130).chain([1000, 4097, 1 << 16, (1 << 17) + 7]) {
        for _ in 0..4 {
            let bytes = random.bytes(len);
            cases.encoding(&bytes, &[2 * len, len, 2 * len + 1, 2 * len + 2, (2 * len).saturating_sub(1)]);
            let text = random.digits(len);
            cases.decoding(&text, &[len / 2, len / 2 + 1, (len / 2).saturating_sub(1), len, 0]);
        }
    }

    // Up to four bad characters, at places of which the first has to be found
    for len in 1..=300 {
        for count in [1, 1, 1, 2, 4] {
            let mut text = random.digits(len);
            for _ in 0..count {
                text[random.below(len)] = random.bad();
            }
            cases.decoding(&text, &[len / 2, len]);
        }
    }

    for _ in 0..300 {
        let len = random.below(80);
        let text = random.bytes(len);
        cases.decoding(&text, &[len / 2]);
    }
    for text in ["", "é", "0é", "日本", "６６", "0x10", " 00", "00 ", "0 0", "-1", "+1"] {
        cases.decoding(text.as_bytes(), &[text.len() / 2]);
    }
}
