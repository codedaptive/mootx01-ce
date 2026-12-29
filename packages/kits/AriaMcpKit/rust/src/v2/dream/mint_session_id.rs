use uuid::Uuid;

/// Mints one dream session id: a fresh random UUID in the lowercase
/// hyphenated 8-4-4-4-12 form. Called once per `moot_dream`
/// admission, so the start and end markers of one cycle share an id
/// and the next cycle's markers do not.
pub fn mint_session_id() -> String {
    Uuid::new_v4().hyphenated().to_string()
}
