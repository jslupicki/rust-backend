use actix_web::cookie::Cookie;
use actix_web::http::header;
use actix_web::{web, HttpRequest, HttpResponse, Result};
use askama::Template;
use chrono::NaiveDate;
use dao::{ContactDTO, Crud, EmployeeDTO, NewUser, SalaryDTO, Searchable, User};
use serde::Deserialize;

use crate::session::{create_session, has_session, remove_session, session_is_admin};

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage<'a> {
    error: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardPage<'a> {
    username: &'a str,
}

#[derive(Template)]
#[template(path = "employees.html")]
struct EmployeesPage {
    employees: Vec<EmployeeDTO>,
    fragment: bool,
}

#[derive(Template)]
#[template(path = "employee.html")]
struct EmployeePage {
    employee: EmployeeDTO,
    fragment: bool,
}

#[derive(Template)]
#[template(path = "users.html")]
struct UsersPage {
    users: Vec<UserView>,
    fragment: bool,
}

#[derive(Template)]
#[template(path = "user.html")]
struct UserPage {
    user: UserView,
    fragment: bool,
}

struct UserView {
    id: i32,
    username: String,
    is_admin: bool,
}

impl From<User> for UserView {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            is_admin: user.is_admin,
        }
    }
}

#[derive(Deserialize)]
struct EmployeeForm {
    id: Option<i32>,
    first_name: String,
    last_name: String,
    search_string: String,
    salary_from: Option<NaiveDate>,
    salary_to: Option<NaiveDate>,
    salary_amount: Option<i64>,
    contact_from: Option<NaiveDate>,
    contact_to: Option<NaiveDate>,
    contact_phone: Option<String>,
    contact_address: Option<String>,
}

#[derive(Deserialize)]
struct UserForm {
    id: Option<i32>,
    username: String,
    password: Option<String>,
    is_admin: Option<String>,
}

#[derive(Deserialize)]
struct LoginForm {
    username: String,
    password: String,
}

fn is_htmx(req: &HttpRequest) -> bool {
    req.headers().get("HX-Request").is_some()
}

fn render<T: Template>(template: T) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(template.render().map_err(actix_web::error::ErrorInternalServerError)?))
}

async fn login_page(req: HttpRequest) -> Result<HttpResponse> {
    if req
        .cookie("session")
        .map(|cookie| has_session(cookie.value()))
        .unwrap_or(false)
    {
        return Ok(HttpResponse::SeeOther()
            .insert_header((header::LOCATION, "/ui"))
            .finish());
    }
    render(LoginPage { error: None })
}

async fn login_submit(req: HttpRequest, form: web::Form<LoginForm>) -> Result<HttpResponse> {
    if let Some(session) = create_session(&form.username, &form.password) {
        let cookie = Cookie::build("session", session)
            .path("/")
            .http_only(true)
            .finish();
        if is_htmx(&req) {
            return Ok(HttpResponse::Ok()
                .cookie(cookie)
                .insert_header(("HX-Redirect", "/ui"))
                .finish());
        }
        return Ok(HttpResponse::SeeOther()
            .cookie(cookie)
            .insert_header((header::LOCATION, "/ui"))
            .finish());
    }

    let page = LoginPage {
        error: Some("Wrong login or password"),
    };
    render(page)
}

async fn dashboard(req: HttpRequest) -> Result<HttpResponse> {
    let Some(cookie) = req.cookie("session") else {
        return Ok(HttpResponse::SeeOther()
            .insert_header((header::LOCATION, "/ui/login"))
            .finish());
    };
    if !has_session(cookie.value()) {
        return Ok(HttpResponse::SeeOther()
            .insert_header((header::LOCATION, "/ui/login"))
            .finish());
    }
    render(DashboardPage { username: "signed-in user" })
}

fn session_or_redirect(req: &HttpRequest) -> Option<HttpResponse> {
    let valid = req
        .cookie("session")
        .map(|cookie| has_session(cookie.value()))
        .unwrap_or(false);
    if valid {
        None
    } else {
        Some(
            HttpResponse::SeeOther()
                .insert_header((header::LOCATION, "/ui/login"))
                .finish(),
        )
    }
}

fn admin_or_forbidden(req: &HttpRequest) -> Option<HttpResponse> {
    let Some(cookie) = req.cookie("session") else {
        return session_or_redirect(req);
    };
    if !has_session(cookie.value()) {
        return session_or_redirect(req);
    }
    if session_is_admin(cookie.value()) {
        None
    } else {
        Some(HttpResponse::Forbidden().body("Administrator access required."))
    }
}

