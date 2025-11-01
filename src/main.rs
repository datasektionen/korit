use actix_files::Files;
use actix_web::{delete, get, post, put, web, App, HttpResponse, HttpServer, Responder, Error};
use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, Row};

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Stop {
    id: i64,
    trip_id: i64,
    idx: i64,
    location: String,
    odometer: String,
    errand: String,
    other: String,
    refueling: bool,
    litre: String,
    krlitre: String,
    price: String,
    open: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Trip {
    id: i64,
    name: String,
    vehicle: Option<String>,
    purpose: Option<String>,
    driver: Option<String>,
    submitted: Option<bool>,
}

#[get("/api/trips")]
async fn list_trips(db: web::Data<SqlitePool>) -> Result<impl Responder, Error> {
    let rows = sqlx::query("SELECT id, name, vehicle, purpose, driver, submitted FROM trips ORDER BY id DESC")
        .fetch_all(db.get_ref())
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    let trips: Vec<Trip> = rows
        .into_iter()
        .map(|r| Trip {
            id: r.get::<i64, _>("id"),
            name: r.get::<String, _>("name"),
            vehicle: r.get::<Option<String>, _>("vehicle"),
            purpose: r.get::<Option<String>, _>("purpose"),
            driver: r.get::<Option<String>, _>("driver"),
            submitted: r.get::<Option<i64>, _>("submitted").map(|v| v != 0),
        })
        .collect();

    Ok(HttpResponse::Ok().json(trips))
}

#[get("/api/trips/{id}")]
async fn get_trip(db: web::Data<SqlitePool>, path: web::Path<i64>) -> Result<impl Responder, Error> {
    let id = path.into_inner();
    let row = sqlx::query("SELECT id, name, vehicle, purpose, driver, submitted FROM trips WHERE id = ?")
        .bind(id)
        .fetch_one(db.get_ref())
        .await
        .map_err(|_| actix_web::error::ErrorNotFound("Trip not found"))?;

    let trip = Trip {
        id: row.get::<i64, _>("id"),
        name: row.get::<String, _>("name"),
        vehicle: row.get::<Option<String>, _>("vehicle"),
        purpose: row.get::<Option<String>, _>("purpose"),
        driver: row.get::<Option<String>, _>("driver"),
        submitted: row.get::<Option<i64>, _>("submitted").map(|v| v != 0),
    };

    // fetch stops
    let stop_rows = sqlx::query("SELECT id, trip_id, idx, location, odometer, errand, other, refueling, litre, krlitre, price, open FROM stops WHERE trip_id = ? ORDER BY idx ASC")
        .bind(id)
        .fetch_all(db.get_ref())
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    let stops: Vec<Stop> = stop_rows.into_iter().map(|r| Stop {
        id: r.get::<i64, _>("id"),
        trip_id: r.get::<i64, _>("trip_id"),
        idx: r.get::<i64, _>("idx"),
        location: r.get::<String, _>("location"),
        odometer: r.get::<String, _>("odometer"),
        errand: r.get::<String, _>("errand"),
        other: r.get::<String, _>("other"),
        refueling: r.get::<i64, _>("refueling") != 0,
        litre: r.get::<String, _>("litre"),
        krlitre: r.get::<String, _>("krlitre"),
        price: r.get::<String, _>("price"),
        open: r.get::<i64, _>("open") != 0,
    }).collect();

    #[derive(Serialize)]
    struct TripWithStops {
        trip: Trip,
        stops: Vec<Stop>,
    }

    let res = TripWithStops { trip, stops };
    Ok(HttpResponse::Ok().json(res))
}

#[derive(Deserialize)]
struct CreateTrip {
    name: String,
}

#[post("/api/trips")]
async fn create_trip(db: web::Data<SqlitePool>, json: web::Json<CreateTrip>) -> Result<impl Responder, Error> {
    let rec = sqlx::query("INSERT INTO trips (name, submitted) VALUES (?, 0)")
        .bind(&json.name)
        .execute(db.get_ref())
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    let id = rec.last_insert_rowid();
    Ok(HttpResponse::Ok().json(serde_json::json!({ "id": id })))
}

#[derive(Deserialize)]
struct UpdateTrip {
    name: Option<String>,
    vehicle: Option<String>,
    purpose: Option<String>,
    driver: Option<String>,
    submitted: Option<bool>,
}

#[put("/api/trips/{id}")]
async fn update_trip(db: web::Data<SqlitePool>, path: web::Path<i64>, json: web::Json<UpdateTrip>) -> Result<impl Responder, Error> {
    let id = path.into_inner();
    let t = json.into_inner();
    // If trip is already submitted, disallow any changes
    let existing_submitted: Option<i64> = sqlx::query_scalar("SELECT submitted FROM trips WHERE id = ?")
        .bind(id)
        .fetch_optional(db.get_ref())
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?
        .flatten();

    if existing_submitted.map(|v| v != 0).unwrap_or(false) {
        return Err(actix_web::error::ErrorForbidden("Trip is already submitted and cannot be modified"));
    }

    // If request sets submitted=true, validate trip and stops first
    if t.submitted.unwrap_or(false) {
        if let Err(errs) = validate_trip_and_stops(db.get_ref(), id, &t).await {
            return Ok(HttpResponse::BadRequest().json(serde_json::json!({ "errors": errs })));
        }
    }

    sqlx::query("UPDATE trips SET name = COALESCE(?, name), vehicle = COALESCE(?, vehicle), purpose = COALESCE(?, purpose), driver = COALESCE(?, driver), submitted = COALESCE(?, submitted) WHERE id = ?")
        .bind(t.name)
        .bind(t.vehicle)
        .bind(t.purpose)
        .bind(t.driver)
        .bind(t.submitted.map(|b| if b {1i64} else {0i64}))
        .bind(id)
        .execute(db.get_ref())
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().finish())
}

