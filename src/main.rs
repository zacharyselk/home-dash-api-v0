use actix_cors::Cors;
use actix_web::web::Data;
use actix_web::{ App, HttpServer, Responder, ResponseError };
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use sqlx::{postgres::PgPoolOptions, Pool, Postgres, FromRow};
use dotenv::dotenv;

mod widget;
use widget::todo_list::{ todolist_get_tasks, todolist_complete_task, todolist_uncomplete_task };

pub struct AppState {
    db: Pool<Postgres>,
}



// Get all tickets
// #[get("/todolist/tasks")]
// async fn todolist_get_tasks() -> impl Responder {
//     let tasks = vec![
//         TodolistTask::new(String::from("Walk the Henri"), false),
//         TodolistTask::new(String::from("Bake a cake"), true)
//     ];
//     let config
//     let response = serde_json::to_string(&(*tasks)).unwrap();

//     HttpResponse::Ok()
//         .content_type(ContentType::json())
//         .body(response)
// }

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    // let app_state = web::Data::new(AppState {
    //     tickets: Mutex::new(vec![
    //         Ticket {
    //             id: 1,
    //             author: String::from("Jane Doe")
    //         },
    //         Ticket {
    //             id: 2,
    //             author: String::from("Patrick Star")
    //         } ])
    // });
    let database_url =
        std::env::var("DB_CONNECTION_STRING").expect("DB_CONNECTION_STRING must be set!");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Uh oh, could not connect to the db");
    HttpServer::new(move || {
        App::new()
            .app_data(Data::new(AppState { db: pool.clone() }))
            .service(todolist_get_tasks)
            .service(todolist_complete_task)
            .service(todolist_uncomplete_task)
            .wrap(Cors::permissive())
    })
    .bind(("0.0.0.0", 8000))?
    .run()
    .await
}