async fn employees(req: HttpRequest) -> Result<HttpResponse> {
    if let Some(response) = session_or_redirect(&req) {
        return Ok(response);
    }
    render(EmployeesPage {
        employees: EmployeeDTO::get_all(),
        fragment: is_htmx(&req),
    })
}

async fn employee(req: HttpRequest, path: web::Path<i32>) -> Result<HttpResponse> {
    if let Some(response) = session_or_redirect(&req) {
        return Ok(response);
    }
    match EmployeeDTO::get(path.into_inner()) {
        Some(employee) => render(EmployeePage {
            employee,
            fragment: is_htmx(&req),
        }),
        None => Ok(HttpResponse::NotFound()
            .content_type("text/html; charset=utf-8")
            .body("<div class=\"alert alert-danger\">Employee not found.</div>")),
    }
}

async fn new_employee(req: HttpRequest) -> Result<HttpResponse> {
    if let Some(response) = session_or_redirect(&req) {
        return Ok(response);
    }
    render(EmployeePage {
        employee: EmployeeDTO {
            id: None,
            first_name: String::new(),
            last_name: String::new(),
            search_string: String::new(),
            salaries: Vec::new(),
            contacts: Vec::new(),
        },
        fragment: is_htmx(&req),
    })
}

fn employee_from_form(form: EmployeeForm) -> EmployeeDTO {
    let salaries = match (form.salary_from, form.salary_to, form.salary_amount) {
        (Some(from_date), Some(to_date), Some(amount)) => vec![SalaryDTO {
            id: None,
            employee_id: form.id,
            from_date,
            to_date,
            amount,
            search_string: String::new(),
        }],
        _ => Vec::new(),
    };
    let contacts = match (form.contact_from, form.contact_to, form.contact_phone) {
        (Some(from_date), Some(to_date), Some(phone)) => vec![ContactDTO {
            id: None,
            employee_id: form.id,
            from_date,
            to_date,
            phone,
            address: form.contact_address,
            search_string: String::new(),
        }],
        _ => Vec::new(),
    };
    EmployeeDTO {
        id: form.id,
        first_name: form.first_name,
        last_name: form.last_name,
        search_string: form.search_string,
        salaries,
        contacts,
    }
}

async fn save_employee(
    req: HttpRequest,
    form: web::Form<EmployeeForm>,
) -> Result<HttpResponse> {
    if let Some(response) = admin_or_forbidden(&req) {
        return Ok(response);
    }
    let form = form.into_inner();
    let mut employee = employee_from_form(form);
    if let Some(id) = employee.id {
        if employee.salaries.is_empty() && employee.contacts.is_empty() {
            if let Some(existing) = EmployeeDTO::get(id) {
                employee.salaries = existing.salaries;
                employee.contacts = existing.contacts;
            }
        }
    }
    match employee.persist() {
        Some(saved) => render(EmployeePage {
            employee: saved,
            fragment: is_htmx(&req),
        }),
        None => Ok(HttpResponse::InternalServerError()
            .content_type("text/html; charset=utf-8")
            .body("<div class=\"alert alert-danger\">Unable to save employee.</div>")),
    }
}

async fn delete_employee(req: HttpRequest, path: web::Path<i32>) -> Result<HttpResponse> {
    if let Some(response) = admin_or_forbidden(&req) {
        return Ok(response);
    }
    let id = path.into_inner();
    let response = match EmployeeDTO::get(id) {
        Some(employee) if employee.delete() == Some(1) => {
            HttpResponse::Ok().content_type("text/html; charset=utf-8").body(
                "<div class=\"alert alert-success\" hx-get=\"/ui/employees\" hx-trigger=\"load\" hx-target=\"#employee-list\">Employee deleted.</div>",
            )
        }
        _ => HttpResponse::NotFound()
            .content_type("text/html; charset=utf-8")
            .body("<div class=\"alert alert-danger\">Employee not found.</div>"),
    };
    Ok(response)
}

fn user_view(id: i32) -> Option<UserView> {
    dao::get_user(id).map(UserView::from)
}

async fn users(req: HttpRequest) -> Result<HttpResponse> {
    if let Some(response) = session_or_redirect(&req) {
        return Ok(response);
    }
    render(UsersPage {
        users: dao::get_users().into_iter().map(UserView::from).collect(),
        fragment: is_htmx(&req),
    })
}

async fn new_user(req: HttpRequest) -> Result<HttpResponse> {
    if let Some(response) = session_or_redirect(&req) {
        return Ok(response);
    }
    render(UserPage {
        user: UserView {
            id: 0,
            username: String::new(),
            is_admin: false,
        },
        fragment: is_htmx(&req),
    })
}