#[derive(Deserialize)]
struct UpsertStop {
    id: Option<i64>,
    trip_id: i64,
    idx: i64,
    location: String,
    odometer: String,
    errand: String,
    other: String,
    refueling: bool,
    litre: String,
    krlitre: String,
    price: String,
    open: bool,
}

#[post("/api/stops")]
async fn upsert_stop(db: web::Data<SqlitePool>, json: web::Json<UpsertStop>) -> Result<impl Responder, Error> {
    let s = json.into_inner();
    // Check if trip is submitted
    let submitted_flag: Option<i64> = sqlx::query_scalar("SELECT submitted FROM trips WHERE id = ?").bind(s.trip_id).fetch_optional(db.get_ref()).await.map_err(actix_web::error::ErrorInternalServerError)? .flatten();
    if submitted_flag.map(|v| v != 0).unwrap_or(false) {
        return Ok(HttpResponse::Forbidden().json(serde_json::json!({ "errors": ["Trip is submitted and cannot be modified"] })));
    }
    if let Some(id) = s.id {
        sqlx::query("UPDATE stops SET idx = ?, location = ?, odometer = ?, errand = ?, other = ?, refueling = ?, litre = ?, krlitre = ?, price = ?, open = ? WHERE id = ?")
            .bind(s.idx)
            .bind(&s.location)
            .bind(&s.odometer)
            .bind(&s.errand)
            .bind(&s.other)
            .bind(if s.refueling {1i64} else {0i64})
            .bind(&s.litre)
            .bind(&s.krlitre)
            .bind(&s.price)
            .bind(if s.open {1i64} else {0i64})
            .bind(id)
            .execute(db.get_ref())
            .await
            .map_err(actix_web::error::ErrorInternalServerError)?;
        Ok(HttpResponse::Ok().json(serde_json::json!({ "id": id })))
    } else {
        let rec = sqlx::query("INSERT INTO stops (trip_id, idx, location, odometer, errand, other, refueling, litre, krlitre, price, open) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
            .bind(s.trip_id)
            .bind(s.idx)
            .bind(&s.location)
            .bind(&s.odometer)
            .bind(&s.errand)
            .bind(&s.other)
            .bind(if s.refueling {1i64} else {0i64})
            .bind(&s.litre)
            .bind(&s.krlitre)
            .bind(&s.price)
            .bind(if s.open {1i64} else {0i64})
            .execute(db.get_ref())
            .await
            .map_err(actix_web::error::ErrorInternalServerError)?;
        let id = rec.last_insert_rowid();
        Ok(HttpResponse::Ok().json(serde_json::json!({ "id": id })))
    }
}

#[delete("/api/stops/{id}")]
async fn delete_stop(db: web::Data<SqlitePool>, path: web::Path<i64>) -> Result<impl Responder, Error> {
    let id = path.into_inner();
    // find trip_id for this stop
    let trip_id: Option<i64> = sqlx::query_scalar("SELECT trip_id FROM stops WHERE id = ?").bind(id).fetch_optional(db.get_ref()).await.map_err(actix_web::error::ErrorInternalServerError)? .flatten();
    if let Some(tid) = trip_id {
        let submitted_flag: Option<i64> = sqlx::query_scalar("SELECT submitted FROM trips WHERE id = ?").bind(tid).fetch_optional(db.get_ref()).await.map_err(actix_web::error::ErrorInternalServerError)? .flatten();
        if submitted_flag.map(|v| v != 0).unwrap_or(false) {
            return Ok(HttpResponse::Forbidden().json(serde_json::json!({ "errors": ["Trip is submitted and cannot be modified"] })));
        }
    }
    sqlx::query("DELETE FROM stops WHERE id = ?").bind(id).execute(db.get_ref()).await.map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().finish())
}

