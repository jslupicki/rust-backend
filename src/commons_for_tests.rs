use std::env;
use std::sync::Mutex;

use dao::{get_connection, initialize_db, MIGRATIONS};
use diesel_migrations::MigrationHarness;
use log::info;

pub static MUTEX: Mutex<i32> = Mutex::new(0i32);

#[macro_export]
macro_rules! setup_test {
    ($test_name:expr) => {
        let _lock = commons_for_tests::MUTEX.lock();
        commons_for_tests::initialize_log();
        ::log::info!("Start {}() test", $test_name);
        commons_for_tests::setup_db();
        ::scopeguard::defer! {
            commons_for_tests::tear_down_db();
            ::log::info!("End {}() test", $test_name);
        }
    };
}

pub fn initialize_log() {
    let _ = log4rs::init_file("log4rs.yml", Default::default());
}

pub fn setup_db() {
    info!("Initialize DB (if not exist), run migrations");
    unsafe {
        env::set_var("DATABASE_URL", ":memory:");
        env::set_var("POOL_SIZE", "1");
    }
    initialize_db();
}

pub fn tear_down_db() {
    let conn = &mut get_connection();
    match conn.revert_all_migrations(MIGRATIONS) {
        Ok(migrations) => {
            for migration in migrations {
                info!("Reverted {}", migration);
            }
        }
        Err(e) => {
            info!("Error reverting migrations: {}", e);
        }
    }
}
