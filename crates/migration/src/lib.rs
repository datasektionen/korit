pub use sea_orm_migration::prelude::*;

mod m20250206_144027_create_slides_tables;
mod m20250213_173223_add_published_slide_group;
mod m20260315_000000_create_trip_tables;
mod m20260315_000001_create_car_tables;
mod m20260315_000002_add_car_fields;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20250206_144027_create_slides_tables::Migration),
            Box::new(m20250213_173223_add_published_slide_group::Migration),
            Box::new(m20260315_000000_create_trip_tables::Migration),
            Box::new(m20260315_000001_create_car_tables::Migration),
            Box::new(m20260315_000002_add_car_fields::Migration),
        ]
    }
}