async fn ensure_db(db: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS trips (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            vehicle TEXT,
            purpose TEXT,
            driver TEXT,
            submitted INTEGER
        )"
    ).execute(db).await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS stops (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            trip_id INTEGER NOT NULL,
            idx INTEGER NOT NULL,
            location TEXT NOT NULL,
            odometer TEXT NOT NULL,
            errand TEXT NOT NULL,
            other TEXT,
            refueling INTEGER,
            litre TEXT,
            krlitre TEXT,
            price TEXT,
            open INTEGER
        )"
    ).execute(db).await?;

    Ok(())
}

async fn validate_trip_and_stops(conn: &SqlitePool, trip_id: i64, t: &UpdateTrip) -> Result<(), Vec<String>> {
    // Validate trip-level required fields (vehicle, purpose, driver)
    if t.submitted.unwrap_or(false) {
        // If any of these fields are missing in the update, fetch current values
        let row = match sqlx::query("SELECT vehicle, purpose, driver FROM trips WHERE id = ?").bind(trip_id).fetch_one(conn).await {
            Ok(r) => r,
            Err(e) => return Err(vec![format!("Database error while validating trip: {}", e)]),
        };

        let vehicle_val: Option<String> = row.try_get::<Option<String>, _>("vehicle").unwrap_or(None).or_else(|| t.vehicle.clone());
        let purpose_val: Option<String> = row.try_get::<Option<String>, _>("purpose").unwrap_or(None).or_else(|| t.purpose.clone());
        let driver_val: Option<String> = row.try_get::<Option<String>, _>("driver").unwrap_or(None).or_else(|| t.driver.clone());

        let mut errs: Vec<String> = vec![];
        if vehicle_val.as_deref().map_or(true, |s| s.trim().is_empty()) {
            errs.push("Vehicle is required before submitting".to_string());
        }
        if purpose_val.as_deref().map_or(true, |s| s.trim().is_empty()) {
            errs.push("Purpose is required before submitting".to_string());
        }
        if driver_val.as_deref().map_or(true, |s| s.trim().is_empty()) {
            errs.push("Driver is required before submitting".to_string());
        }

        // Validate stops
        let stop_rows = match sqlx::query("SELECT idx, location, odometer, errand, refueling, litre, krlitre, price FROM stops WHERE trip_id = ? ORDER BY idx ASC").bind(trip_id).fetch_all(conn).await {
            Ok(rows) => rows,
            Err(e) => return Err(vec![format!("Database error while fetching stops: {}", e)]),
        };

        let mut last_odo: Option<f64> = None;
        for (i, r) in stop_rows.into_iter().enumerate() {
            let idx = i + 1;
            let location: String = r.try_get("location").unwrap_or_default();
            let odometer: String = r.try_get("odometer").unwrap_or_default();
            let errand: String = r.try_get("errand").unwrap_or_default();
            if location.trim().is_empty() {
                errs.push(format!("Stop {}: Location is required", idx));
            }
            if odometer.trim().is_empty() {
                errs.push(format!("Stop {}: Odometer is required", idx));
            }
            if errand.trim().is_empty() {
                errs.push(format!("Stop {}: Errand is required", idx));
            }

            match odometer.parse::<f64>() {
                Ok(parsed) => {
                    let odo_num = parsed;
                    if let Some(prev) = last_odo {
                        if odo_num <= prev {
                            errs.push(format!("Stop {}: Odometer must be greater than previous stop", idx));
                        }
                    }
                    last_odo = Some(odo_num);
                }
                Err(_) => errs.push(format!("Stop {}: Odometer must be numeric", idx)),
            }

            let refueling: i64 = r.try_get("refueling").unwrap_or(0);
            if refueling != 0 {
                let litre: String = r.try_get("litre").unwrap_or_default();
                let krlitre: String = r.try_get("krlitre").unwrap_or_default();
                let price: String = r.try_get("price").unwrap_or_default();
                if litre.trim().is_empty() || krlitre.trim().is_empty() || price.trim().is_empty() {
                    errs.push(format!("Stop {}: Refueling fields are required", idx));
                }
            }
        }
        if !errs.is_empty() {
            return Err(errs);
        }
    }

    Ok(())
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let database_url = "sqlite://data.db";
    let pool = SqlitePool::connect(database_url).await.expect("Could not connect to database");
    ensure_db(&pool).await.expect("Could not initialize database");

    println!("\nServer running at: http://127.0.0.1:8080\n");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(list_trips)
            .service(get_trip)
            .service(create_trip)
            .service(update_trip)
            .service(upsert_stop)
            .service(delete_stop)
            .service(Files::new("/", "frontend").index_file("index.html"))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
