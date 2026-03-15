use common::dtos::{
    CreateStopDto, CreateTripDto, StopDto, TripDto, TripStatusDto, TripTypeDto, UpdateStopDto,
    UpdateTripDto,
};
use rocket::{http::Status, response::status::Created, serde::json::Json};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set,
};
use uuid::Uuid;
use sea_orm_rocket::Connection;

use crate::{
    auth::Session,
    error::AppError,
    pool::Db,
};

// =============================================================================
// TRIP ROUTES
// =============================================================================

/// Create a new trip
#[post("/trip", format = "json", data = "<trip>")]
pub async fn create_trip(
    session: Option<Session>,
    conn: Connection<'_, Db>,
    trip: Json<CreateTripDto>,
) -> Result<Created<Json<TripDto>>, AppError> {
    let db = conn.into_inner();

    let trip_id = Uuid::new_v4();
    let owner_id = session.map(|s| s.username);
    let car_id = trip.car_id.as_ref().map(|id| Uuid::parse_str(id)).transpose()
        .map_err(|_| AppError::TripNotFound)?;

    entity::trip::ActiveModel {
        id: Set(trip_id),
        owner_id: Set(owner_id.clone()),
        driver_kth_id: Set(trip.driver_kth_id.clone()),
        trip_type: Set(TripTypeDto::into(trip.trip_type)),
        status: Set(entity::trip::TripStatus::Active),
        car_id: Set(car_id),
        created_at: Set(chrono::Utc::now().naive_utc()),
        submitted_at: Set(None),
    }
    .insert(db)
    .await?;

    let trip_dto = TripDto {
        id: trip_id.to_string(),
        owner_id,
        driver_kth_id: trip.driver_kth_id.clone(),
        trip_type: trip.trip_type,
        status: TripStatusDto::Active,
        car_id: trip.car_id.clone(),
        created_at: chrono::Utc::now(),
        submitted_at: None,
        stops: vec![],
    };

    Ok(Created::new(format!("/api/trip/{}", trip_id.to_string())).body(Json(trip_dto)))
}

/// Get a single trip with all its stops
#[get("/trip/<trip_id>")]
pub async fn get_trip(
    session: Option<Session>,
    conn: Connection<'_, Db>,
    trip_id: String,
) -> Result<Json<TripDto>, AppError> {
    let db = conn.into_inner();
    let trip_uuid = Uuid::parse_str(&trip_id).map_err(|_| AppError::TripNotFound)?;

    let trip = entity::trip::Entity::find_by_id(trip_uuid)
        .one(db)
        .await?
        .ok_or(AppError::TripNotFound)?;

    // Check ownership (user can see their own trips or trips from localStorage are public)
    if let Some(session) = session {
        if trip.owner_id.as_ref() != Some(&session.username) {
            return Err(AppError::Unauthorized);
        }
    }

    let stops = entity::stop::Entity::find()
        .filter(entity::stop::Column::TripId.eq(trip_uuid))
        .all(db)
        .await?;

    let stops = stops
        .into_iter()
        .map(|stop| StopDto {
            id: stop.id.to_string(),
            trip_id: stop.trip_id.to_string(),
            sequence: stop.sequence,
            odometer: stop.odometer,
            location: stop.location,
            reason: stop.reason,
            other_notes: stop.other_notes,
            created_at: chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                stop.created_at,
                chrono::Utc,
            ),
            updated_at: stop
                .updated_at
                .map(|d| chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(d, chrono::Utc)),
        })
        .collect();

    Ok(Json(TripDto {
        id: trip.id.to_string(),
        owner_id: trip.owner_id,
        driver_kth_id: trip.driver_kth_id,
        trip_type: TripTypeDto::from(trip.trip_type),
        status: TripStatusDto::from(trip.status),
        car_id: trip.car_id.map(|id| id.to_string()),
        created_at: chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
            trip.created_at,
            chrono::Utc,
        ),
        submitted_at: trip.submitted_at.map(|d| {
            chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(d, chrono::Utc)
        }),
        stops,
    }))
}

