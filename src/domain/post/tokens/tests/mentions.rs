//! `@handle` mentions are tokens, so the body can open the profile they name.

use super::*;

fn mention(handle: &str, trailing: &str) -> BodyToken {
    BodyToken::Mention { handle: handle.to_string(), trailing: trailing.to_string() }
}

#[test]
fn a_mention_is_a_token_with_its_trailing_punctuation() {
    assert_eq!(tokenize_post_body("ask @sokrates, then"), vec![text("ask "), mention("@sokrates", ","), text(" then")]);
    assert_eq!(tokenize_post_body("@ada_l?"), vec![mention("@ada_l", "?")]);
}

#[test]
fn an_email_address_or_a_bare_sigil_is_plain_text() {
    assert_eq!(tokenize_post_body("mail a@b.org"), vec![text("mail a@b.org")]);
    assert_eq!(tokenize_post_body("at @ noon"), vec![text("at @ noon")]);
}

#[test]
fn a_mention_inside_bold_is_still_a_mention() {
    assert_eq!(tokenize_post_body("**@kant**"), vec![bold(vec![mention("@kant", "")])]);
}

#[test]
fn a_mention_alone_needs_rich_rendering() {
    assert!(has_rich_markup("thanks @ada"));
}
