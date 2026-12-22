//! Тесты к задачам урока 16.3.

use mio::Interest;

use super::*;

#[test]
fn interest_builds_masks() {
    assert_eq!(interest(true, false), Ok(Interest::READABLE));
    assert_eq!(interest(false, true), Ok(Interest::WRITABLE));
    let both = interest(true, true).expect("обе готовности");
    assert_eq!(both, Interest::READABLE.add(Interest::WRITABLE));
    assert_eq!(interest(false, false), Err(InterestError::Empty));
}

#[test]
fn flip_swaps_the_interests() {
    assert_eq!(flip(Interest::READABLE), Interest::WRITABLE);
    assert_eq!(flip(Interest::WRITABLE), Interest::READABLE);
    let both = Interest::READABLE.add(Interest::WRITABLE);
    assert_eq!(flip(both), both);
}

#[test]
fn drain_appends_until_would_block() {
    let reads = [
        Ok("при".as_bytes()),
        Ok("вет".as_bytes()),
        Err(std::io::Error::new(std::io::ErrorKind::WouldBlock, String::from("пора"))),
    ];
    let mut buffer = Vec::new();
    assert!(matches!(drain(&mut buffer, &reads), Ok(12)));
    assert_eq!(buffer, "привет".as_bytes());
}

#[test]
fn drain_propagates_real_errors() {
    let reads = [
        Ok("при".as_bytes()),
        Err(std::io::Error::new(std::io::ErrorKind::ConnectionAborted, String::from("уход"))),
    ];
    let mut buffer = Vec::new();
    assert!(drain(&mut buffer, &reads).is_err());
    let empty: [std::io::Result<&[u8]>; 0] = [];
    assert!(matches!(drain(&mut buffer, &empty), Ok(0)));
}

#[test]
fn needed_interest_depends_on_pending_bytes() {
    assert_eq!(needed_interest(0), Interest::READABLE);
    let expected = Interest::READABLE.add(Interest::WRITABLE);
    assert_eq!(needed_interest(37), expected);
}

#[test]
fn actions_cover_the_read_loop() {
    assert_eq!(action_for(&Ok(512)), Action::Continue);
    assert_eq!(action_for(&Ok(0)), Action::Stop);
    let would_block = std::io::Error::new(std::io::ErrorKind::WouldBlock, String::from("пора"));
    assert_eq!(action_for(&Err(would_block)), Action::Stop);
    let reset = std::io::Error::new(std::io::ErrorKind::ConnectionReset, String::from("уход"));
    assert_eq!(action_for(&Err(reset)), Action::Fail);
}
