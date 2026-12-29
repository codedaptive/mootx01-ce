mod estate_impl;
mod impl_ladder_for_estate;

use persistence_kit::schema_migrations_seam::PostgresSchemaWrite;
use postgres::Client;

pub(crate) enum Estate<'a, 'b> {
    Kit(&'a mut PostgresSchemaWrite<'b>),
    Packed(&'a mut Client),
}
