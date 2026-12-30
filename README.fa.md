# laravel-rust-jalali

پکیج تقویم **جلالی (هجری خورشیدی)** برای [Laravel Rust](https://laravel.com/rust).

<p dir="rtl"><a href="README.md">English documentation</a></p>

- **پکیج Laravel Rust:** بخش `Config` با متغیرهای محیطی `JALALI_LOCALE` و `JALALI_DIGITS`،
  سرویس تکی `Service`، فیلترهای MiniJinja (`jdate`، `jdateJalali`، `jdateFa`)، قوانین
  اعتبارسنجی (`JalaliDate`، `JalaliDateTime`، `JalaliFormat`) و ترجمه‌های embed شدهٔ
  `en`/`fa`.
- **هستهٔ مستقل از فریم‌ورک:** تبدیل، محاسبات، قالب‌بندی، تجزیه و `DateTime` آگاه از منطقهٔ
  زمانی برای سال‌های شمسی **-61 تا 3177** (۳٬۲۳۹ سال، ۱٬۱۸۳٬۰۲۰ روز، الگوریتم Borkowski).
- **سازگاری با Jiff:** تبدیل با `laravel::time::civil::Date` و `laravel::time::Timestamp`.
- **مبتنی بر مشخصه:** پاس کردن تمام ۱۵٬۱۹۳ بردار مشترک، تست‌های DST تهران و رفت‌وبرگشت کامل
  ۱٬۱۸۳٬۰۲۰ روزه؛ تطبیق با `jalaali-js` در کل ۳٬۲۳۹ سال و تطبیق روزبه‌روز با
  `morilog/jalali` و `hekmatinasser/verta` در ۱۶۶٬۵۵۰ روز با ۰ اختلاف.

نیازمند Rust 1.99+ و Laravel Rust (`laravel-rust >=0.7.0, <1.0`).

## نصب

```toml
[dependencies]
laravel-rust-jalali = "0.1"
```

ثبت پکیج در تنظیمات برنامه:

```rust
use laravel_rust_jalali::service_provider;

Application::configure()
    .with_providers(|providers| {
        providers.add(service_provider());
    });
```

### تنظیمات

```ini
JALALI_LOCALE=fa-IR    # fa-IR | fa-AF | en
JALALI_DIGITS=latin    # latin | persian | arabic
```

مقادیر از محیط خوانده می‌شوند و در برنامه قابل بازنویسی هستند:

```rust
use laravel_rust_jalali::Config;

Application::configure()
    .with_config(|config, _| {
        let jalali = config.section_mut::<Config>();
        jalali.locale = "fa-IR".to_string();
        jalali.digits = "persian".to_string();
    });
```

## استفاده

### سرویس

```rust
use laravel::container::Inject;
use laravel_rust_jalali::{Date, Service};

async fn show(service: Inject<Service>) -> String {
    let date = Date::new(1403, 1, 1).expect("valid date");

    service.format_date(date, "yyyy/MM/dd").unwrap_or_default()
}
```

استفادهٔ مستقیم از هسته بدون اپلیکیشن:

```rust
use laravel_rust_jalali::{Date, MonthOverflow};

let date = Date::new(1403, 1, 1).unwrap();
assert_eq!(date.to_string(), "1403-01-01");
assert_eq!(date.to_date_string(), "2024-03-20");

let next = date.add_months(1, MonthOverflow::Clamp).unwrap();
assert_eq!(next.to_string(), "1403-02-01");
```

### فیلترهای MiniJinja

- `{{ "2024-03-20"|jdate }}` → `1403/01/01` (تاریخ/زمان میلادی ISO را به شمسی تبدیل می‌کند؛
  آرگومان دوم اختیاری الگو است)
- `{{ "1403-01-01"|jdateJalali }}` → رشتهٔ شمسی را قالب‌بندی می‌کند
- `{{ "2024-03-20"|jdateFa }}` → همیشه با `fa-IR` و ارقام فارسی

### قوانین اعتبارسنجی

```rust
use laravel::validation::{Rule, Rules};
use laravel_rust_jalali::{JalaliDate, JalaliDateTime, JalaliFormat};

let rules = Rules::new()
    .field("starts_on", [Rule::custom(JalaliDate)])
    .field("starts_at", [Rule::custom(JalaliDateTime)])
    .field("formatted", [Rule::custom(JalaliFormat::new("yyyy/MM/dd"))]);
```

پیام‌ها از `lang/en.json` و `lang/fa.json` ترجمه می‌شوند.

### تبدیل با Jiff

```rust
use laravel::time::{Timestamp, civil};
use laravel_rust_jalali::{Date, DateTime};

let civil_date = civil::Date::new(2024, 3, 20).unwrap();
let jalali = Date::from_civil(civil_date).unwrap(); // 1403-01-01
let back = jalali.to_civil().unwrap();

let timestamp = Timestamp::from_second(1_710_880_200).unwrap();
let date_time = DateTime::from_jiff_timestamp(timestamp, None).unwrap();
let timestamp = date_time.to_jiff_timestamp().unwrap();
```

## مستندات

- [English](README.md)
- [فهرست مستندات](docs/_index.md)
- [مقدمه](docs/introduction.md)
- [نصب و راه‌اندازی](docs/installation-and-setup.md)
- [استفاده](docs/usage.md)
- [یکپارچگی لاراول](docs/laravel-integration.md)
- [قالب‌بندی و تجزیه](docs/formatting-and-parsing.md)
- [محاسبات و منطقهٔ زمانی](docs/arithmetic-and-timezones.md)
- [صحت و اعتبارسنجی](docs/correctness.md)
- [بنچمارک‌ها](docs/benchmarks.md)
- [مرجع API](docs/api-reference.md)
- [آزمون‌ها](docs/testing.md)
- [انتشار](docs/releasing.md)
- [مشخصهٔ فنی (Spec)](spec/SPEC.md)

## آزمون‌ها

```sh
cargo fmt --check
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

## لایسنس

MIT © علیرضا فلاح
