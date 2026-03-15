use common::dtos::{CarDto, CreateCarDto, FuelTypeDto, UpdateCarDto};
use rocket::{http::Status, response::status::Created, serde::json::Json};
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use uuid::Uuid;
use sea_orm_rocket::Connection;

use crate::{
    auth::Session,
    error::AppError,
    pool::Db,
};

/// Create a new car (admin only)
#[post("/admin/car", format = "json", data = "<car>")]
pub async fn create_car(
    _session: Session,
    conn: Connection<'_, Db>,
    car: Json<CreateCarDto>,
) -> Result<Created<Json<CarDto>>, AppError> {
    let db = conn.into_inner();

    let car_id = Uuid::new_v4();

    entity::car::ActiveModel {
        id: Set(car_id),
        car_name: Set(car.car_name.clone()),
        car_plate: Set(car.car_plate.clone()),
        fuel_type: Set(FuelTypeDto::into(car.fuel_type)),
        minimum_odometer: Set(car.minimum_odometer),
        maximum_odometer: Set(car.maximum_odometer),
        description: Set(car.description.clone()),
        disabled: Set(false),
        created_at: Set(chrono::Utc::now().naive_utc()),
        updated_at: Set(None),
    }
    .insert(db)
    .await?;

    let car_dto = CarDto {
        id: car_id.to_string(),
        car_name: car.car_name.clone(),
        car_plate: car.car_plate.clone(),
        fuel_type: car.fuel_type,
        minimum_odometer: car.minimum_odometer,
        maximum_odometer: car.maximum_odometer,
        description: car.description.clone(),
        disabled: false,
        created_at: chrono::Utc::now(),
        updated_at: None,
    };

    Ok(Created::new(format!("/api/admin/car/{}", car_id.to_string())).body(Json(car_dto)))
}

/// Get a single car
#[get("/admin/car/<car_id>")]
pub async fn get_car(
    _session: Session,
    conn: Connection<'_, Db>,
    car_id: String,
) -> Result<Json<CarDto>, AppError> {
    let db = conn.into_inner();
    let car_uuid = Uuid::parse_str(&car_id).map_err(|_| AppError::TripNotFound)?;

    let car = entity::car::Entity::find_by_id(car_uuid)
        .one(db)
        .await?
        .ok_or(AppError::TripNotFound)?;

    Ok(Json(CarDto {
        id: car.id.to_string(),
        car_name: car.car_name,
        car_plate: car.car_plate,
        fuel_type: FuelTypeDto::from(car.fuel_type),
        minimum_odometer: car.minimum_odometer,
        maximum_odometer: car.maximum_odometer,
        description: car.description,
        disabled: car.disabled,
        created_at: chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
            car.created_at,
            chrono::Utc,
        ),
        updated_at: car.updated_at.map(|d| {
            chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(d, chrono::Utc)
        }),
    }))
}

/// List all cars
#[get("/admin/cars")]
pub async fn list_cars(
    _session: Session,
    conn: Connection<'_, Db>,
) -> Result<Json<Vec<CarDto>>, AppError> {
    let db = conn.into_inner();

    let cars = entity::car::Entity::find().all(db).await?;

    let car_dtos = cars
        .into_iter()
        .map(|car| CarDto {
            id: car.id.to_string(),
            car_name: car.car_name,
            car_plate: car.car_plate,
            fuel_type: FuelTypeDto::from(car.fuel_type),
            minimum_odometer: car.minimum_odometer,
            maximum_odometer: car.maximum_odometer,
            description: car.description,
            disabled: car.disabled,
            created_at: chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                car.created_at,
                chrono::Utc,
            ),
            updated_at: car.updated_at.map(|d| {
                chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(d, chrono::Utc)
            }),
        })
        .collect();

    Ok(Json(car_dtos))
}

/// Update a car
#[put("/admin/car/<car_id>", format = "json", data = "<update>")]
pub async fn update_car(
    _session: Session,
    conn: Connection<'_, Db>,
    car_id: String,
    update: Json<UpdateCarDto>,
) -> Result<Status, AppError> {
    let db = conn.into_inner();
    let car_uuid = Uuid::parse_str(&car_id).map_err(|_| AppError::TripNotFound)?;

    let car = entity::car::Entity::find_by_id(car_uuid)
        .one(db)
        .await?
        .ok_or(AppError::TripNotFound)?;

    let mut active_model: entity::car::ActiveModel = car.into();

    if let Some(car_name) = &update.car_name {
        active_model.car_name = Set(car_name.clone());
    }

    if let Some(car_plate) = &update.car_plate {
        active_model.car_plate = Set(car_plate.clone());
    }

    if let Some(fuel_type) = update.fuel_type {
        active_model.fuel_type = Set(FuelTypeDto::into(fuel_type));
    }

    if let Some(minimum_odometer) = update.minimum_odometer {
        active_model.minimum_odometer = Set(Some(minimum_odometer));
    }

    if let Some(maximum_odometer) = update.maximum_odometer {
        active_model.maximum_odometer = Set(Some(maximum_odometer));
    }

    if let Some(description) = &update.description {
        active_model.description = Set(Some(description.clone()));
    }

    if let Some(disabled) = update.disabled {
        active_model.disabled = Set(disabled);
    }

    active_model.updated_at = Set(Some(chrono::Utc::now().naive_utc()));

    active_model.update(db).await?;

    Ok(Status::NoContent)
}

/// Delete a car
#[delete("/admin/car/<car_id>")]
pub async fn delete_car(
    _session: Session,
    conn: Connection<'_, Db>,
    car_id: String,
) -> Result<Status, AppError> {
    let db = conn.into_inner();
    let car_uuid = Uuid::parse_str(&car_id).map_err(|_| AppError::TripNotFound)?;

    entity::car::Entity::delete_by_id(car_uuid)
        .exec(db)
        .await?;

    Ok(Status::NoContent)
}
