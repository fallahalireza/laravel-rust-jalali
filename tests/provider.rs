//! Package registration, validation and Jiff interoperability tests.

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel::validation::{Rule, Rules};
use laravel_rust_jalali::{
    Config, Date, DateTime, JalaliDate, JalaliDateTime, JalaliFormat, Service, service_provider,
};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/jalali-date", async |service: Inject<Service>| {
                    let date = Date::new(1403, 1, 1).expect("valid date");

                    match service.format_date(date, "yyyy/MM/dd") {
                        Ok(value) => value,
                        Err(error) => format!("error: {error}"),
                    }
                });
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn registers_package_defaults(app: Application) {
    assert_eq!(app.config().section::<Config>().locale, "fa-IR");
    assert_eq!(app.config().section::<Config>().digits, "latin");
    app.get("/jalali-date")
        .await
        .assert_ok()
        .assert_see("1403/01/01");
}

#[laravel::test]
async fn environment_settings_reach_the_service() {
    let app = configure()
        .with_env("JALALI_LOCALE", "fa-AF")
        .with_env("JALALI_DIGITS", "persian")
        .create();

    app.get("/jalali-date")
        .await
        .assert_ok()
        .assert_see("۱۴۰۳/۰۱/۰۱");
}

#[laravel::test]
async fn application_configuration_overrides_environment_settings() {
    let app = configure()
        .with_env("JALALI_DIGITS", "persian")
        .with_config(|config, _| {
            config.section_mut::<Config>().digits = "latin".to_string();
        })
        .create();

    app.get("/jalali-date")
        .await
        .assert_ok()
        .assert_see("1403/01/01");
}

#[tokio::test]
async fn validation_rules_accept_and_reject_jalali_values() {
    let rules = Rules::new()
        .field("date", [Rule::custom(JalaliDate)])
        .field("datetime", [Rule::custom(JalaliDateTime)])
        .field("formatted", [Rule::custom(JalaliFormat::new("yyyy/MM/dd"))]);

    let valid = serde_json::json!({
        "date": "1403/01/01",
        "datetime": "1403-01-01 12:30",
        "formatted": "1403/01/01"
    });

    rules
        .validate(valid.as_object().expect("object"))
        .await
        .expect("valid values");

    let invalid = serde_json::json!({
        "date": "1404-12-30",
        "datetime": "not a datetime",
        "formatted": "1403-01-01"
    });

    let error = rules
        .validate(invalid.as_object().expect("input"))
        .await
        .expect_err("invalid values must be rejected");

    match error {
        laravel::validation::ValidationError::Invalid(invalid) => {
            let value = serde_json::to_value(&invalid).expect("serialize errors");

            assert_eq!(
                value["date"][0],
                "The date field must be a valid Jalali date."
            );
            assert_eq!(
                value["datetime"][0],
                "The datetime field must be a valid Jalali datetime."
            );
            assert_eq!(
                value["formatted"][0],
                "The formatted field does not match the Jalali date format."
            );
        }
        other => panic!("expected invalid input, got {other:?}"),
    }
}

#[test]
fn converts_between_jiff_types() {
    let civil = laravel::time::civil::Date::new(2024, 3, 20).expect("valid civil date");
    let date = Date::from_civil(civil).expect("jalali date");

    assert_eq!(date.to_string(), "1403-01-01");
    assert_eq!(date.to_civil().expect("civil date"), civil);

    let timestamp = laravel::time::Timestamp::from_second(1_710_880_200).expect("timestamp");
    let date_time = DateTime::from_jiff_timestamp(timestamp, None).expect("jalali datetime");

    assert_eq!(date_time.to_jalali_string(), "1403-01-01T00:00:00+03:30");
    assert_eq!(
        date_time
            .to_jiff_timestamp()
            .expect("timestamp")
            .as_second(),
        1_710_880_200
    );
}
