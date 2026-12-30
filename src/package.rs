use laravel::view::minijinja::{Error as MinijinjaError, ErrorKind, Value};
use spatie_package_tools::Package;

use crate::config::Config;
use crate::date::Date;
use crate::datetime::DateTime;
use crate::error::Error;
use crate::service::Service;

const DATE_PATTERN: &str = "yyyy/MM/dd";
const DATETIME_PATTERN: &str = "yyyy/MM/dd HH:mm";

/// Builds the package definition that applications register with `with_providers`.
pub fn service_provider() -> Package<Config> {
    Package::<Config>::new("jalali")
        .config(|config, env| {
            config.discover(env!("CARGO_CRATE_NAME"), env);
        })
        .register(|app| {
            app.singleton(async |app| {
                let config = app.config().section::<Config>().clone();

                Service::from_config(&config)
                    .map_err(|error| laravel::Error::msg(error.to_string()))
            });

            let config = app.config().section::<Config>().clone();
            let service = Service::from_config(&config).unwrap_or_default();
            let persian = Service::from_config(&Config {
                locale: "fa-IR".to_string(),
                digits: "persian".to_string(),
            })
            .unwrap_or_default();

            app.views().minijinja(move |environment| {
                environment.add_filter("jdate", move |value: Value, pattern: Option<String>| {
                    format_gregorian_value(&value, pattern.as_deref(), service)
                });
                environment.add_filter("jdateFa", move |value: Value, pattern: Option<String>| {
                    format_gregorian_value(&value, pattern.as_deref(), persian)
                });
                environment.add_filter(
                    "jdateJalali",
                    move |value: Value, pattern: Option<String>| {
                        format_jalali_value(&value, pattern.as_deref(), service)
                    },
                );
            });

            app.translations(laravel::embed!("lang"));
        })
}

fn format_gregorian_value(
    value: &Value,
    pattern: Option<&str>,
    service: Service,
) -> Result<String, MinijinjaError> {
    if value.is_none() {
        return Ok(String::new());
    }

    let text = value
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string());
    let trimmed = text.trim();

    if trimmed.is_empty() {
        return Ok(String::new());
    }

    if let Ok(civil_date) = trimmed.parse::<laravel::time::civil::Date>() {
        let date = Date::from_civil(civil_date).map_err(minijinja_error)?;

        return service
            .format_date(date, pattern.unwrap_or(DATE_PATTERN))
            .map_err(minijinja_error);
    }

    if let Ok(timestamp) = trimmed.parse::<laravel::time::Timestamp>() {
        let date_time = DateTime::from_jiff_timestamp(timestamp, None).map_err(minijinja_error)?;

        return service
            .format_datetime(&date_time, pattern.unwrap_or(DATETIME_PATTERN))
            .map_err(minijinja_error);
    }

    Err(MinijinjaError::new(
        ErrorKind::InvalidOperation,
        format!("jdate cannot parse the value {trimmed:?}"),
    ))
}

fn format_jalali_value(
    value: &Value,
    pattern: Option<&str>,
    service: Service,
) -> Result<String, MinijinjaError> {
    if value.is_none() {
        return Ok(String::new());
    }

    let text = value
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string());
    let trimmed = text.trim();

    if trimmed.is_empty() {
        return Ok(String::new());
    }

    if trimmed.contains(':') {
        let date_time = DateTime::parse(trimmed, None).map_err(minijinja_error)?;

        return service
            .format_datetime(&date_time, pattern.unwrap_or(DATETIME_PATTERN))
            .map_err(minijinja_error);
    }

    let date = Date::parse(trimmed).map_err(minijinja_error)?;

    service
        .format_date(date, pattern.unwrap_or(DATE_PATTERN))
        .map_err(minijinja_error)
}

fn minijinja_error(error: Error) -> MinijinjaError {
    MinijinjaError::new(ErrorKind::InvalidOperation, error.to_string())
}
