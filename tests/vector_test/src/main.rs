// Copyright 2026 The hex-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use hex::FromHexError;

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

// The numbers that stand for an error in the file.
fn numbers(error: &FromHexError) -> (usize, usize, usize) {
    match *error {
        FromHexError::InvalidHexCharacter { c, index } => (1, c as u32 as usize, index),
        FromHexError::OddLength => (2, 0, 0),
        FromHexError::InvalidStringLength => (3, 0, 0),
    }
}

fn array<const N: usize>(input: &[u8]) -> ((usize, usize, usize), Vec<u8>) {
    let result: Result<[u8; N], FromHexError> = hex::decode_to_array(input);
    match result {
        Ok(bytes) => {
            let mut list = Vec::new();
            list.extend_from_slice(&bytes);
            ((0, 0, 0), list)
        }
        Err(error) => (numbers(&error), Vec::new()),
    }
}

// What this library gives for a case.
fn answer(kind: u8, room: usize, input: &[u8]) -> ((usize, usize, usize), Vec<u8>) {
    let fine = (0, 0, 0);
    if kind == b'e' {
        return (fine, hex::encode(input).into_bytes());
    }
    if kind == b'u' {
        return (fine, hex::encode_upper(input).into_bytes());
    }
    if kind == b's' || kind == b't' {
        let mut slice: Vec<u8> = vec![170; room];
        let result = if kind == b's' {
            hex::encode_to_slice(input, &mut slice)
        } else {
            hex::decode_to_slice(input, &mut slice)
        };
        return match result {
            Ok(()) => (fine, slice),
            Err(error) => (numbers(&error), slice),
        };
    }
    if kind == b'a' {
        return match room {
            1 => array::<1>(input),
            4 => array::<4>(input),
            16 => array::<16>(input),
            32 => array::<32>(input),
            _ => array::<33>(input),
        };
    }
    match hex::decode(input) {
        Ok(bytes) => (fine, bytes),
        Err(error) => {
            let mut output = Vec::new();
            if kind == b'm' {
                output = format!("{}{:?}", error, error).into_bytes();
            }
            (numbers(&error), output)
        }
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (room, next) = number(&data, from + 2);
        let (input, next) = number(&data, next);
        let (status, next) = number(&data, next);
        let (c, next) = number(&data, next);
        let (place, next) = number(&data, next);
        let (output, start) = number(&data, next);
        let middle = start + input;
        let end = middle + output;
        let (error, list) = answer(kind, room, &data[start..middle]);
        if error == (status, c, place) && list.as_slice() == &data[middle..end] {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
