use actix_web::{web, App, Error, HttpResponse, HttpServer};
use actix_web::cookie::Cookie;
use log::info;

mod session;
mod employee;
mod user;
mod gui;

pub use session::LoginDTO;
pub use user::UserDTO;

async fn index() -> Result<HttpResponse, Error> {
    info!("Got request!");
    Ok(HttpResponse::Ok()
        .cookie(Cookie::new("key", "value"))
        .content_type("text/html")
        .body("Hello world"))
}

pub fn config(cfg: &mut web::ServiceConfig, prefix: &str) {
    cfg.service(web::resource(prefix).route(web::get().to(index)));
}

pub fn config_all(cfg: &mut web::ServiceConfig) {
    user::config(cfg, "/users");
    employee::config(cfg, "/employees");
    session::config(cfg, "/auth");
    gui::config(cfg);
    config(cfg, "/");
}

pub async fn start() -> std::io::Result<()> {
    info!("Start REST");

    HttpServer::new(|| App::new().configure(config_all))
        .bind("127.0.0.1:8088")?
        .run()
        .await
}