/// Update trip metadata (driver_id, trip_type) - cannot update submitted trips
#[put("/trip/<trip_id>", format = "json", data = "<update>")]
pub async fn update_trip(
    session: Option<Session>,
    conn: Connection<'_, Db>,
    trip_id: String,
    update: Json<UpdateTripDto>,
) -> Result<Status, AppError> {
    let db = conn.into_inner();
    let trip_uuid = Uuid::parse_str(&trip_id).map_err(|_| AppError::TripNotFound)?;

    let trip = entity::trip::Entity::find_by_id(trip_uuid)
        .one(db)
        .await?
        .ok_or(AppError::TripNotFound)?;

    // Check ownership
    if let Some(session) = session {
        if trip.owner_id.as_ref() != Some(&session.username) {
            return Err(AppError::Unauthorized);
        }
    }

    // Cannot edit submitted trips
    if trip.status == entity::trip::TripStatus::Submitted {
        return Err(AppError::TripSubmitted);
    }

    let mut active_model: entity::trip::ActiveModel = trip.into();

    if let Some(driver_kth_id) = &update.driver_kth_id {
        active_model.driver_kth_id = Set(driver_kth_id.clone());
    }

    if let Some(trip_type) = update.trip_type {
        active_model.trip_type = Set(TripTypeDto::into(trip_type));
    }

    if let Some(car_id) = &update.car_id {
        let car_uuid = Uuid::parse_str(car_id).map_err(|_| AppError::TripNotFound)?;
        active_model.car_id = Set(Some(car_uuid));
    }

    active_model.update(db).await?;

    Ok(Status::NoContent)
}

/// Submit a trip (locks it from further editing)
#[post("/trip/<trip_id>/submit")]
pub async fn submit_trip(
    session: Option<Session>,
    conn: Connection<'_, Db>,
    trip_id: String,
) -> Result<Status, AppError> {
    let db = conn.into_inner();
    let trip_uuid = Uuid::parse_str(&trip_id).map_err(|_| AppError::TripNotFound)?;

    let trip = entity::trip::Entity::find_by_id(trip_uuid)
        .one(db)
        .await?
        .ok_or(AppError::TripNotFound)?;

    // Check ownership
    if let Some(session) = session {
        if trip.owner_id.as_ref() != Some(&session.username) {
            return Err(AppError::Unauthorized);
        }
    }

    if trip.status == entity::trip::TripStatus::Submitted {
        return Err(AppError::TripSubmitted);
    }

    // Validate odometer is in increasing order
    let stops = entity::stop::Entity::find()
        .filter(entity::stop::Column::TripId.eq(trip_uuid))
        .all(db)
        .await?;

    let mut sorted_stops = stops.clone();
    sorted_stops.sort_by_key(|s| s.sequence);

    for window in sorted_stops.windows(2) {
        if window[0].odometer >= window[1].odometer {
            return Err(AppError::OdometerNotIncreasing);
        }
    }

    // Validate car odometer constraints if car is selected
    if let Some(car_id) = trip.car_id {
        let car = entity::car::Entity::find_by_id(car_id)
            .one(db)
            .await?
            .ok_or(AppError::TripNotFound)?;

        for stop in &sorted_stops {
            if let Some(min_odometer) = car.minimum_odometer {
                if stop.odometer < min_odometer {
                    return Err(AppError::OdometerNotIncreasing); // Reusing error, could be more specific
                }
            }
            if let Some(max_odometer) = car.maximum_odometer {
                if stop.odometer > max_odometer {
                    return Err(AppError::OdometerNotIncreasing); // Reusing error, could be more specific
                }
            }
        }
    }

    entity::trip::ActiveModel {
        id: Set(trip_uuid),
        status: Set(entity::trip::TripStatus::Submitted),
        submitted_at: Set(Some(chrono::Utc::now().naive_utc())),
        ..Default::default()
    }
    .update(db)
    .await?;

    Ok(Status::NoContent)
}

/// Delete a trip (only if active)
#[delete("/trip/<trip_id>")]
pub async fn delete_trip(
    session: Option<Session>,
    conn: Connection<'_, Db>,
    trip_id: String,
) -> Result<Status, AppError> {
    let db = conn.into_inner();
    let trip_uuid = Uuid::parse_str(&trip_id).map_err(|_| AppError::TripNotFound)?;

    let trip = entity::trip::Entity::find_by_id(trip_uuid)
        .one(db)
        .await?
        .ok_or(AppError::TripNotFound)?;

    // Check ownership
    if let Some(session) = session {
        if trip.owner_id.as_ref() != Some(&session.username) {
            return Err(AppError::Unauthorized);
        }
    }

    // Cannot delete submitted trips
    if trip.status == entity::trip::TripStatus::Submitted {
        return Err(AppError::TripSubmitted);
    }

    entity::trip::Entity::delete_by_id(trip_uuid)
        .exec(db)
        .await?;

    Ok(Status::NoContent)
}

