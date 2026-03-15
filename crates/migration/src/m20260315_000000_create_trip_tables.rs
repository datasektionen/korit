use extension::postgres::Type;
use sea_orm::{DatabaseBackend, EnumIter, Iterable};
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let is_postgres = matches!(manager.get_database_backend(), DatabaseBackend::Postgres);

        // Create enums for postgres
        if is_postgres {
            manager
                .create_type(
                    Type::create()
                        .as_enum(TripStatus)
                        .values(TripStatusVariants::iter())
                        .to_owned(),
                )
                .await?;

            manager
                .create_type(
                    Type::create()
                        .as_enum(TripType)
                        .values(TripTypeVariants::iter())
                        .to_owned(),
                )
                .await?;
        }

        // Create Trip table
        manager
            .create_table(
                Table::create()
                    .table(Trip::Table)
                    .if_not_exists()
                    .col(uuid(Trip::Id).primary_key())
                    .col(string_null(Trip::OwnerId))
                    .col(string(Trip::DriverKthId))
                    .col(enumeration(
                        Trip::TripType,
                        TripType,
                        TripTypeVariants::iter(),
                    ))
                    .col(enumeration(
                        Trip::Status,
                        TripStatus,
                        TripStatusVariants::iter(),
                    ))
                    .col(timestamp(Trip::CreatedAt))
                    .col(timestamp_null(Trip::SubmittedAt))
                    .take(),
            )
            .await?;

        // Create Stop table
        manager
            .create_table(
                Table::create()
                    .table(Stop::Table)
                    .if_not_exists()
                    .col(uuid(Stop::Id).primary_key())
                    .col(uuid(Stop::TripId))
                    .col(integer(Stop::Sequence))
                    .col(integer(Stop::Odometer))
                    .col(string(Stop::Location))
                    .col(string(Stop::Reason))
                    .col(string_null(Stop::OtherNotes))
                    .col(timestamp(Stop::CreatedAt))
                    .col(timestamp_null(Stop::UpdatedAt))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-stop-trip")
                            .from(Stop::Table, Stop::TripId)
                            .to(Trip::Table, Trip::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .take(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let is_postgres = matches!(manager.get_database_backend(), DatabaseBackend::Postgres);

        manager
            .drop_table(Table::drop().table(Stop::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Trip::Table).to_owned())
            .await?;

        if is_postgres {
            manager
                .drop_type(Type::drop().name(TripStatus).to_owned())
                .await?;
            manager
                .drop_type(Type::drop().name(TripType).to_owned())
                .await?;
        }

        Ok(())
    }
}

#[derive(DeriveIden)]
enum Trip {
    Table,
    Id,
    OwnerId,
    DriverKthId,
    TripType,
    Status,
    CreatedAt,
    SubmittedAt,
}

#[derive(DeriveIden)]
enum Stop {
    Table,
    Id,
    TripId,
    Sequence,
    Odometer,
    Location,
    Reason,
    OtherNotes,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
struct TripType;

#[derive(DeriveIden, EnumIter)]
enum TripTypeVariants {
    #[sea_orm(string_value = "private")]
    Private,
    #[sea_orm(string_value = "chapter")]
    Chapter,
}

#[derive(DeriveIden)]
struct TripStatus;

#[derive(DeriveIden, EnumIter)]
enum TripStatusVariants {
    #[sea_orm(string_value = "active")]
    Active,
    #[sea_orm(string_value = "submitted")]
    Submitted,
}
