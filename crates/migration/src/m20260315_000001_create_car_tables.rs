use extension::postgres::Type;
use sea_orm::{DatabaseBackend, EnumIter, Iterable};
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let is_postgres = matches!(manager.get_database_backend(), DatabaseBackend::Postgres);

        // Create enum for postgres
        if is_postgres {
            manager
                .create_type(
                    Type::create()
                        .as_enum(FuelType)
                        .values(FuelTypeVariants::iter())
                        .to_owned(),
                )
                .await?;
        }

        // Create Car table
        manager
            .create_table(
                Table::create()
                    .table(Car::Table)
                    .if_not_exists()
                    .col(uuid(Car::Id).primary_key())
                    .col(string(Car::CarName))
                    .col(string(Car::CarPlate))
                    .col(enumeration(Car::FuelType, FuelType, FuelTypeVariants::iter()))
                    .col(integer_null(Car::MinimumOdometer))
                    .col(integer_null(Car::MaximumOdometer))
                    .col(timestamp(Car::CreatedAt))
                    .col(timestamp_null(Car::UpdatedAt))
                    .take(),
            )
            .await?;

        // Add car_id foreign key to trip table
        manager
            .alter_table(
                Table::alter()
                    .table(Trip::Table)
                    .add_column(uuid_null(Trip::CarId))
                    .take(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk-trip-car")
                    .from(Trip::Table, Trip::CarId)
                    .to(Car::Table, Car::Id)
                    .on_delete(ForeignKeyAction::SetNull)
                    .on_update(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let is_postgres = matches!(manager.get_database_backend(), DatabaseBackend::Postgres);

        manager
            .drop_foreign_key(
                ForeignKey::drop()
                    .name("fk-trip-car")
                    .table(Trip::Table)
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(Trip::Table)
                    .drop_column(Trip::CarId)
                    .take(),
            )
            .await?;

        manager
            .drop_table(Table::drop().table(Car::Table).to_owned())
            .await?;

        if is_postgres {
            manager
                .drop_type(Type::drop().name(FuelType).to_owned())
                .await?;
        }

        Ok(())
    }
}

#[derive(DeriveIden)]
enum Car {
    Table,
    Id,
    CarName,
    CarPlate,
    FuelType,
    MinimumOdometer,
    MaximumOdometer,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Trip {
    Table,
    CarId,
}

#[derive(DeriveIden)]
struct FuelType;

#[derive(DeriveIden, EnumIter)]
enum FuelTypeVariants {
    #[sea_orm(string_value = "petrol")]
    Petrol,
    #[sea_orm(string_value = "diesel")]
    Diesel,
    #[sea_orm(string_value = "electric")]
    Electric,
    #[sea_orm(string_value = "hybrid")]
    Hybrid,
}
