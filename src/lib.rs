//! `pub_source` provides the [`make_public!`] procedural macro, which rewrites a block
//! of Rust source code so that all top level items become public.
//!
//! This macro parses the input as a full [`syn::File`] and rewrites the following kinds
//! of items to `pub`:
//!
//! - functions
//! - structs and all of their fields
//! - enums
//! - type aliases
//! - constants and statics
//! - traits
//! - modules (recursively)
//! - impl blocks (functions, consts, type items inside them)
//! - unions
//!
//! Non-items such as `use`, macros, or foreign modules are left unchanged.
//!
//! This crate is also, `unwrap`, `expect`, and `panic!()` deny use.
//!
//! ## Use case
//!
//! This was originally written to be injected around user-submitted code in a code runner
//! so that unit tests could access everything the user wrote. There may be other uses but
//! I'm not quite sure what they might be yet.
//!
//! ## Feature Flags
//!
//! This crate provides two feature flags:
//!
//! - `std` - used for enabling stdlib support, enabled by default
//! - `unstable` - used for enabling unstable features (trait aliases, impl-associated types) on nightly compilers that are using these features
//!
//! ## Example
//!
//! Input:
//!
//! ```rust
//! pub_source::make_public! {
//!     fn hidden() {}
//!
//!     struct Thing {
//!         a: u32,
//!         b: String,
//!     }
//!
//!     impl Thing {
//!         fn show(&self) {
//!             println!("{}", self.b);
//!         }
//!     }
//! }
//! ```
//!
//! Expands to code equivalent to:
//!
//! ```rust
//! pub fn hidden() {}
//!
//! pub struct Thing {
//!     pub a: u32,
//!     pub b: String,
//! }
//!
//! impl Thing {
//!     pub fn show(&self) {
//!         println!("{}", self.b);
//!     }
//! }
//! ```

#![cfg_attr(not(feature = "std"), no_std)]
use proc_macro::TokenStream;
use quote::quote;
use syn::{File, Token, fold::Fold, parse_macro_input, spanned::Spanned};

struct MakePublic;

impl Fold for MakePublic {
    fn fold_visibility(&mut self, i: syn::Visibility) -> syn::Visibility {
        syn::Visibility::Public(Token![pub](i.span()))
    }
}

/// Recursively makes all top level items in a source public.
///
/// Accepts a block of Rust code and makes it so that:
///
/// - Functions become `pub fn`
/// - Structs become `pub struct`, and all of their fields become public
/// - Enums, types, traits (and trait aliases if the `unstable` feature is enabled), unions, statics, and constants become `pub`
/// - Modules become `pub mod` and everything underneath them recursively becomes `pub`
/// - `impl` blocks have all inner items made public (`fn`, `const`, `type`), unless implementing a
///   trait
/// - `impl`-associated types are made `pub` if the `unstable` feature is enabled
///
///
/// # Example
///
/// ```rust
/// pub_source::make_public! {
///     fn test() {}
///
///     struct Thing {
///         field1: u64,
///         field2: String,
///     }
///
///     impl Thing {
///         fn fancy(&self) {
///             let _ = self.field1;
///         }
///     }
/// }
/// ```
///
/// Expands to:
///
/// ```rust
/// pub fn test() {}
///
/// pub struct Thing {
///     pub field1: u64,
///     pub field2: String,
/// }
///
/// impl Thing {
///     pub fn fancy(&self) {
///         let _ = self.field1;
///     }
/// }
/// ```
#[proc_macro]
pub fn make_public(input: TokenStream) -> TokenStream {
    let mut ast = parse_macro_input!(input as File);
    ast.items = ast
        .items
        .into_iter()
        .map(|i| MakePublic.fold_item(i))
        .collect();
    quote! { #ast }.into()
}
