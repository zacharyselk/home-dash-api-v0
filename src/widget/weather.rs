use std::time::{SystemTime, UNIX_EPOCH};
use actix_web::{post, HttpResponse, Responder};
use actix_web::web::{Data, Path};
use crate::AppState;

// Complete Task
//#[get("/get/weather/now")]
//pub(crate) async fn todolist_complete_task(state: Data<AppState>, path: Path<i32>) -> impl Responder {
//    let id = path.into_inner().to_string();
//    let completion_timestamp = SystemTime::now().duration_since(UNIX_EPOCH).expect("Oh no, we are time travelers").as_secs().to_string();
//    let query = format!("UPDATE \"Todolist\" SET \"CompletionDateTime\" = current_timestamp WHERE \"Id\" = {}", id);
//    println!("{}", query);
//    match sqlx::query_as::<_, crate::widget::todo_list::TodolistTask>(&query)
//        .fetch_all(&state.db)
//        .await {
//        Ok(tasks) => HttpResponse::Ok().json(tasks),
//        Err(err) => HttpResponse::NotFound().json(format!("No tasks found, failed with: {}", err)),
//    }
//}
