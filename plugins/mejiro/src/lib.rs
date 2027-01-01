//! Mejiro as a program of qlover.
//!
//! [`logic`] answers the requests of qlover with the Mejiro engine, and this module passes them as
//! JSON through the memory of the WebAssembly module.

pub mod logic;

use std::cell::RefCell;

use serde::{Serialize, de::DeserializeOwned};

thread_local! {
    /// Request, whose room `qlover_alloc` returns.
    static REQUEST: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// Last reply, which qlover reads after the call.
    static REPLY: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Version of the interface of qlover.
#[unsafe(no_mangle)]
pub extern "C" fn qlover_abi() -> i32 {
    2
}

/// Returns room for a request.
#[unsafe(no_mangle)]
pub extern "C" fn qlover_alloc(size: i32) -> i32 {
    REQUEST.with_borrow_mut(|request| {
        request.clear();
        request.resize(usize::try_from(size).unwrap_or(0), 0);
        request.as_mut_ptr() as usize as i32
    })
}

/// Answers the request in the room that `qlover_alloc` returned.
fn answer<Q: DeserializeOwned, A: Serialize>(function: impl Fn(Q) -> A) -> i64 {
    let request = REQUEST.take();
    let answer = serde_json::from_slice(&request).ok().map(function);
    let reply = serde_json::to_vec(&answer).unwrap_or_default();
    REPLY.with_borrow_mut(|last| {
        *last = reply;
        ((last.as_ptr() as usize as i64) << 32) | last.len() as i64
    })
}

/// Translates a stroke.
#[unsafe(no_mangle)]
pub extern "C" fn qlover_translate(_at: i32, _size: i32) -> i64 {
    answer(|request| logic::translate(&request))
}

/// Turns kana into the keys for an input method.
#[unsafe(no_mangle)]
pub extern "C" fn qlover_render(_at: i32, _size: i32) -> i64 {
    answer(|request| logic::render(&request))
}
