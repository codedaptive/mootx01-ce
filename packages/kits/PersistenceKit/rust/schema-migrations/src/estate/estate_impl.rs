use super::Estate;
use postgres::Client;

impl Estate<'_, '_> {
    pub(super) fn client(&mut self) -> &mut Client {
        match self {
            Self::Kit(turn) => turn.connection(),
            Self::Packed(client) => client,
        }
    }
}