/// Get user's trips (owned trips if logged in)
#[get("/trips")]
pub async fn list_user_trips(
    session: Option<Session>,
    conn: Connection<'_, Db>,
) -> Result<Json<Vec<TripDto>>, AppError> {
    let db = conn.into_inner();

    if let Some(session) = session {
        let trips = entity::trip::Entity::find()
            .filter(entity::trip::Column::OwnerId.eq(&session.username))
            .all(db)
            .await?;

        let mut trip_dtos = Vec::new();

        for trip in trips {
            let trip_id = trip.id;
            let stops = entity::stop::Entity::find()
                .filter(entity::stop::Column::TripId.eq(trip_id))
                .all(db)
                .await?;

            let stops = stops
                .into_iter()
                .map(|stop| StopDto {
                    id: stop.id.to_string(),
                    trip_id: stop.trip_id.to_string(),
                    sequence: stop.sequence,
                    odometer: stop.odometer,
                    location: stop.location,
                    reason: stop.reason,
                    other_notes: stop.other_notes,
                    created_at: chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                        stop.created_at,
                        chrono::Utc,
                    ),
                    updated_at: stop.updated_at.map(|d| {
                        chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(d, chrono::Utc)
                    }),
                })
                .collect();

            trip_dtos.push(TripDto {
                id: trip.id.to_string(),
                owner_id: trip.owner_id,
                driver_kth_id: trip.driver_kth_id,
                trip_type: TripTypeDto::from(trip.trip_type),
                status: TripStatusDto::from(trip.status),
                car_id: trip.car_id.map(|id| id.to_string()),
                created_at: chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                    trip.created_at,
                    chrono::Utc,
                ),
                submitted_at: trip.submitted_at.map(|d| {
                    chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(d, chrono::Utc)
                }),
                stops,
            });
        }

        Ok(Json(trip_dtos))
    } else {
        // Not logged in - return empty list (frontend will handle localStorage)
        Ok(Json(vec![]))
    }
}

// =============================================================================
// STOP ROUTES
// =============================================================================

/// Add a stop to a trip
#[post("/trip/<trip_id>/stop", format = "json", data = "<stop>")]
pub async fn create_stop(
    session: Option<Session>,
    conn: Connection<'_, Db>,
    trip_id: String,
    stop: Json<CreateStopDto>,
) -> Result<Created<Json<StopDto>>, AppError> {
    let db = conn.into_inner();
    let trip_uuid = Uuid::parse_str(&trip_id).map_err(|_| AppError::TripNotFound)?;

    let trip = entity::trip::Entity::find_by_id(trip_uuid)
        .one(db)
        .await?
        .ok_or(AppError::TripNotFound)?;

    // Check ownership and trip is active
    if let Some(session) = session {
        if trip.owner_id.as_ref() != Some(&session.username) {
            return Err(AppError::Unauthorized);
        }
    }

    if trip.status == entity::trip::TripStatus::Submitted {
        return Err(AppError::TripSubmitted);
    }

    let stop_id = Uuid::new_v4();

    entity::stop::ActiveModel {
        id: Set(stop_id),
        trip_id: Set(trip_uuid),
        sequence: Set(stop.sequence),
        odometer: Set(stop.odometer),
        location: Set(stop.location.clone()),
        reason: Set(stop.reason.clone()),
        other_notes: Set(stop.other_notes.clone()),
        created_at: Set(chrono::Utc::now().naive_utc()),
        updated_at: Set(None),
    }
    .insert(db)
    .await?;

    let stop_dto = StopDto {
        id: stop_id.to_string(),
        trip_id: trip_uuid.to_string(),
        sequence: stop.sequence,
        odometer: stop.odometer,
        location: stop.location.clone(),
        reason: stop.reason.clone(),
        other_notes: stop.other_notes.clone(),
        created_at: chrono::Utc::now(),
        updated_at: None,
    };

    Ok(Created::new(format!("/api/trip/{}/stop/{}", trip_id, stop_id.to_string()))
        .body(Json(stop_dto)))
}

