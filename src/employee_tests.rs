use actix_web::{test, App};
use actix_web::http::StatusCode;
use chrono::NaiveDate;
use dao::{ContactDTO, EmployeeDTO, SalaryDTO, Searchable, SearchableByParent};

use crate::commons_for_tests;
use crate::main_tests::login_as_admin;

#[actix_rt::test]
async fn employee_crud_template_and_validation() {
    setup_test!("employee_crud_template_and_validation");

    let mut app = test::init_service(App::new().configure(|cfg| rest::config_all(cfg))).await;
    let admin_session = login_as_admin(&mut app).await.expect("admin login failed");

    let template_request = test::TestRequest::get()
        .uri("/employees/template")
        .cookie(admin_session.clone())
        .to_request();
    let template_response = test::call_service(&mut app, template_request).await;
    assert_eq!(StatusCode::OK, template_response.status());
    let template: EmployeeDTO = test::read_body_json(template_response).await;
    assert_eq!(Some(1), template.id);
    assert_eq!(1, template.salaries.len());
    assert_eq!(1, template.contacts.len());

    let employee = EmployeeDTO {
        id: None,
        first_name: "Ada".to_string(),
        last_name: "Lovelace".to_string(),
        search_string: "Ada Lovelace".to_string(),
        salaries: vec![SalaryDTO {
            id: None,
            employee_id: None,
            from_date: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
            to_date: NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
            amount: 100,
            search_string: "salary".to_string(),
        }],
        contacts: vec![ContactDTO {
            id: None,
            employee_id: None,
            from_date: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
            to_date: NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
            phone: "123456".to_string(),
            address: Some("London".to_string()),
            search_string: "contact".to_string(),
        }],
    };
    let create_request = test::TestRequest::post()
        .uri("/employees")
        .cookie(admin_session.clone())
        .set_json(&employee)
        .to_request();
    let create_response = test::call_service(&mut app, create_request).await;
    assert_eq!(StatusCode::OK, create_response.status());
    let created: EmployeeDTO = test::read_body_json(create_response).await;
    let employee_id = created.id.expect("created employee has no id");
    assert_eq!(1, created.salaries.len());
    assert_eq!(1, created.contacts.len());
    assert_eq!(1, SalaryDTO::search("salary").len());
    assert_eq!(1, ContactDTO::search("contact").len());
    assert_eq!(1, SalaryDTO::search_by_parent(employee_id).len());
    assert_eq!(1, ContactDTO::search_by_parent(employee_id).len());

    let get_request = test::TestRequest::get()
        .uri(&format!("/employees/{}", employee_id))
        .cookie(admin_session.clone())
        .to_request();
    let get_response = test::call_service(&mut app, get_request).await;
    assert_eq!(StatusCode::OK, get_response.status());

    let mut updated = created.clone();
    updated.first_name = "Augusta".to_string();
    let update_request = test::TestRequest::put()
        .uri("/employees")
        .cookie(admin_session.clone())
        .set_json(&updated)
        .to_request();
    let update_response = test::call_service(&mut app, update_request).await;
    assert_eq!(StatusCode::OK, update_response.status());

    let invalid_request = test::TestRequest::get()
        .uri("/employees/not-an-id")
        .cookie(admin_session.clone())
        .to_request();
    let invalid_response = test::call_service(&mut app, invalid_request).await;
    assert_eq!(StatusCode::BAD_REQUEST, invalid_response.status());

    let missing_request = test::TestRequest::get()
        .uri("/employees/999999")
        .cookie(admin_session.clone())
        .to_request();
    let missing_response = test::call_service(&mut app, missing_request).await;
    assert_eq!(StatusCode::NOT_FOUND, missing_response.status());

    let delete_request = test::TestRequest::delete()
        .uri(&format!("/employees/{}", employee_id))
        .cookie(admin_session)
        .to_request();
    let delete_response = test::call_service(&mut app, delete_request).await;
    assert_eq!(StatusCode::OK, delete_response.status());
}