//! Catalogo: architettura esagonale di livello 1, con una sezione DDD + CQS.
//!
//! Regola di dipendenza: `domain` non importa altri moduli, `application` importa solo `domain`,
//! `adapter` importa entrambi, `config` compone il tutto.

pub mod adapter;
pub mod application;
pub mod config;
pub mod domain;
