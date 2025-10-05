use chrono::{DateTime, Utc };
use actix_web::web::Data;
use actix_web::web::Path;
use actix_web::{ get, post, HttpResponse, Responder, };
use serde::{Deserialize, Serialize};
use sqlx::{Pool, FromRow, Postgres};
use chrono::serde::ts_seconds_option;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::AppState;


#[derive(Serialize, FromRow)]
struct TodolistTask {
    Id: i32,
    Summary: String,
    Description: Option<String>,
    CreationDateTime: DateTime<Utc>,

    #[serde(with = "ts_seconds_option")]
    CompletionDateTime: Option<DateTime<Utc>>,
    RepeatPattern: Option<String>,
}

// Get all tickets
#[get("/todolist/tasks")]
pub(crate) async fn todolist_get_tasks(state: Data<AppState>) -> impl Responder {
    match sqlx::query_as::<_, TodolistTask>("SELECT * FROM \"Todolist\"")
        .fetch_all(&state.db)
        .await {
        Ok(tasks) => HttpResponse::Ok().json(tasks),
        Err(err) => HttpResponse::NotFound().json(format!("No tasks found, failed with: {}", err)),
    }
}

// Complete Task
#[post("/todolist/tasks/{id}/complete")]
pub(crate) async fn todolist_complete_task(state: Data<AppState>, path: Path<i32>) -> impl Responder {
    let id = path.into_inner().to_string();
    let query = format!("UPDATE \"Todolist\" SET \"CompletionDateTime\" = current_timestamp WHERE \"Id\" = {}", id);
    println!("{}", query);
    match sqlx::query_as::<_, TodolistTask>(&query)
        .fetch_all(&state.db)
        .await {
        Ok(tasks) => HttpResponse::Ok().json(tasks),
        Err(err) => HttpResponse::NotFound().json(format!("No tasks found, failed with: {}", err)),
    }
}

// Uncomplete Task
#[post("/todolist/tasks/{id}/uncomplete")]
pub(crate) async fn todolist_uncomplete_task(state: Data<AppState>, path: Path<i32>) -> impl Responder {
    let id = path.into_inner().to_string();
    let query = format!("UPDATE \"Todolist\" SET \"CompletionDateTime\" = NULL WHERE \"Id\" = {}", id);
    println!("{}", query);
    match sqlx::query_as::<_, TodolistTask>(&query)
        .fetch_all(&state.db)
        .await {
        Ok(tasks) => HttpResponse::Ok().json(tasks),
        Err(err) => HttpResponse::NotFound().json(format!("No tasks found, failed with: {}", err)),
    }
}