/// Update a stop
#[put("/trip/<trip_id>/stop/<stop_id>", format = "json", data = "<update>")]
pub async fn update_stop(
    session: Option<Session>,
    conn: Connection<'_, Db>,
    trip_id: String,
    stop_id: String,
    update: Json<UpdateStopDto>,
) -> Result<Status, AppError> {
    let db = conn.into_inner();
    let trip_uuid = Uuid::parse_str(&trip_id).map_err(|_| AppError::TripNotFound)?;
    let stop_uuid = Uuid::parse_str(&stop_id).map_err(|_| AppError::StopNotFound)?;

    let trip = entity::trip::Entity::find_by_id(trip_uuid)
        .one(db)
        .await?
        .ok_or(AppError::TripNotFound)?;

    // Check ownership and trip is active
    if let Some(session) = session {
        if trip.owner_id.as_ref() != Some(&session.username) {
            return Err(AppError::Unauthorized);
        }
    }

    if trip.status == entity::trip::TripStatus::Submitted {
        return Err(AppError::TripSubmitted);
    }

    let stop = entity::stop::Entity::find_by_id(stop_uuid)
        .one(db)
        .await?
        .ok_or(AppError::StopNotFound)?;

    if stop.trip_id != trip_uuid {
        return Err(AppError::StopNotFound);
    }

    let mut active_model: entity::stop::ActiveModel = stop.into();

    if let Some(sequence) = update.sequence {
        active_model.sequence = Set(sequence);
    }
    if let Some(odometer) = update.odometer {
        active_model.odometer = Set(odometer);
    }
    if let Some(location) = &update.location {
        active_model.location = Set(location.clone());
    }
    if let Some(reason) = &update.reason {
        active_model.reason = Set(reason.clone());
    }
    if let Some(other_notes) = &update.other_notes {
        active_model.other_notes = Set(Some(other_notes.clone()));
    }

    active_model.updated_at = Set(Some(chrono::Utc::now().naive_utc()));

    active_model.update(db).await?;

    Ok(Status::NoContent)
}

/// Delete a stop
#[delete("/trip/<trip_id>/stop/<stop_id>")]
pub async fn delete_stop(
    session: Option<Session>,
    conn: Connection<'_, Db>,
    trip_id: String,
    stop_id: String,
) -> Result<Status, AppError> {
    let db = conn.into_inner();
    let trip_uuid = Uuid::parse_str(&trip_id).map_err(|_| AppError::TripNotFound)?;
    let stop_uuid = Uuid::parse_str(&stop_id).map_err(|_| AppError::StopNotFound)?;

    let trip = entity::trip::Entity::find_by_id(trip_uuid)
        .one(db)
        .await?
        .ok_or(AppError::TripNotFound)?;

    // Check ownership and trip is active
    if let Some(session) = session {
        if trip.owner_id.as_ref() != Some(&session.username) {
            return Err(AppError::Unauthorized);
        }
    }

    if trip.status == entity::trip::TripStatus::Submitted {
        return Err(AppError::TripSubmitted);
    }

    let stop = entity::stop::Entity::find_by_id(stop_uuid)
        .one(db)
        .await?
        .ok_or(AppError::StopNotFound)?;

    if stop.trip_id != trip_uuid {
        return Err(AppError::StopNotFound);
    }

    entity::stop::Entity::delete_by_id(stop_uuid)
        .exec(db)
        .await?;

    Ok(Status::NoContent)
}

/// Get admin view of all trips (admin only)
#[get("/admin/trips")]
pub async fn admin_list_all_trips(
    _session: Session,
    conn: Connection<'_, Db>,
) -> Result<Json<Vec<TripDto>>, AppError> {
    let db = conn.into_inner();

    // For now, we don't check admin status since we don't have that setup yet
    // TODO: Add admin check once we implement admin status checking

    let trips = entity::trip::Entity::find().all(db).await?;

    let mut trip_dtos = Vec::new();

    for trip in trips {
        let trip_id = trip.id;
        let stops = entity::stop::Entity::find()
            .filter(entity::stop::Column::TripId.eq(trip_id))
            .all(db)
            .await?;

        let stops = stops
            .into_iter()
            .map(|stop| StopDto {
                id: stop.id.to_string(),
                trip_id: stop.trip_id.to_string(),
                sequence: stop.sequence,
                odometer: stop.odometer,
                location: stop.location,
                reason: stop.reason,
                other_notes: stop.other_notes,
                created_at: chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                    stop.created_at,
                    chrono::Utc,
                ),
                updated_at: stop.updated_at.map(|d| {
                    chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(d, chrono::Utc)
                }),
            })
            .collect();

        trip_dtos.push(TripDto {
            id: trip.id.to_string(),
            owner_id: trip.owner_id,
            driver_kth_id: trip.driver_kth_id,
            trip_type: TripTypeDto::from(trip.trip_type),
            status: TripStatusDto::from(trip.status),
            car_id: trip.car_id.map(|id| id.to_string()),
            created_at: chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                trip.created_at,
                chrono::Utc,
            ),
            submitted_at: trip.submitted_at.map(|d| {
                chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(d, chrono::Utc)
            }),
            stops,
        });
    }

    Ok(Json(trip_dtos))
}
