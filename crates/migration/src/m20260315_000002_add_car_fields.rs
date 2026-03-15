use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Car::Table)
                    .add_column(text_null(Car::Description))
                    .add_column(boolean(Car::Disabled).default(false))
                    .take(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Car::Table)
                    .drop_column(Car::Description)
                    .drop_column(Car::Disabled)
                    .take(),
            )
            .await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
enum Car {
    Table,
    Description,
    Disabled,
}
