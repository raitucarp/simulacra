//! The words of the bench, from the locale files: node, family, shelf, socket, setting,
//! option, statistic, refusal and problem names.

use crate::domain::alchemy::{Family, Label, NodeKind, Problem, Refusal, Shelf, SocketType};
use rust_i18n::t;

pub fn node_name(kind: NodeKind) -> String {
    t!(format!("alchemy.node.{}.name", kind.key())).to_string()
}

pub fn node_hint(kind: NodeKind) -> String {
    t!(format!("alchemy.node.{}.hint", kind.key())).to_string()
}

pub fn family_name(family: Family) -> String {
    t!(format!("alchemy.family.{}", family.key())).to_string()
}

pub fn shelf_name(shelf: Shelf) -> String {
    t!(format!("alchemy.shelf.{}", shelf.key())).to_string()
}

pub fn port_name(key: &str) -> String {
    t!(format!("alchemy.port.{key}")).to_string()
}

pub fn socket_name(ty: SocketType) -> String {
    t!(format!("alchemy.socket.{}", ty.key())).to_string()
}

pub fn param_name(key: &str) -> String {
    t!(format!("alchemy.param.{key}")).to_string()
}

pub fn option_name(option: &str) -> String {
    t!(format!("alchemy.option.{option}")).to_string()
}

/// A statistic's name, or the term itself.
pub fn metric_label(label: &Label) -> String {
    match label {
        Label::Stat(key) => t!(format!("alchemy.metric.{key}")).to_string(),
        Label::Term(term) => term.clone(),
    }
}

pub fn refusal(reason: Refusal) -> String {
    t!(format!("alchemy.refusal.{}", reason.key())).to_string()
}

pub fn problem(problem: Problem) -> String {
    t!(format!("alchemy.problem.{}", problem.key())).to_string()
}

pub fn tr(key: &str) -> String {
    t!(key).to_string()
}
