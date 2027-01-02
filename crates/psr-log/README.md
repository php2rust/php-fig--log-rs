<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-php-fig-log

An unofficial Rust port of [psr/log](https://github.com/php-fig/log) 3.0.2:
the PSR-3 logger interface as a Rust trait.

[Documentation](https://docs.rs/php2rs-php-fig-log) ·
[Source](https://github.com/php2rust/php-fig--log-rs/tree/main/crates/psr-log) ·
[Original PHP package](https://github.com/php-fig/log)

```toml
[dependencies]
php2rs-php-fig-log = "0.1.0"
```

```rust
use php2rs_php_fig_log::{Context, LogLevel, LoggerInterface, context};

struct StandardError;

impl LoggerInterface for StandardError {
    fn log(&self, level: LogLevel, message: &str, context: Context) {
        eprintln!("[{level}] {message} {context:?}");
    }
}

// `log()` is the only required method: the methods of the levels call it.
StandardError.warning("The disk is almost full.", context([("mount", "/var")]));
```

Not affiliated with or endorsed by PHP-FIG (the PHP Framework Interoperability
Group). MIT, as the original: see LICENSE and LICENSE-UPSTREAM for the
licenses and copyright notices.

| Contract | Source | Evidence |
|---|---|---|
| `LoggerInterface::log(level, message, context)` and the eight level methods, which delegate to `log` | `LoggerInterface.php`, `LoggerTrait.php`, `AbstractLogger.php` | Unit tests |
| Levels and their string forms (`emergency` … `debug`) | `LogLevel.php` | Unit tests |
| `NullLogger` discards records | `NullLogger.php` | Unit test |
| `LoggerAwareInterface`, and `LoggerAware` as the property of the trait | `LoggerAwareInterface.php`, `LoggerAwareTrait.php` | Unit tests |

The package has no PHPUnit tests upstream. Levels are a closed enum, so
PSR-3's `InvalidArgumentException` for an unknown level cannot occur.
Context is an ordered list of named values: strings, (under `exception`)
an error, or any other PHP value as a `Value` (PSR-3's
`mixed`, such as RouterListener's route parameters).
