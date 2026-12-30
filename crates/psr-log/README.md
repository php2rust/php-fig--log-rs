<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# PSR-3 logger interface

A port of `psr/log` 3.0.2 (`f16e1d58`), as
installed by symfony/demo. MIT; psr/log copyright PHP Framework
Interoperability Group. Unofficial.

| Contract | Source | Evidence |
|---|---|---|
| `LoggerInterface::log(level, message, context)` and the eight level methods, which delegate to `log` | `LoggerInterface.php`, `LoggerTrait.php`, `AbstractLogger.php` | Unit tests |
| Levels and their string forms (`emergency` … `debug`) | `LogLevel.php` | Unit tests |
| `NullLogger` discards records | `NullLogger.php` | Unit test |
| `LoggerAwareInterface`, and `LoggerAware` as the property of the trait | `LoggerAwareInterface.php`, `LoggerAwareTrait.php` | Unit tests |
| `LoggerAwareInterface`, and `LoggerAware` as the property of the trait | `LoggerAwareInterface.php`, `LoggerAwareTrait.php` | Unit tests |

The package has no PHPUnit tests upstream. Levels are a closed enum, so
PSR-3's `InvalidArgumentException` for an unknown level cannot occur.
Context is an ordered list of named values: strings, (under `exception`)
an error, or any other PHP value as a php-value `Value` (PSR-3's
`mixed`, such as RouterListener's route parameters).
