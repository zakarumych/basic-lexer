#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod buffer;
mod lex;
mod stream;

pub use self::{
    lex::{
        Comment, Delimiter, Group, Ident, LexError, LexErrorKind, Literal, Punct, Token,
        TokenStream,
    },
    stream::{Span, Stream},
};