async fn edit_user(req: HttpRequest, path: web::Path<i32>) -> Result<HttpResponse> {
    if let Some(response) = session_or_redirect(&req) {
        return Ok(response);
    }
    match user_view(path.into_inner()) {
        Some(user) => render(UserPage {
            user,
            fragment: is_htmx(&req),
        }),
        None => Ok(HttpResponse::NotFound()
            .content_type("text/html; charset=utf-8")
            .body("<div class=\"alert alert-danger\">User not found.</div>")),
    }
}

async fn save_user(req: HttpRequest, form: web::Form<UserForm>) -> Result<HttpResponse> {
    if let Some(response) = admin_or_forbidden(&req) {
        return Ok(response);
    }
    let form = form.into_inner();
    let is_admin = form.is_admin.is_some();
    let result = match form.id.filter(|id| *id != 0).and_then(user_view) {
        Some(_) => {
            let id = form.id.unwrap();
            let mut user = dao::get_user(id).unwrap();
            user.username = form.username;
            user.is_admin = is_admin;
            if let Some(password) = form.password.filter(|password| !password.is_empty()) {
                user.password = password;
            }
            dao::update_user(&user)
        }
        None => dao::create_user(&NewUser {
            username: form.username,
            password: form.password.unwrap_or_default(),
            is_admin,
        }),
    };
    match result {
        Ok(user) => render(UserPage {
            user: UserView::from(user),
            fragment: is_htmx(&req),
        }),
        Err(_) => Ok(HttpResponse::InternalServerError()
            .content_type("text/html; charset=utf-8")
            .body("<div class=\"alert alert-danger\">Unable to save user.</div>")),
    }
}

async fn delete_user(req: HttpRequest, path: web::Path<i32>) -> Result<HttpResponse> {
    if let Some(response) = admin_or_forbidden(&req) {
        return Ok(response);
    }
    let response = match dao::get_user(path.into_inner()) {
        Some(user) if dao::delete_user(&user).ok() == Some(1) => {
            HttpResponse::Ok().content_type("text/html; charset=utf-8").body(
                "<div class=\"alert alert-success\" hx-get=\"/ui/users\" hx-trigger=\"load\" hx-target=\"#user-list\">User deleted.</div>",
            )
        }
        _ => HttpResponse::NotFound()
            .content_type("text/html; charset=utf-8")
            .body("<div class=\"alert alert-danger\">User not found.</div>"),
    };
    Ok(response)
}

async fn logout(req: HttpRequest) -> Result<HttpResponse> {
    if let Some(cookie) = req.cookie("session") {
        remove_session(cookie.value());
    }
    let expired = Cookie::build("session", "")
        .path("/")
        .http_only(true)
        .finish();
    if is_htmx(&req) {
        return Ok(HttpResponse::Ok()
            .cookie(expired)
            .insert_header(("HX-Redirect", "/ui/login"))
            .finish());
    }
    Ok(HttpResponse::SeeOther()
        .cookie(expired)
        .insert_header((header::LOCATION, "/ui/login"))
        .finish())
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/ui")
            .route("", web::get().to(dashboard))
            .route("/", web::get().to(dashboard))
            .route("/login", web::get().to(login_page))
            .route("/login", web::post().to(login_submit))
            .route("/logout", web::post().to(logout))
            .route("/logout", web::get().to(logout))
            .service(
                web::scope("/employees")
                    .route("", web::get().to(employees))
                    .route("", web::post().to(save_employee))
                    .route("/new", web::get().to(new_employee))
                    .route("/{id}", web::get().to(employee))
                    .route("/{id}", web::delete().to(delete_employee)),
            )
            .service(
                web::scope("/users")
                    .route("", web::get().to(users))
                    .route("", web::post().to(save_user))
                    .route("/new", web::get().to(new_user))
                    .route("/{id}/edit", web::get().to(edit_user))
                    .route("/{id}", web::delete().to(delete_user)),
            ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{http::StatusCode, test, App};

    #[actix_web::test]
    async fn login_page_renders_html_form() {
        let app = test::init_service(App::new().configure(config)).await;
        let request = test::TestRequest::get().uri("/ui/login").to_request();
        let response = test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers().get("content-type").unwrap(), "text/html; charset=utf-8");
        let body = test::read_body(response).await;
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("name=\"username\""));
        assert!(body.contains("hx-post=\"/ui/login\""));
    }

    #[actix_web::test]
    async fn protected_employee_page_redirects_without_session() {
        let app = test::init_service(App::new().configure(config)).await;
        let request = test::TestRequest::get().uri("/ui/employees").to_request();
        let response = test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(response.headers().get("location").unwrap(), "/ui/login");
    }
}