# Usage

- Service: `service.format_date(date, "yyyy/MM/dd")`, `service.format_datetime(&dt, "yyyy/MM/dd HH:mm")`
- Filters: `{{ value|jdate }}`, `{{ value|jdateJalali }}`, `{{ value|jdateFa }}`
- Validation: `Rule::custom(JalaliDate)`, `Rule::custom(JalaliDateTime)`,
  `Rule::custom(JalaliFormat::new("yyyy/MM/dd"))`
- Settings: `JALALI_LOCALE` (`fa-IR`, `fa-AF`, `en`) and `JALALI_DIGITS`
  (`latin`, `persian`, `arabic`)
- Jiff conversions: `Date::from_civil`, `Date::to_civil`,
  `DateTime::from_jiff_timestamp`, `DateTime::to_jiff_timestamp`
