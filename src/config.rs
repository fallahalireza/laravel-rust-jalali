use laravel::config::Section;

/// Package settings that applications can override during configuration.
///
/// Environment defaults:
/// - `JALALI_LOCALE`: `fa-IR` (default), `fa-AF` or `en`.
/// - `JALALI_DIGITS`: `latin` (default), `persian` or `arabic`.
#[derive(Clone, Debug, Section)]
pub struct Config {
    /// Default locale used by the service and the `jdate` view filter.
    #[env("JALALI_LOCALE", default = "fa-IR")]
    pub locale: String,
    /// Default digit style used by the service and the `jdate` view filter.
    #[env("JALALI_DIGITS", default = "latin")]
    pub digits: String,
}
